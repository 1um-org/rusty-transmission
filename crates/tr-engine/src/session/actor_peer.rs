//! Attach transports and apply peer events to current torrents.

use std::future::{Future, ready};

use tokio::task::JoinError;
use tokio::time::Instant;

use crate::error::EngineError;
use crate::peer::handshake::{EncryptionMode, HandshakeAttempt, HandshakeTorrent};
use crate::peer::io::PeerTransport;
use crate::peer::utp::{UtpCommand, UtpEvent, UtpMux};
use crate::peer::{PeerAddr, PeerConnectionId};
use crate::seams::RngMode;
use crate::session::listeners::{AcceptedPeer, HANDSHAKE_TIMEOUT, UtpCmdErr};
use crate::session::on_peer::PeerControl;

#[path = "actor_peer_catalog.rs"]
mod actor_peer_catalog;
use actor_peer_catalog::TorrentCatalog;
pub(super) use actor_peer_catalog::{HandshakeContext, torrent_changed};

use super::actor_network::HandshakeReady;
use super::actor_settings::handshake_attempt;
use super::{SessionActor, accepts_wire, apply_utp_command, close_conn};

impl SessionActor {
    fn admission_blocked(&self, ip: std::net::IpAddr, incoming: bool) -> bool {
        let mono_secs = (self.now_utp() / 1000) as i64;
        let manager = &self.network.manager;
        self.network.handshakes.is_full_for(incoming)
            || (incoming && manager.total_connected() >= manager.global_limit)
            || self.inbox.state.blocklist.is_blocked(ip)
            || self.network.strikes.is_banned(ip, mono_secs)
    }

    pub(super) fn on_tcp(&mut self, peer: AcceptedPeer) -> Result<(), EngineError> {
        self.evict_for_inbound();
        if self.admission_blocked(peer.remote.ip(), true) {
            return Ok(());
        }
        let remote = peer.remote;
        let admitted = (|| {
            let addr = PeerAddr::new(remote)?;
            let family = self.network.discovery.policy.family_policy();
            let transport = PeerTransport::tcp(peer.stream, addr, family)?;
            let attempt = handshake_attempt(addr, transport.kind(), None);
            self.schedule_handshake(attempt, peer.expires, None, ready(Ok(transport)))
                .map(|_| ())
        })();
        if let Err(error) = admitted {
            log::debug!("Dropped inbound TCP peer {remote}: {error}");
        }
        Ok(())
    }

    pub(super) fn on_utp_events(&mut self, events: Vec<UtpEvent>) -> Result<(), EngineError> {
        for event in events {
            match event {
                UtpEvent::Connected {
                    stream,
                    remote,
                    incoming,
                } => {
                    let id = stream.id();
                    if incoming {
                        self.evict_for_inbound();
                    }
                    let hash = self.network.dial.waiting.get(&id).map(|dial| dial.0);
                    if (!incoming && hash.is_none())
                        || self.admission_blocked(remote.ip(), incoming)
                    {
                        let now = self.now_utp();
                        close_conn(&mut self.network.utp, id, now);
                        continue;
                    }
                    let admitted = (|| {
                        let peer = PeerAddr::new(remote)?;
                        let family = self.network.discovery.policy.family_policy();
                        let transport = PeerTransport::utp(stream, peer, family)?;
                        let attempt = handshake_attempt(peer, transport.kind(), hash);
                        let expires = Instant::now() + HANDSHAKE_TIMEOUT;
                        self.schedule_handshake(attempt, expires, Some(id), ready(Ok(transport)))
                            .map(|_| ())
                    })();
                    if let Err(error) = admitted {
                        log::debug!("Dropped uTP peer {remote}: {error}");
                        let now = self.now_utp();
                        close_conn(&mut self.network.utp, id, now);
                    }
                }
                UtpEvent::Closed(id) | UtpEvent::TimedOut(id) | UtpEvent::Reset(id) => {
                    self.retry_utp_tcp(id, matches!(event, UtpEvent::TimedOut(_)));
                    if let Some(peer) = self.find_utp_peer(id) {
                        self.disconnect(peer);
                    }
                }
            }
        }
        Ok(())
    }

    pub(super) fn on_utp_command(&mut self, command: UtpCommand) -> Result<(), EngineError> {
        let now = self.now_utp();
        if let Err(UtpCmdErr::Fail(id)) = apply_utp_command(&mut self.network.utp, command, now) {
            if let Some(peer) = self.find_utp_peer(id) {
                self.disconnect(peer);
            } else {
                close_conn(&mut self.network.utp, id, now);
            }
        }
        let events = self.network.utp.drain_events();
        self.on_utp_events(events)
    }

    fn find_utp_peer(&self, id: crate::peer::utp::UtpConnectionId) -> Option<PeerConnectionId> {
        self.network
            .utp_ids
            .iter()
            .find_map(|(&peer, &stream)| (id == stream).then_some(peer))
    }

    pub(super) fn now_utp(&self) -> u64 {
        self.network.timers.utp_millis(Instant::now())
    }

    pub(super) fn schedule_handshake(
        &mut self,
        attempt: HandshakeAttempt,
        expires: Instant,
        utp: Option<crate::peer::utp::UtpConnectionId>,
        transport: impl Future<Output = Result<PeerTransport, EngineError>> + Send + 'static,
    ) -> Result<bool, EngineError> {
        let addr = attempt.peer.socket_addr();
        let hs = &mut self.network.handshakes;
        let ok = match attempt.expected_hash {
            Some(hash) => hs.can_start_outbound((hash, addr)),
            None => hs.can_accept_peer(addr.ip(), true),
        };
        if !ok {
            if let Some(id) = utp {
                let now = self.now_utp();
                close_conn(&mut self.network.utp, id, now);
            }
            return Ok(false);
        }
        let context = self.handshake_context()?;
        let fut = async move { context.run(transport.await?, attempt, utp).await };
        let hs = &mut self.network.handshakes;
        let queued = match attempt.expected_hash {
            Some(hash) => hs.try_start_outbound((hash, addr), expires, fut)?,
            None => hs.try_start_peer(addr.ip(), true, expires, fut)?,
        };
        if !queued && let Some(id) = utp {
            let now = self.now_utp();
            close_conn(&mut self.network.utp, id, now);
        }
        Ok(queued)
    }

    pub(super) fn handshake_context(&mut self) -> Result<HandshakeContext, EngineError> {
        let enc = self
            .inbox
            .config
            .raw_settings
            .get("encryption")
            .and_then(tr_codec::json::Value::as_str);
        let mode = match enc {
            Some("required") => EncryptionMode::EncryptionRequired,
            Some("allowed") => EncryptionMode::ClearPreferred,
            _ => EncryptionMode::EncryptionPreferred,
        };
        let torrents = self
            .inbox
            .state
            .torrents
            .torrents
            .values()
            .filter(|e| self.accepts_handshake(e))
            .map(|e| HandshakeTorrent {
                torrent: e.torrent.id,
                info_hash: e.torrent.info_hash,
                peer_id: self.network.peer_id,
                private: e.torrent.metainfo.as_ref().is_some_and(|m| m.is_private),
            })
            .collect();
        let catalog = TorrentCatalog {
            policy: self.network.discovery.policy,
            torrents,
            index: self.network.mse_index.clone(),
        };
        let rng = match &mut self.inbox.seams.rng {
            RngMode::Os => RngMode::Os,
            seeded => RngMode::Seeded(seeded.next_u64()?),
        };
        Ok(HandshakeContext { catalog, mode, rng })
    }

    pub(super) fn on_handshake(
        &mut self,
        ready: Result<Result<HandshakeReady, EngineError>, JoinError>,
    ) -> Result<(), EngineError> {
        self.drain_timed_out_dials(self.inbox.seams.clock.now_unix());
        let ready = match ready {
            Ok(Ok(ready)) => ready,
            Ok(Err(error)) => {
                log::debug!("Peer handshake failed: {error}");
                return Ok(());
            }
            Err(error) => {
                log::debug!("Peer handshake task failed: {error}");
                return Ok(());
            }
        };
        let mono_secs = (self.now_utp() / 1000) as i64;
        if self
            .network
            .strikes
            .is_banned(ready.outcome.peer.socket_addr().ip(), mono_secs)
        {
            if let Some(id) = ready.utp {
                let now = self.now_utp();
                close_conn(&mut self.network.utp, id, now);
            }
            return Ok(());
        }
        let torrent = ready.outcome.torrent.torrent;
        let outbound = ready.outcome.direction == crate::peer::PeerDirection::Outbound;
        let peer_ip = ready.outcome.peer.socket_addr().ip();
        if !outbound
            && self
                .inbox
                .state
                .torrents
                .torrents
                .get(&torrent)
                .is_some_and(accepts_wire)
            && !self.network.manager.has_connected_ip(torrent, peer_ip)
        {
            self.evict_for_torrent_inbound(torrent);
        }
        let state = &mut self.inbox.state;
        let tasks = (&mut self.network.tasks, self.network.peer_tx.clone());
        let attached = state
            .torrents
            .torrents
            .get(&torrent)
            .filter(|e| accepts_wire(e))
            .map(|entry| {
                let mut control = PeerControl {
                    manager: &mut self.network.manager,
                    bandwidth: &mut state.bandwidth,
                    pool: &mut state.blocks,
                };
                self.network.book.attach(
                    &mut control,
                    entry,
                    ready.outcome,
                    ready.transport,
                    &state.blocklist,
                    tasks,
                )
            });
        if let Some(Ok(peer)) = attached {
            self.network.book.stamp_connected(peer, self.now_utp());
            self.network.peers_by_id.insert(peer, torrent);
            if let Some(id) = ready.utp {
                self.network.dial.waiting.remove(&id);
                self.network.utp_ids.insert(peer, id);
            }
            self.prime_peer(peer, torrent);
            self.touch_view();
            if outbound && !self.work.closing {
                self.dial_peers();
            }
        } else if let Some(id) = ready.utp {
            let now = self.now_utp();
            close_conn(&mut self.network.utp, id, now);
        }
        Ok(())
    }

    pub(super) fn disconnect(&mut self, peer: PeerConnectionId) {
        self.work.clear_peer_uploads(peer);
        let state = &mut self.inbox.state;
        let mut control = PeerControl {
            manager: &mut self.network.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        self.network.book.disconnect(&mut control, peer);
        self.network.peers_by_id.remove(&peer);
        self.network.dial.cursor.remove(&peer);
        if let Some(id) = self.network.utp_ids.remove(&peer) {
            let now = self.now_utp();
            close_conn(&mut self.network.utp, id, now);
        }
        self.touch_view();
    }
}
