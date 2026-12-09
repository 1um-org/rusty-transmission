//! Attach transports and apply peer events to current torrents.

use std::future::{Future, ready};

use tokio::task::JoinError;
use tokio::time::Instant;

use crate::error::EngineError;
use crate::peer::handshake::{EncryptionMode, HandshakeAttempt};
use crate::peer::io::PeerTransport;
use crate::peer::mgr::DialOutcome;
use crate::peer::utp::UtpEvent;
use crate::peer::{PeerAddr, PeerDirection, TransportKind};
use crate::session::listeners::{AcceptedPeer, HANDSHAKE_TIMEOUT};
use crate::session::on_peer::PeerControl;
use crate::stats::telemetry::DisconnectReason;

#[path = "actor_peer_catalog.rs"]
mod actor_peer_catalog;
#[path = "actor_peer_pre.rs"]
pub(super) mod actor_peer_pre;
pub(super) use actor_peer_catalog::torrent_changed;
#[cfg(test)]
use actor_peer_pre::pre_handshake;
use actor_peer_pre::{drive_scheduled_handshake, is_pre_handshake, tcp_dial_outcome};

use super::actor_network::HandshakeReady;
use super::actor_settings::handshake_attempt;
use super::{SessionActor, accepts_wire, close_conn};

impl SessionActor {
    fn admission_blocked(&mut self, ip: std::net::IpAddr, incoming: bool) -> bool {
        let mono_secs = (self.now_utp() / 1000) as i64;
        if self.inbox.state.blocklist.is_blocked(ip) {
            self.inbox.state.blocklist.note_hit();
            return true;
        }
        let manager = &self.network.manager;
        self.network.handshakes.is_full_for(incoming)
            || (incoming && manager.total_connected() >= manager.global_limit)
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
            self.schedule_handshake(attempt, peer.expires, None, None, ready(Ok(transport)))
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
                    let hash = if incoming {
                        None
                    } else if let Some(dial) = self.network.dial.waiting.get_mut(&id) {
                        if !dial.2 {
                            dial.2 = true;
                            self.network
                                .manager
                                .telemetry_mut()
                                .record_dial(TransportKind::Utp, DialOutcome::Ok);
                        }
                        Some(dial.0)
                    } else {
                        None
                    };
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
                        self.schedule_handshake(
                            attempt,
                            expires,
                            Some(id),
                            None,
                            ready(Ok(transport)),
                        )
                        .map(|_| ())
                    })();
                    if let Err(error) = admitted {
                        log::debug!("Dropped uTP peer {remote}: {error}");
                        let now = self.now_utp();
                        close_conn(&mut self.network.utp, id, now);
                    }
                }
                UtpEvent::Closed(id) | UtpEvent::TimedOut(id) | UtpEvent::Reset(id) => {
                    let timed_out = matches!(event, UtpEvent::TimedOut(_));
                    let reason = match event {
                        UtpEvent::TimedOut(_) => DisconnectReason::IdleTimeout,
                        UtpEvent::Reset(_) => DisconnectReason::IoError,
                        _ => DisconnectReason::RemoteEof,
                    };
                    self.retry_utp_tcp(id, timed_out);
                    if let Some(peer) = self.find_utp_peer(id) {
                        self.disconnect_with(peer, reason);
                    }
                }
            }
        }
        Ok(())
    }

    pub(super) fn schedule_handshake(
        &mut self,
        attempt: HandshakeAttempt,
        expires: Instant,
        utp: Option<crate::peer::utp::UtpConnectionId>,
        plain_override: Option<bool>,
        transport: impl Future<Output = Result<PeerTransport, EngineError>> + Send + 'static,
    ) -> Result<bool, EngineError> {
        let addr = attempt.peer.socket_addr();
        let hs = &mut self.network.handshakes;
        let ok = match attempt.expected_hash {
            Some(hash) => hs.can_start_outbound((hash, addr)),
            None => hs.can_accept_peer(addr.ip(), true),
        };
        let context = ok
            .then(|| self.handshake_context())
            .transpose()?
            .filter(|c| {
                plain_override != Some(true) || c.mode != EncryptionMode::EncryptionRequired
            });
        let Some(context) = context else {
            if let Some(id) = utp {
                let now = self.now_utp();
                close_conn(&mut self.network.utp, id, now);
            }
            return Ok(false);
        };
        let fut =
            drive_scheduled_handshake(context, attempt, utp, plain_override, expires, transport);
        let hs = &mut self.network.handshakes;
        let queued = match attempt.expected_hash {
            Some(hash) => hs.try_start_outbound_planned((hash, addr), utp, expires, fut)?,
            None => hs.try_start_peer(addr.ip(), true, expires, async move {
                fut.await.map_err(|(e, _)| e)
            })?,
        };
        if !queued && let Some(id) = utp {
            let now = self.now_utp();
            close_conn(&mut self.network.utp, id, now);
        }
        Ok(queued)
    }

    pub(super) fn on_handshake(
        &mut self,
        ready: Result<Result<HandshakeReady, EngineError>, JoinError>,
    ) -> Result<(), EngineError> {
        self.drain_failed_dials();
        self.drain_handshake_retries();
        let ready = match ready {
            Ok(Ok(ready)) => {
                if ready.outcome.direction == PeerDirection::Outbound
                    && ready.outcome.transport == TransportKind::Tcp
                {
                    self.network
                        .manager
                        .telemetry_mut()
                        .record_dial(TransportKind::Tcp, DialOutcome::Ok);
                }
                self.tel_aux.mse_counts.record_crypto(&ready.outcome.crypto);
                ready
            }
            Ok(Err(error)) => {
                if let Some(outcome) = tcp_dial_outcome(&error) {
                    self.network
                        .manager
                        .telemetry_mut()
                        .record_dial(TransportKind::Tcp, outcome);
                }
                if !is_pre_handshake(&error) {
                    self.tel_aux.mse_counts.record_failure();
                }
                log::debug!("Peer handshake failed: {error}");
                return Ok(());
            }
            Err(error) => {
                self.tel_aux.mse_counts.record_failure();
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
            self.network
                .manager
                .telemetry_mut()
                .record_disconnect(DisconnectReason::Banned);
            if let Some(id) = ready.utp {
                self.network.dial.waiting.remove(&id);
                let now = self.now_utp();
                close_conn(&mut self.network.utp, id, now);
            }
            return Ok(());
        }
        let torrent = ready.outcome.torrent.torrent;
        let outbound = ready.outcome.direction == PeerDirection::Outbound;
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
        match attached {
            Some(Ok(peer)) => {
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
            }
            other => {
                if other.is_none() {
                    self.network
                        .manager
                        .telemetry_mut()
                        .record_disconnect(DisconnectReason::StopOrShutdown);
                }
                if let Some(id) = ready.utp {
                    self.network.dial.waiting.remove(&id);
                    let now = self.now_utp();
                    close_conn(&mut self.network.utp, id, now);
                }
            }
        }
        Ok(())
    }
}
