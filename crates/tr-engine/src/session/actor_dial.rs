//! Establish outbound peer links and prime the peer-wire session.

use std::io;
use std::net::SocketAddr;

use tokio::time::{Instant, timeout_at};
use tr_codec::InfoHash;
use tr_codec::wire::bt_msg::BtMsg;
use tr_codec::wire::ltep::{LtepExtIds, LtepHandshake};

use crate::error::EngineError;
use crate::net::bind::connect_tcp;
use crate::net::proxy::{ProxyConfig, ProxyScheme};
use crate::net::tls::SharedTlsConfig;
use crate::peer::handshake::HandshakeAttempt;
use crate::peer::io::PeerTransport;
use crate::peer::{PeerAddr, PeerConnectionId, TransportKind};
use crate::session::listeners::HANDSHAKE_TIMEOUT;
use crate::session::on_peer::PeerControl;
use crate::torrent::TorrentId;

#[path = "actor_dial_pieces.rs"]
mod actor_dial_pieces;
#[path = "actor_dial_refill.rs"]
mod actor_dial_refill;
#[path = "actor_dial_select.rs"]
mod actor_dial_select;
use actor_dial_pieces::wants_more;
pub(super) use actor_dial_pieces::{WantPlan, clear_partial, note_block, wanted_pieces};

pub(super) use super::actor_reload::{DialDone, DialState};
use super::{Completion, SessionActor, accepts_wire};
use crate::spawner::DnsProcPool;

/// Upper bound on uTP dials awaiting handshake, matching the outbound pending budget.
const UTP_WAITING_CAP: usize = 32;

impl SessionActor {
    pub(super) fn record_dial_err(&mut self, hash: InfoHash, addr: SocketAddr, timed_out: bool) {
        if let Some(id) = self.inbox.state.torrents.id_by_hash(&hash) {
            if timed_out {
                let now = self.inbox.seams.clock.now_unix();
                self.network.manager.record_dial_timeout(id, addr, now);
            } else {
                self.network.manager.record_dial_failure(id, addr);
            }
        }
    }

    pub(super) fn drain_failed_dials(&mut self) {
        for ((hash, addr), timed_out) in self.network.handshakes.take_failed() {
            self.record_dial_err(hash, addr, timed_out);
        }
    }

    pub(super) fn dial_peers(&mut self) {
        if self.network.port.is_none() {
            return;
        }
        let now = self.inbox.seams.clock.now_unix();
        self.drain_failed_dials();
        if self.network.handshakes.is_full_for(false) {
            return;
        }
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
                            .any(|(h, p)| *h == key.0 && p.socket_addr() == addr)
                })
            },
        );
        let (utp_ok, tcp_ok, utp_first) =
            crate::session::on_io::transport_prefs(&self.inbox.config.raw_settings);
        let try_utp = utp_ok && self.network.dial.proxy.is_none();
        let unix = (self.now_utp() / 1000) as i64;
        for (id, peer, _) in pick {
            if self
                .network
                .strikes
                .is_banned(peer.socket_addr().ip(), unix)
            {
                continue;
            }
            let torrents = &self.inbox.state.torrents.torrents;
            let Some(entry) = torrents.get(&id).filter(|e| accepts_wire(e)) else {
                continue;
            };
            let hash = entry.torrent.info_hash;
            let (now_utp, net) = (self.now_utp(), &mut self.network);
            let mut dial_utp = || {
                if net.dial.waiting.len() >= UTP_WAITING_CAP {
                    return false;
                }
                let Ok(conn) = net.utp.connect(peer.socket_addr(), now_utp) else {
                    return false;
                };
                net.dial.waiting.insert(conn, (hash, peer));
                true
            };
            if utp_first && try_utp && dial_utp() {
                continue;
            }
            if !tcp_ok {
                if utp_first || !try_utp || !dial_utp() {
                    self.network
                        .manager
                        .undo_dial_attempt(id, peer.socket_addr(), now);
                }
                continue;
            }
            match self.dial_tcp(peer, hash) {
                Ok(true) => {}
                Ok(false) => self
                    .network
                    .manager
                    .undo_dial_attempt(id, peer.socket_addr(), now),
                Err(error) => log::debug!("Peer dial admission failed: {error}"),
            }
        }
    }

    pub(super) fn dial_tcp(&mut self, peer: PeerAddr, hash: InfoHash) -> Result<bool, EngineError> {
        let deadline = Instant::now() + HANDSHAKE_TIMEOUT;
        let binds = self.network.discovery.policy.binds();
        let family = binds.family_policy();
        let endpoint = peer.socket_addr();
        let attempt =
            super::actor_settings::handshake_attempt(peer, TransportKind::Tcp, Some(hash));
        if let Some(proxy) = self.network.dial.proxy.clone() {
            return self.dial_proxy(proxy, attempt, deadline);
        }
        self.schedule_handshake(attempt, deadline, None, async move {
            let stream = connect_tcp(endpoint, Some(binds)).await?;
            PeerTransport::tcp(stream, peer, family)
        })
    }

    fn dial_proxy(
        &mut self,
        proxy: ProxyConfig,
        attempt: HandshakeAttempt,
        deadline: Instant,
    ) -> Result<bool, EngineError> {
        let target = (
            attempt.expected_hash.unwrap_or(InfoHash([0; 20])),
            attempt.peer.socket_addr(),
        );
        if self.network.dial.in_flight_proxy.contains(&target) {
            return Ok(false);
        }
        let tls = if proxy.scheme() == ProxyScheme::Https {
            if self.network.tls.is_none() {
                self.network.tls = Some(SharedTlsConfig::from_env(&self.inbox.seams.env)?);
            }
            self.network.tls.clone()
        } else {
            None
        };
        let context = self.handshake_context()?;
        self.work.reserve()?;
        let mut pool = DnsProcPool::new(4);
        let mut aborted = self.network.http_cancel.subscribe();
        let binds = self.network.discovery.policy.binds();
        let family = binds.family_policy();
        self.network.dial.in_flight_proxy.insert(target);
        if let Err(err) = self.work.spawn(async move {
            let operation = async {
                let addr = attempt.peer.socket_addr();
                let transport = PeerTransport::dial_tcp(
                    &mut pool,
                    &addr.ip().to_string(),
                    addr.port(),
                    family,
                    Some(&proxy),
                    tls.as_ref(),
                    Some(binds),
                )
                .await?;
                context.run(transport, attempt, None).await
            };
            let result = tokio::select! {
                biased;
                _ = aborted.wait_for(|c| *c) => Err(crate::session::EngineHandleError::Closed.into()),
                result = timeout_at(deadline, operation) => {
                    result.unwrap_or_else(|e| Err(io::Error::new(io::ErrorKind::TimedOut, e).into()))
                }
            };
            Completion::Dial(Box::new(DialDone { target, result }))
        }) {
            self.network.dial.in_flight_proxy.remove(&target);
            return Err(err);
        }
        Ok(true)
    }

    pub(super) fn finish_dial(&mut self, done: DialDone) {
        self.network.dial.in_flight_proxy.remove(&done.target);
        if !self.work.closing {
            if let Err(ref err) = done.result {
                let timed_out =
                    matches!(err, EngineError::Io(e) if e.kind() == io::ErrorKind::TimedOut);
                self.record_dial_err(done.target.0, done.target.1, timed_out);
            }
            let _ = self.on_handshake(Ok(done.result));
            self.pump_http();
        }
    }

    pub(super) fn prime_peer(&mut self, id: PeerConnectionId, torrent: TorrentId) {
        let (have, interested, complete, metadata_size, has_metadata) = {
            let Some(entry) = self.inbox.state.torrents.torrents.get(&torrent) else {
                return;
            };
            let data = &entry.torrent;
            let have = data.checked_pieces.clone();
            let interested = wants_more(&wanted_pieces(entry), &have);
            let complete = have.size() > 0 && have.count() == have.size();
            let metadata_size = data
                .metainfo
                .as_ref()
                .filter(|m| {
                    !m.is_private
                        && (1..=tr_codec::wire::MAX_METADATA_SIZE).contains(&m.info_dict_size)
                })
                .map(|m| m.info_dict_size);
            (
                have,
                interested,
                complete,
                metadata_size,
                data.has_metadata(),
            )
        };
        let fext = self
            .network
            .book
            .get(id)
            .is_some_and(|a| a.wire.remote_flags.fext);
        let bitfield = have.raw();
        let (options, now) = (self.wire_options(), self.now_utp());
        let (state, net) = (&mut self.inbox.state, &mut self.network);
        let mut control = PeerControl {
            manager: &mut net.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        let first = match (fext, complete, have.count()) {
            (true, true, _) => Some(BtMsg::FextHaveAll),
            (true, false, 0) => Some(BtMsg::FextHaveNone),
            (_, _, 0) => None,
            _ => Some(BtMsg::Bitfield(&bitfield)),
        };
        if let Some(msg) = first {
            let _ = net.book.queue(&mut control, id, msg, options, now);
        }
        if interested {
            let _ = net
                .book
                .queue(&mut control, id, BtMsg::Interested, options, now);
        }
        let extensions = LtepExtIds {
            ut_pex: Some(1),
            ut_metadata: Some(tr_codec::wire::UT_METADATA_ID),
            ut_holepunch: None,
        };
        let handshake = LtepHandshake {
            listen_port: net.port.map(|p| p.get()),
            client_version: Some(crate::seams::VERSION.into()),
            metadata_size,
            upload_only: Some(has_metadata && !interested),
            extensions,
            reqq: Some(crate::session::on_peer::UPLOAD_QUEUE_CAP as u32),
            ..LtepHandshake::default()
        };
        if let Some(a) = net.book.get(id)
            && let Ok(Some(f)) = a.wire.extension_handshake(&handshake, options)
        {
            let _ = net.book.queue_extension(&mut control, id, &f, options, now);
        }
        self.prune_utp_orphans();
    }
}
