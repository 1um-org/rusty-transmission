//! Establish outbound peer links and prime the peer-wire session.

use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use tokio::time::{Instant, timeout_at};
use tr_codec::{InfoHash, json::Value};

use crate::error::EngineError;
use crate::net::proxy::{ProxyConfig, ProxyScheme};
use crate::net::{bind::connect_tcp, tls::SharedTlsConfig};
use crate::peer::handshake::{EncryptionMode, HandshakeAttempt, mse::RetryPlan};
use crate::peer::io::PeerTransport;
use crate::peer::utp::{UtpCommand, UtpConnectionId, UtpMux};
use crate::peer::{PeerAddr, PeerConnectionId, PeerDirection, TransportKind};
use crate::session::actor::actor_peer::actor_peer_pre::{post_tcp_dial, pre_handshake_tcp_dial};
use crate::session::listeners::{HANDSHAKE_TIMEOUT, UtpCmdErr};
use crate::session::on_io::transport_prefs;
use crate::spawner::DnsProcPool;
use crate::stats::telemetry::{DisconnectReason, PreAdmissionRejectReason};
use crate::torrent::TorrentId;

#[path = "actor_dial_pieces.rs"]
mod actor_dial_pieces;
#[path = "actor_dial_prime.rs"]
mod actor_dial_prime;
#[path = "actor_dial_refill.rs"]
mod actor_dial_refill;
#[path = "actor_dial_select.rs"]
mod actor_dial_select;
#[cfg(test)]
#[path = "actor_dial_undo_tests.rs"]
mod actor_dial_undo_tests;
#[path = "actor_seed_cooldown.rs"]
pub(super) mod actor_seed_cooldown;
pub(super) use actor_dial_pieces::{WantPlan, clear_partial, note_block, wanted_pieces, with_plan};

pub(super) use super::actor_reload::{DialDone, DialState};
use super::{Completion, SessionActor, accepts_wire, apply_utp_command, close_conn};

/// Upper bound on uTP dials awaiting handshake, matching the outbound pending budget.
const UTP_WAITING_CAP: usize = 32;
/// Happy-Eyeballs delay before launching a staggered TCP dial while uTP SYN is still pending.
const STAGGERED_TCP_DELAY: Duration = Duration::from_millis(300);

impl SessionActor {
    fn outbound_dial_conflict(
        &self,
        tid: Option<TorrentId>,
        hash: InfoHash,
        endpoint: SocketAddr,
        allow_waiting_utp: bool,
    ) -> Option<PreAdmissionRejectReason> {
        let ip = endpoint.ip();
        if tid.is_some_and(|id| self.network.manager.has_connected_ip(id, ip)) {
            return Some(PreAdmissionRejectReason::DuplicateIp);
        }
        let key = (hash, endpoint);
        let in_handshakes = self.network.handshakes.has_outbound(&key)
            || self.network.handshakes.has_outbound_ip(hash, ip);
        let in_waiting = !allow_waiting_utp
            && self.network.dial.waiting.values().any(|&(h, p, _)| {
                h == hash && (p.socket_addr() == endpoint || p.socket_addr().ip() == ip)
            });
        let in_proxy = self
            .network
            .dial
            .in_flight_proxy
            .iter()
            .any(|&(h, a)| h == hash && (a == endpoint || a.ip() == ip));
        (in_handshakes || in_waiting || in_proxy)
            .then_some(PreAdmissionRejectReason::PendingDialRace)
    }

    pub(super) fn dial_staggered_utp_fallbacks(&mut self) {
        if self.network.port.is_none()
            || self.work.closing
            || self.network.dial.proxy.is_some()
            || self.network.handshakes.is_full_for(false)
        {
            return;
        }
        let (_, tcp_ok, _) = transport_prefs(&self.inbox.config.raw_settings);
        if !tcp_ok {
            return;
        }
        let due = self.network.handshakes.due_utp_staggered_dials(
            &self.network.dial.waiting,
            Instant::now(),
            STAGGERED_TCP_DELAY,
        );
        let mono_secs = (self.now_utp() / 1000) as i64;
        for (_id, hash, peer) in due {
            let Some(tid) = self.inbox.state.torrents.id_by_hash(&hash) else {
                continue;
            };
            if !self
                .inbox
                .state
                .torrents
                .torrents
                .get(&tid)
                .is_some_and(accepts_wire)
            {
                continue;
            }
            let ip = peer.socket_addr().ip();
            if self.is_ip_blocked(ip) || self.network.strikes.is_banned(ip, mono_secs) {
                self.network
                    .manager
                    .note_pre_admission_reject(PreAdmissionRejectReason::BannedOrBlocked);
                continue;
            }
            let _ = self.dial_tcp_inner(peer, hash, None, true);
        }
    }

    pub(super) fn dial_peers(&mut self) {
        if self.network.port.is_none() {
            return;
        }
        let now = self.inbox.seams.clock.now_unix();
        self.drain_failed_dials();
        self.drain_handshake_retries();
        self.dial_staggered_utp_fallbacks();
        if self.network.handshakes.is_full_for(false) {
            return;
        }
        let pick = self.next_dial_candidates(now);
        let (utp_ok, tcp_ok, utp_first) = transport_prefs(&self.inbox.config.raw_settings);
        let try_utp = utp_ok && self.network.dial.proxy.is_none();
        for (id, peer) in pick {
            let endpoint = peer.socket_addr();
            let dialed = 'dial: {
                let Some(entry) = self.inbox.state.torrents.torrents.get(&id) else {
                    break 'dial false;
                };
                let hash = entry.torrent.info_hash;
                if let Some(reason) = self.outbound_dial_conflict(Some(id), hash, endpoint, false) {
                    self.network.manager.note_pre_admission_reject(reason);
                    break 'dial false;
                }
                let pex_no_utp =
                    self.network.manager.candidate_utp_capable(id, endpoint) == Some(false);
                let prefer_tcp = tcp_ok && (pex_no_utp || self.prefers_tcp(endpoint, now));
                let (now_utp, net) = (self.now_utp(), &mut self.network);
                let mut dial_utp = || {
                    if net.dial.waiting.len() >= UTP_WAITING_CAP {
                        return false;
                    }
                    let Ok(conn) = net.utp.connect(endpoint, now_utp) else {
                        return false;
                    };
                    net.dial.waiting.insert(conn, (hash, peer, false));
                    net.handshakes
                        .note_utp_dial_started(conn, hash, peer, Instant::now());
                    true
                };
                if !prefer_tcp && utp_first && try_utp && dial_utp() {
                    break 'dial true;
                }
                if !tcp_ok {
                    break 'dial !utp_first && try_utp && dial_utp();
                }
                self.dial_tcp(peer, hash)
                    .inspect_err(|e| log::debug!("Peer dial admission failed: {e}"))
                    .unwrap_or(false)
            };
            if !dialed {
                let manager = &mut self.network.manager;
                manager.undo_dial_attempt(id, endpoint, now);
            }
        }
    }

    pub(super) fn dial_tcp(&mut self, peer: PeerAddr, hash: InfoHash) -> Result<bool, EngineError> {
        self.dial_tcp_with_plain(peer, hash, None)
    }

    pub(super) fn dial_tcp_with_plain(
        &mut self,
        peer: PeerAddr,
        hash: InfoHash,
        plain_override: Option<bool>,
    ) -> Result<bool, EngineError> {
        self.dial_tcp_inner(peer, hash, plain_override, false)
    }

    fn dial_tcp_inner(
        &mut self,
        peer: PeerAddr,
        hash: InfoHash,
        plain_override: Option<bool>,
        allow_waiting_utp: bool,
    ) -> Result<bool, EngineError> {
        let endpoint = peer.socket_addr();
        let tid = self.inbox.state.torrents.id_by_hash(&hash);
        if let Some(reason) = self.outbound_dial_conflict(tid, hash, endpoint, allow_waiting_utp) {
            self.network.manager.note_pre_admission_reject(reason);
            return Ok(false);
        }
        let deadline = Instant::now() + HANDSHAKE_TIMEOUT;
        let binds = self.network.discovery.policy.binds();
        let family = binds.family_policy();
        let attempt =
            super::actor_settings::handshake_attempt(peer, TransportKind::Tcp, Some(hash));
        if let Some(proxy) = self.network.dial.proxy.clone() {
            return self.dial_proxy(proxy, attempt, deadline, plain_override);
        }
        self.schedule_outbound_tcp(attempt, deadline, plain_override, async move {
            let stream = connect_tcp(endpoint, Some(binds)).await?;
            PeerTransport::tcp(stream, peer, family)
        })
    }

    fn dial_proxy(
        &mut self,
        proxy: ProxyConfig,
        attempt: HandshakeAttempt,
        deadline: Instant,
        plain_override: Option<bool>,
    ) -> Result<bool, EngineError> {
        let target = (
            attempt.expected_hash.unwrap_or(InfoHash([0; 20])),
            attempt.peer.socket_addr(),
        );
        if self.network.dial.in_flight_proxy.contains(&target) {
            return Ok(false);
        }
        self.work.reserve()?;
        let tls = if proxy.scheme() == ProxyScheme::Https {
            if self.network.tls.is_none() {
                self.network.tls = Some(SharedTlsConfig::from_env(&self.inbox.seams.env)?);
            }
            self.network.tls.clone()
        } else {
            None
        };
        let context = self.handshake_context_for(PeerDirection::Outbound)?;
        if plain_override == Some(true) && context.mode == EncryptionMode::EncryptionRequired {
            return Ok(false);
        }
        let mut pool = DnsProcPool::new(4);
        let mut aborted = self.network.http_cancel.subscribe();
        let binds = self.network.discovery.policy.binds();
        let family = binds.family_policy();
        let generation = self.network.local.generation;
        self.network.dial.in_flight_proxy.insert(target);
        if let Err(err) = self.work.spawn(async move {
            let mut proxy_ok = None;
            let operation = async {
                let (addr, p_ref, t_ref) = (attempt.peer.socket_addr(), Some(&proxy), tls.as_ref());
                let host = addr.ip().to_string();
                let dial = PeerTransport::dial_tcp(&mut pool, &host, addr.port(), family, p_ref, t_ref, Some(binds));
                let dialed = timeout_at(deadline, dial)
                    .await
                    .map_err(|e| (io::Error::new(io::ErrorKind::TimedOut, e).into(), None))
                    .and_then(|r| r.map_err(|err| (err, None)))
                    .map_err(|(err, retry): (EngineError, _)| (pre_handshake_tcp_dial(err), retry));
                proxy_ok = Some(dialed.is_ok());
                let hs_deadline = Instant::now() + HANDSHAKE_TIMEOUT;
                context
                    .run_planned(dialed?, attempt, None, plain_override, hs_deadline)
                    .await
                    .map_err(|(e, retry)| (post_tcp_dial(e), retry))
            };
            let (result, retry) = tokio::select! {
                biased;
                _ = aborted.wait_for(|c| *c) => (Err(crate::session::EngineHandleError::Closed.into()), None),
                res = operation => match res {
                    Ok(ready) => (Ok(ready), None),
                    Err((err, retry)) => (Err(err), retry),
                },
            };
            Completion::Dial(Box::new(DialDone { generation, target, result, retry, proxy_ok }))
        }) {
            self.network.dial.in_flight_proxy.remove(&target);
            return Err(err);
        }
        Ok(true)
    }

    pub(super) fn finish_dial(&mut self, done: DialDone) {
        self.drain_handshake_feedback();
        if let Some(ok) = done.proxy_ok {
            self.network.discovery.announcer.net_counters().proxy(ok);
        }
        if done.generation != self.network.local.generation {
            return self.pump_http();
        }
        self.network.dial.in_flight_proxy.remove(&done.target);
        if !self.work.closing {
            if let Some(retry) = done.retry {
                self.network.handshakes.push_retry(retry);
            } else if let Err(ref err) = done.result {
                let timed_out =
                    matches!(err, EngineError::Io(e) if e.kind() == io::ErrorKind::TimedOut);
                self.record_dial_err(done.target.0, done.target.1, timed_out);
            }
            let _ = self.on_handshake(Ok(done.result));
            self.pump_http();
        }
    }

    pub(in crate::session::actor) fn encryption_mode(&self) -> EncryptionMode {
        let raw = &self.inbox.config.raw_settings;
        match raw.get("encryption").and_then(Value::as_str) {
            Some("required") => EncryptionMode::EncryptionRequired,
            Some("allowed") => EncryptionMode::ClearPreferred,
            _ => EncryptionMode::EncryptionPreferred,
        }
    }

    pub(in crate::session::actor) fn now_utp(&self) -> u64 {
        self.network.timers.utp_millis(Instant::now())
    }

    pub(in crate::session::actor) fn on_utp_command(
        &mut self,
        cmd: UtpCommand,
    ) -> Result<(), EngineError> {
        let now = self.now_utp();
        if let Err(UtpCmdErr::Fail(id)) = apply_utp_command(&mut self.network.utp, cmd, now) {
            match self.find_utp_peer(id) {
                Some(peer) => self.disconnect_with(peer, DisconnectReason::IoError),
                None => close_conn(&mut self.network.utp, id, now),
            }
        }
        let events = self.network.utp.drain_events();
        self.on_utp_events(events)
    }

    pub(in crate::session::actor) fn find_utp_peer(
        &self,
        id: UtpConnectionId,
    ) -> Option<PeerConnectionId> {
        self.network
            .utp_ids
            .iter()
            .find_map(|(&p, &s)| (id == s).then_some(p))
    }

    #[cfg(test)]
    pub(in crate::session::actor) fn disconnect(&mut self, peer: PeerConnectionId) {
        self.disconnect_with(peer, DisconnectReason::StopOrShutdown);
    }

    pub(in crate::session::actor) fn has_pending_outbound_utp(&mut self) -> bool {
        let mono = (self.now_utp() / 1000) as i64;
        !self.network.handshakes.is_full_for(false)
            && self.network.dial.waiting.values().any(|&(h, p, conn)| {
                let a = p.socket_addr();
                conn && !self.inbox.state.blocklist.is_blocked(a.ip())
                    && !self.network.strikes.is_banned(a.ip(), mono)
                    && self.network.handshakes.can_start_outbound((h, a))
            })
    }

    pub(in crate::session::actor) fn drain_handshake_retries(&mut self) {
        self.drain_handshake_feedback();
        let now = self.now_utp();
        for id in self.network.handshakes.take_closed_utp() {
            self.network.dial.waiting.remove(&id);
            self.network.handshakes.clear_utp_dial(&id);
            close_conn(&mut self.network.utp, id, now);
        }
        let (_, tcp_ok, _) = transport_prefs(&self.inbox.config.raw_settings);
        let (mode, mono_secs) = (self.encryption_mode(), (now / 1000) as i64);
        for retry in self.network.handshakes.take_retries() {
            let from = retry.utp.map_or(TransportKind::Tcp, |_| TransportKind::Utp);
            if let Some(id) = retry.utp {
                self.network.dial.waiting.remove(&id);
                self.network.handshakes.clear_utp_dial(&id);
                close_conn(&mut self.network.utp, id, now);
            }
            let (addr, tor) = (retry.peer.socket_addr(), &self.inbox.state.torrents);
            let ok_tor = tor
                .id_by_hash(&retry.hash)
                .and_then(|id| tor.torrents.get(&id))
                .is_some_and(accepts_wire);
            let plain = matches!(retry.plan, RetryPlan::RetryPlain { .. });
            let blocked = self.is_ip_blocked(addr.ip());
            let can = !self.work.closing
                && tcp_ok
                && ok_tor
                && !blocked
                && !(plain && mode == EncryptionMode::EncryptionRequired)
                && !self.network.strikes.is_banned(addr.ip(), mono_secs);
            let started = can
                && self
                    .dial_tcp_with_plain(retry.peer, retry.hash, Some(plain))
                    .unwrap_or(false);
            if started {
                self.tel_aux.mse_counts.record_retry(from, Some(retry.plan));
            } else if !self.work.closing {
                self.record_dial_err(retry.hash, addr, false);
            }
        }
    }
}
