#![forbid(unsafe_code)]

//! Outbound dial candidate filtering, failure backoff, and seed-cooldown hooks.

use std::net::SocketAddr;

use tr_codec::InfoHash;

use crate::peer::PeerAddr;
use crate::session::actor::SessionActor;
use crate::torrent::TorrentId;

impl SessionActor {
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
        for ((hash, addr), timed_out) in self.network.handshakes.take_failed() {
            self.record_dial_err(hash, addr, timed_out);
        }
    }

    pub(super) fn next_dial_candidates(&mut self, now: i64) -> Vec<(TorrentId, PeerAddr)> {
        let st = &self.inbox.state;
        let (torrents, hs, dial) = (
            &st.torrents.torrents,
            &self.network.handshakes,
            &self.network.dial,
        );
        let pick = self.network.manager.next_dial_candidates_excluding(
            now,
            8,
            5,
            &st.blocklist,
            |id, addr| {
                torrents.get(&id).is_some_and(|e| {
                    let key = (e.torrent.info_hash, addr);
                    hs.has_outbound(&key)
                        || dial.in_flight_proxy.contains(&key)
                        || dial
                            .waiting
                            .values()
                            .any(|(h, p, _)| *h == key.0 && p.socket_addr() == addr)
                })
            },
        );
        let unix = (self.now_utp() / 1000) as i64;
        pick.into_iter()
            .filter(|(_, peer, _)| {
                !self
                    .network
                    .strikes
                    .is_banned(peer.socket_addr().ip(), unix)
            })
            .map(|(id, peer, _)| (id, peer))
            .collect()
    }
}

#[cfg(test)]
mod seed_retry_tests {
    use std::io;
    use std::time::Duration;

    use tokio::io::AsyncReadExt as _;
    use tokio::net::TcpListener;
    use tr_codec::wire::{BT_PROTOCOL_HEADER, bt_msg::BtMsg, handshake_frame::BtHandshakeFlags};
    use tr_codec::{InfoHash, PeerId, json::Value};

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

    #[tokio::test(flavor = "current_thread")]
    async fn queued_retry_plain_is_dropped_under_encryption_required()
    -> Result<(), Box<dyn std::error::Error>> {
        let clock = ManualClock::new(200_000);
        let (mut actor, tmp) = make_actor(&clock, "retry-enc")?;
        let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
        let (_tid, pid, _srv) = attach_fext_seed_peer(&mut actor, dl).await?;
        let ln = TcpListener::bind("127.0.0.1:0").await?;
        let (target, hash) = (ln.local_addr()?, InfoHash::from_bytes([0x55; 20]));
        let peer = PeerAddr::new(target)?;
        assert!(actor.dial_tcp(peer, hash)?);
        let accept = async {
            let (mut s, mut head) = (ln.accept().await?.0, [0u8; 20]);
            s.read_exact(&mut head).await?;
            Ok::<[u8; 20], io::Error>(head)
        };
        let (hdr, done) = tokio::join!(accept, actor.network.handshakes.join_next());
        assert!(hdr? != BT_PROTOCOL_HEADER && done.is_some());
        let raw = &mut actor.inbox.config.raw_settings;
        raw.as_object_mut()
            .ok_or("obj")?
            .insert("encryption".into(), Value::from("required"));
        actor.drain_handshake_retries();
        assert!(!actor.network.handshakes.has_outbound(&(hash, target)));
        let wait = tokio::time::timeout(Duration::from_millis(50), ln.accept());
        assert!(wait.await.is_err() && !actor.dial_tcp_with_plain(peer, hash, Some(true))?);
        actor.disconnect(pid);
        actor.work.tasks.shutdown().await;
        actor.network.sockets.shutdown().await;
        actor.network.tasks.shutdown().await;
        Ok(())
    }
}
