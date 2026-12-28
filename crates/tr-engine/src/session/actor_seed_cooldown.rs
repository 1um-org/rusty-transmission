#![forbid(unsafe_code)]

//! Outbound dial candidate filtering, failure backoff, and seed-cooldown hooks.

use crate::peer::mgr::MAX_DIALS_PER_PULSE;
use std::net::{IpAddr, SocketAddr};

use log::{Level, Log, Metadata, Record};
use tr_codec::InfoHash;

use crate::peer::{PeerAddr, TransportKind};
use crate::session::actor::{SessionActor, accepts_wire};
use crate::stats::telemetry::DisconnectReason;
use crate::torrent::TorrentId;
use crate::torrent::state::is_complete;

pub(in crate::session::actor) const TCP_PREF_TTL_SEC: i64 = 2 * 3600;
const UTP_FAIL_THRESHOLD: u8 = 1;
const UTP_PREF_CAP: usize = 4096;

impl SessionActor {
    pub(in crate::session::actor) fn drain_handshake_feedback(&mut self) {
        let now = self.inbox.seams.clock.now_unix();
        while let Ok(fb) = self.network.manager.hs_aux.feedback_rx.try_recv() {
            if let Some(pair) = fb.unconsumed_dh {
                self.network
                    .manager
                    .hs_aux
                    .dh_pool
                    .maybe_recycle_dh(pair, false);
            }
            if fb.utp_failed
                && let Some((_, peer)) = fb.target
            {
                self.note_utp_failed(peer.socket_addr(), now);
            }
            if let (Some(tr), Some((_, peer))) = (fb.outbound_ok, fb.target) {
                self.note_outbound_transport_ok(peer.socket_addr(), tr, now);
            }
        }
    }

    pub(in crate::session::actor) fn note_utp_failed(&mut self, addr: SocketAddr, now: i64) {
        let prefs = &mut self.network.manager.hs_aux.utp_prefs;
        if prefs.len() >= UTP_PREF_CAP && !prefs.contains_key(&addr) {
            prefs.retain(|_, e| {
                now < e.prefer_tcp_until || now.saturating_sub(e.last_failure) <= TCP_PREF_TTL_SEC
            });
            if prefs.len() >= UTP_PREF_CAP {
                return;
            }
        }
        let e = prefs.entry(addr).or_default();
        if now >= e.prefer_tcp_until
            && e.last_failure != 0
            && now.saturating_sub(e.last_failure) > TCP_PREF_TTL_SEC
        {
            *e = Default::default();
        }
        (e.failures, e.last_failure) = (e.failures.saturating_add(1), now);
        if e.failures >= UTP_FAIL_THRESHOLD {
            e.prefer_tcp_until = now.saturating_add(TCP_PREF_TTL_SEC);
        }
    }

    pub(in crate::session::actor) fn note_outbound_transport_ok(
        &mut self,
        addr: SocketAddr,
        tr: TransportKind,
        now: i64,
    ) {
        let prefs = &mut self.network.manager.hs_aux.utp_prefs;
        match tr {
            TransportKind::Utp => {
                prefs.remove(&addr);
            }
            TransportKind::Tcp => {
                if let Some(e) = prefs.get_mut(&addr) {
                    if now.saturating_sub(e.last_failure) > TCP_PREF_TTL_SEC {
                        prefs.remove(&addr);
                    } else {
                        e.tcp_succeeded = true;
                        if e.failures >= UTP_FAIL_THRESHOLD {
                            e.prefer_tcp_until = now.saturating_add(TCP_PREF_TTL_SEC);
                        }
                    }
                }
            }
        }
    }

    pub(in crate::session::actor) fn prefers_tcp(&self, addr: SocketAddr, now: i64) -> bool {
        self.network
            .manager
            .hs_aux
            .utp_prefs
            .get(&addr)
            .is_some_and(|e| now < e.prefer_tcp_until)
    }

    pub(in crate::session::actor) fn drop_redundant_seeds(&mut self, now_sec: i64) {
        let torrents = &self.inbox.state.torrents.torrents;
        for id in self.network.book.active_torrents().collect::<Vec<_>>() {
            if torrents.get(&id).is_some_and(|e| !is_complete(&e.torrent)) {
                self.network.manager.clear_seed_cooldowns(id);
            }
        }
        let done = |id| torrents.get(&id).is_some_and(|e| is_complete(&e.torrent));
        for peer in self.network.book.seed_to_seed_peers(done) {
            let info = self.network.book.get(peer).map(|a| {
                let c = &a.connection;
                (c.torrent, c.addr.socket_addr(), c.direction)
            });
            log::debug!("Dropping redundant seed-to-seed peer {peer:?}");
            self.disconnect_with(peer, DisconnectReason::ChokeOrLimit);
            if let Some((tor, addr, dir)) = info {
                self.network
                    .manager
                    .note_redundant_seed(tor, addr, dir, now_sec);
            }
        }
    }

    pub(in crate::session::actor) fn log_peer_banned(logger: &dyn Log, ip: IpAddr) {
        let meta = |lvl| {
            Metadata::builder()
                .level(lvl)
                .target(module_path!())
                .build()
        };
        if logger.enabled(&meta(Level::Debug)) {
            logger.log(
                &Record::builder()
                    .metadata(meta(Level::Debug))
                    .args(format_args!("Peer address {ip} is temporarily banned"))
                    .file(Some(file!()))
                    .line(Some(line!()))
                    .build(),
            );
        } else if logger.enabled(&meta(Level::Info)) {
            logger.log(
                &Record::builder()
                    .metadata(meta(Level::Info))
                    .args(format_args!(
                        "Peer address [redacted] is temporarily banned"
                    ))
                    .file(Some(file!()))
                    .line(Some(line!()))
                    .build(),
            );
        }
    }

    pub(in crate::session::actor) fn record_dial_err(
        &mut self,
        hash: InfoHash,
        addr: SocketAddr,
        timed_out: bool,
    ) {
        if let Some(id) = self.inbox.state.torrents.id_by_hash(&hash) {
            if timed_out {
                let now = self.inbox.seams.clock.now_unix();
                self.network.manager.record_dial_timeout(id, addr, now);
            } else {
                self.network.manager.record_dial_failure(id, addr);
            }
        }
    }

    pub(in crate::session::actor) fn drain_failed_dials(&mut self) {
        self.drain_handshake_feedback();
        for ((hash, addr), timed_out) in self.network.handshakes.take_failed() {
            self.record_dial_err(hash, addr, timed_out);
        }
    }

    pub(super) fn next_dial_candidates(&mut self, now: i64) -> Vec<(TorrentId, PeerAddr)> {
        let mono_secs = (self.now_utp() / 1000) as i64;
        let st = &self.inbox.state;
        let (torrents, hs, dial, strikes) = (
            &st.torrents.torrents,
            &self.network.handshakes,
            &self.network.dial,
            &self.network.strikes,
        );
        // Selection stamps an attempt, so anything that cannot be dialed is excluded here.
        let pick = self.network.manager.next_dial_candidates_excluding(
            now,
            MAX_DIALS_PER_PULSE,
            5,
            &st.blocklist,
            |id, addr| {
                torrents.get(&id).is_none_or(|e| {
                    let key = (e.torrent.info_hash, addr);
                    !accepts_wire(e)
                        || strikes.is_banned(addr.ip(), mono_secs)
                        || hs.has_outbound(&key)
                        || dial.in_flight_proxy.contains(&key)
                        || dial
                            .waiting
                            .values()
                            .any(|(h, p, _)| *h == key.0 && p.socket_addr() == addr)
                })
            },
        );
        pick.into_iter().map(|(id, peer, _)| (id, peer)).collect()
    }
}

#[cfg(test)]
mod seed_retry_tests {
    use tr_codec::wire::{bt_msg::BtMsg, handshake_frame::BtHandshakeFlags};
    use tr_codec::{InfoHash, PeerId};

    use crate::net::FamilyPolicy;
    use crate::peer::handshake::{HandshakeCrypto, HandshakeOutcome, HandshakeTorrent};
    use crate::peer::io::PeerTransport;
    use crate::peer::utp::{UtpConnectionId, UtpStream, command_channel};
    use crate::peer::{PeerAddr, PeerDirection, PeerIoEvent, PeerSource, TransportKind};
    use crate::seams::ManualClock;
    use crate::session::actor::actor_verify::post::memleak_tests::{
        attach_fext_seed_peer, make_actor,
    };
    use crate::session::on_peer::PeerControl;

    #[tokio::test(flavor = "current_thread")]
    async fn review_single_seed_actor_cooldown() -> Result<(), Box<dyn std::error::Error>> {
        let clock = ManualClock::new(1_000);
        let (mut actor, tmp) = make_actor(&clock, "single-seed")?;
        let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
        let (tid, pid0, _srv0) = attach_fext_seed_peer(&mut actor, dl).await?;
        actor.disconnect(pid0);
        let hash = InfoHash::from_bytes([0x55; 20]);
        let remote: std::net::SocketAddr = "10.1.0.1:6881".parse()?;
        let remote_peer = PeerAddr::new(remote)?;
        actor.network.manager.set_torrent_state(tid, true, true);
        actor.network.manager.add_candidate(
            tid,
            remote,
            PeerSource::Tracker,
            &actor.inbox.state.blocklist,
        )?;
        let mut have_all = Vec::new();
        tr_codec::wire::bt_msg::encode(&BtMsg::FextHaveAll, &mut have_all)?;
        let have_all = bytes::Bytes::from(have_all);
        let (cmd_tx, _cmd_rx) = command_channel();
        let mut attempts = Vec::new();
        for t in 1..=3600i64 {
            clock.set_millis(t * 1000);
            if !actor.next_dial_candidates(t).is_empty() {
                attempts.push(t);
                let cid = UtpConnectionId(u64::try_from(t).unwrap_or(0));
                let (stream, _frames) = UtpStream::channel(cid, cmd_tx.clone());
                let tp = PeerTransport::utp(stream, remote_peer, FamilyPolicy::V4Only)?;
                let hs = HandshakeOutcome {
                    torrent: HandshakeTorrent {
                        torrent: tid,
                        info_hash: hash,
                        peer_id: PeerId([1; 20]),
                        private: false,
                    },
                    peer: remote_peer,
                    peer_id: PeerId([2; 20]),
                    flags: BtHandshakeFlags {
                        fext: true,
                        ..Default::default()
                    },
                    transport: TransportKind::Utp,
                    direction: PeerDirection::Outbound,
                    crypto: HandshakeCrypto::Plaintext,
                    buffered: bytes::Bytes::new(),
                };
                let pid = {
                    let (st, net) = (&mut actor.inbox.state, &mut actor.network);
                    let entry = st.torrents.torrents.get(&tid).ok_or("torrent")?;
                    let mut ctrl = PeerControl {
                        manager: &mut net.manager,
                        bandwidth: &mut st.bandwidth,
                        pool: &mut st.blocks,
                    };
                    let tasks = (&mut net.tasks, net.peer_tx.clone());
                    net.book
                        .attach(&mut ctrl, entry, hs, tp, &st.blocklist, tasks)?
                };
                actor.network.peers_by_id.insert(pid, tid);
                actor.on_peer_batch(PeerIoEvent::Read {
                    peer: pid,
                    bytes: have_all.clone(),
                })?;
                actor.tick_peers_now();
            }
        }
        tokio::join!(
            actor.work.tasks.shutdown(),
            actor.network.sockets.shutdown(),
            actor.network.tasks.shutdown(),
        );
        assert!(
            attempts.len() <= 5,
            "expected seed cooldown (<=5 dials/hr), got {}",
            attempts.len()
        );
        Ok(())
    }
}
