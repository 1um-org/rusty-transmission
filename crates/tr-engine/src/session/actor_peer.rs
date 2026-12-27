//! Attach transports and apply peer events to current torrents.

use std::future::{Future, ready};
use std::net::IpAddr;

use tokio::task::JoinError;
use tokio::time::{Duration, Instant};

use crate::error::EngineError;
use crate::peer::handshake::mse::MseCounts;
use crate::peer::handshake::{EncryptionMode, HandshakeAttempt};
use crate::peer::io::PeerTransport;
use crate::peer::mgr::DialOutcome;
use crate::peer::utp::UtpEvent;
use crate::peer::{PeerAddr, PeerDirection, TransportKind};
use crate::session::listeners::{AcceptedPeer, HANDSHAKE_TIMEOUT};
use crate::session::on_peer::PeerControl;
use crate::stats::telemetry::{DisconnectReason, HandshakeFailReason, PreAdmissionRejectReason};

#[path = "actor_peer_catalog.rs"]
mod actor_peer_catalog;
#[path = "actor_peer_pre.rs"]
pub(super) mod actor_peer_pre;
pub(super) use actor_peer_catalog::torrent_changed;
#[cfg(test)]
use actor_peer_pre::pre_handshake;
use actor_peer_pre::{
    drive_scheduled_handshake, is_plain_handshake_error, is_pre_handshake, tcp_dial_outcome,
};

use super::actor_network::HandshakeReady;
use super::actor_settings::handshake_attempt;
use super::{SessionActor, accepts_wire, close_conn};

impl SessionActor {
    fn admission_reject_reason(
        &mut self,
        ip: IpAddr,
        incoming: bool,
    ) -> Option<PreAdmissionRejectReason> {
        let mono_secs = (self.now_utp() / 1000) as i64;
        if self.inbox.state.blocklist.is_blocked(ip) {
            self.inbox.state.blocklist.note_hit();
            return Some(PreAdmissionRejectReason::BannedOrBlocked);
        }
        if self.network.strikes.is_banned(ip, mono_secs) {
            return Some(PreAdmissionRejectReason::BannedOrBlocked);
        }
        let manager = &self.network.manager;
        if self.network.handshakes.is_full_for(incoming)
            || (incoming && manager.total_connected() >= manager.global_limit)
        {
            return Some(PreAdmissionRejectReason::LimitRefusal);
        }
        None
    }

    fn has_pending_dial_ip(&self, ip: IpAddr) -> bool {
        self.network
            .dial
            .waiting
            .values()
            .any(|(_, p, _)| p.socket_addr().ip() == ip)
            || self
                .network
                .dial
                .in_flight_proxy
                .iter()
                .any(|(_, a)| a.ip() == ip)
    }

    pub(super) fn on_tcp(&mut self, peer: AcceptedPeer) -> Result<(), EngineError> {
        self.evict_for_inbound();
        let remote = peer.remote;
        if let Some(reason) = self.admission_reject_reason(remote.ip(), true) {
            self.network.manager.note_pre_admission_reject(reason);
            return Ok(());
        }
        if self.network.handshakes.has_pending_ip(remote.ip())
            || self.has_pending_dial_ip(remote.ip())
        {
            self.network
                .manager
                .note_pre_admission_reject(PreAdmissionRejectReason::PendingDialRace);
            return Ok(());
        }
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
                    if !incoming && hash.is_none() {
                        let now = self.now_utp();
                        self.network.handshakes.clear_utp_dial(&id);
                        close_conn(&mut self.network.utp, id, now);
                        continue;
                    }
                    if let Some(reason) = self.admission_reject_reason(remote.ip(), incoming) {
                        self.network.manager.note_pre_admission_reject(reason);
                        if !incoming {
                            self.network.dial.waiting.remove(&id);
                            self.network.handshakes.clear_utp_dial(&id);
                        }
                        let now = self.now_utp();
                        close_conn(&mut self.network.utp, id, now);
                        continue;
                    }
                    if incoming {
                        if self.network.handshakes.has_pending_ip(remote.ip())
                            || self.has_pending_dial_ip(remote.ip())
                        {
                            self.network.manager.note_pre_admission_reject(
                                PreAdmissionRejectReason::PendingDialRace,
                            );
                            let now = self.now_utp();
                            close_conn(&mut self.network.utp, id, now);
                            continue;
                        }
                    } else if let Some(h) = hash {
                        self.network.handshakes.clear_utp_dial(&id);
                        if self.inbox.state.torrents.id_by_hash(&h).is_some_and(|tid| {
                            self.network.manager.has_connected_ip(tid, remote.ip())
                        }) {
                            self.network
                                .manager
                                .note_pre_admission_reject(PreAdmissionRejectReason::DuplicateIp);
                            self.network.dial.waiting.remove(&id);
                            let now = self.now_utp();
                            close_conn(&mut self.network.utp, id, now);
                            continue;
                        }
                        if !self.network.handshakes.can_start_outbound((h, remote)) {
                            let reason = if self.network.handshakes.has_outbound(&(h, remote))
                                || self.network.handshakes.has_outbound_ip(h, remote.ip())
                            {
                                PreAdmissionRejectReason::PendingDialRace
                            } else {
                                PreAdmissionRejectReason::LimitRefusal
                            };
                            self.network.manager.note_pre_admission_reject(reason);
                            self.network.dial.waiting.remove(&id);
                            let now = self.now_utp();
                            close_conn(&mut self.network.utp, id, now);
                            continue;
                        }
                    }
                    let admitted = (|| {
                        let peer = PeerAddr::new(remote)?;
                        let family = self.network.discovery.policy.family_policy();
                        let transport = PeerTransport::utp(stream, peer, family)?;
                        let attempt = handshake_attempt(peer, transport.kind(), hash);
                        let expires = Instant::now() + HANDSHAKE_TIMEOUT;
                        let tp = ready(Ok(transport));
                        self.schedule_handshake(attempt, expires, Some(id), None, tp)
                            .map(|_| ())
                    })();
                    if let Err(error) = admitted {
                        log::debug!("Dropped uTP peer {remote}: {error}");
                        if !incoming {
                            self.network.dial.waiting.remove(&id);
                            self.network.handshakes.clear_utp_dial(&id);
                        }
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
                    self.network.handshakes.clear_utp_dial(&id);
                    self.retry_utp_tcp(id, timed_out);
                    if let Some(peer) = self.find_utp_peer(id) {
                        self.disconnect_with(peer, reason);
                    }
                }
            }
        }
        self.dial_staggered_utp_fallbacks();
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
        let (ok, reject_reason) = {
            let hs = &mut self.network.handshakes;
            match attempt.expected_hash {
                Some(hash) => {
                    let key = (hash, addr);
                    if hs.has_outbound(&key) || hs.has_outbound_ip(hash, addr.ip()) {
                        (false, Some(PreAdmissionRejectReason::PendingDialRace))
                    } else if !hs.can_accept_peer(addr.ip(), false) {
                        (false, Some(PreAdmissionRejectReason::LimitRefusal))
                    } else {
                        (true, None)
                    }
                }
                None => {
                    if hs.can_accept_peer(addr.ip(), true) {
                        (true, None)
                    } else {
                        (false, Some(PreAdmissionRejectReason::LimitRefusal))
                    }
                }
            }
        };
        if let Some(reason) = reject_reason {
            self.network.manager.note_pre_admission_reject(reason);
        }
        let context = ok
            .then(|| self.handshake_context())
            .transpose()?
            .filter(|c| {
                plain_override != Some(true) || c.mode != EncryptionMode::EncryptionRequired
            });
        let Some(context) = context else {
            if let Some(id) = utp {
                self.network.dial.waiting.remove(&id);
                self.network.handshakes.clear_utp_dial(&id);
                let now = self.now_utp();
                close_conn(&mut self.network.utp, id, now);
            }
            return Ok(false);
        };
        let fut =
            drive_scheduled_handshake(context, attempt, utp, plain_override, expires, transport);
        let outer = expires + Duration::from_millis(50);
        let hs = &mut self.network.handshakes;
        let queued = match attempt.expected_hash {
            Some(hash) => hs.try_start_outbound_planned((hash, addr), utp, outer, fut)?,
            None => hs.try_start_peer(addr.ip(), true, expires, async move {
                fut.await.map_err(|(e, _)| e)
            })?,
        };
        if !queued && let Some(id) = utp {
            self.network.dial.waiting.remove(&id);
            self.network.handshakes.clear_utp_dial(&id);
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
                    let was_plain = is_plain_handshake_error(&error);
                    self.tel_aux
                        .mse_counts
                        .record_handshake_failure(was_plain, MseCounts::classify_error(&error));
                }
                log::debug!("Peer handshake failed: {error}");
                return Ok(());
            }
            Err(error) => {
                self.tel_aux
                    .mse_counts
                    .record_handshake_failure(false, HandshakeFailReason::IoOther);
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
                self.network.handshakes.clear_utp_dial(&id);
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
                    self.network.handshakes.clear_utp_dial(&id);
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
                        .note_pre_admission_reject(PreAdmissionRejectReason::UnavailableTorrent);
                }
                if let Some(id) = ready.utp {
                    self.network.dial.waiting.remove(&id);
                    self.network.handshakes.clear_utp_dial(&id);
                    let now = self.now_utp();
                    close_conn(&mut self.network.utp, id, now);
                }
            }
        }
        Ok(())
    }
}
