#![forbid(unsafe_code)]

//! Handshake catalog, driver, and bounded outbound reconnect retries.

use std::io;

use tr_codec::{InfoHash, json::Value};

use crate::discovery::DiscoveryPolicy;
use crate::error::EngineError;
use crate::peer::handshake::mse::{
    DhPool, Req2Index, RetryPlan, drive_mse_with_plain, is_timeout_error, plan_reconnect,
};
use crate::peer::handshake::{
    EncryptionMode, HandshakeAttempt, HandshakeError, HandshakeMediator, HandshakeTorrent,
};
use crate::peer::utp::{UtpCommand, UtpConnectionId, UtpMux};
use crate::peer::{PeerAddr, PeerConnectionId, PeerDirection, io::PeerTransport};
use crate::seams::RngMode;
use crate::session::actor::{
    SessionActor, accepts_wire, actor_network::HandshakeReady, apply_utp_command, close_conn,
};
use crate::session::listeners::{HandshakeRetry, UtpCmdErr};
use crate::session::on_peer::PeerControl;
use crate::session::{EngineEvent, on_io::transport_prefs};
use crate::stats::telemetry::DisconnectReason;
use crate::torrent::TorrentId;

pub(super) struct TorrentCatalog {
    pub(super) policy: DiscoveryPolicy,
    pub(super) torrents: Vec<HandshakeTorrent>,
    pub(super) index: Req2Index,
}

impl HandshakeMediator for TorrentCatalog {
    fn lookup(&self, hash: &InfoHash) -> Option<HandshakeTorrent> {
        self.torrents.iter().copied().find(|e| &e.info_hash == hash)
    }

    fn lookup_obfuscated(&self, hash: &[u8; 20]) -> Option<HandshakeTorrent> {
        self.lookup(&self.index.lookup(hash)?)
    }

    fn allows_dht(&self, torrent: TorrentId, peer: PeerAddr) -> bool {
        self.torrents
            .iter()
            .find(|e| e.torrent == torrent)
            .is_some_and(|e| self.policy.allows_dht(e.private, peer.family()))
    }

    fn set_utp_failed(&mut self, _hash: InfoHash, _peer: PeerAddr) {}
}

pub(in crate::session::actor) fn torrent_changed(id: TorrentId) -> EngineEvent {
    EngineEvent::TorrentChanged(u32::try_from(id.0).unwrap_or(u32::MAX))
}

pub(in crate::session::actor) struct HandshakeContext {
    pub(super) catalog: TorrentCatalog,
    pub(in crate::session::actor) mode: EncryptionMode,
    pub(super) rng: RngMode,
}

impl HandshakeContext {
    pub(in crate::session::actor) async fn run_planned(
        mut self,
        mut transport: PeerTransport,
        attempt: HandshakeAttempt,
        utp: Option<UtpConnectionId>,
        plain_override: Option<bool>,
        deadline: tokio::time::Instant,
    ) -> Result<HandshakeReady, (EngineError, Option<HandshakeRetry>)> {
        let was_plain = self.mode != EncryptionMode::EncryptionRequired
            && plain_override.unwrap_or(
                attempt.direction == PeerDirection::Outbound
                    && self.mode == EncryptionMode::ClearPreferred,
            );
        let mut dh = DhPool::default();
        let fut = drive_mse_with_plain(
            &mut transport,
            attempt,
            self.mode,
            &self.catalog,
            &mut dh,
            &mut self.rng,
            was_plain,
        );
        let res = tokio::time::timeout_at(deadline, fut)
            .await
            .unwrap_or(Err(HandshakeError::Timeout));
        match res {
            Ok(outcome) => Ok(HandshakeReady {
                outcome,
                transport,
                utp,
            }),
            Err(err) => {
                let retry = plain_override
                    .is_none()
                    .then(|| plan_reconnect(attempt, self.mode, was_plain, &err, &mut self.catalog))
                    .flatten()
                    .and_then(|plan| {
                        attempt.expected_hash.map(|hash| HandshakeRetry {
                            hash,
                            peer: attempt.peer,
                            plan,
                            utp,
                        })
                    });
                let kind = if is_timeout_error(&err) {
                    io::ErrorKind::TimedOut
                } else {
                    io::ErrorKind::Other
                };
                Err((io::Error::new(kind, err).into(), retry))
            }
        }
    }
}

impl SessionActor {
    pub(in crate::session::actor) fn encryption_mode(&self) -> EncryptionMode {
        let raw = &self.inbox.config.raw_settings;
        match raw.get("encryption").and_then(Value::as_str) {
            Some("required") => EncryptionMode::EncryptionRequired,
            Some("allowed") => EncryptionMode::ClearPreferred,
            _ => EncryptionMode::EncryptionPreferred,
        }
    }

    pub(in crate::session::actor) fn handshake_context(
        &mut self,
    ) -> Result<HandshakeContext, EngineError> {
        let mode = self.encryption_mode();
        let all = &self.inbox.state.torrents.torrents;
        let torrents = all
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

    pub(in crate::session::actor) fn drain_handshake_retries(&mut self) {
        let now = self.now_utp();
        for id in self.network.handshakes.take_closed_utp() {
            self.network.dial.waiting.remove(&id);
            close_conn(&mut self.network.utp, id, now);
        }
        let (_, tcp_ok, _) = transport_prefs(&self.inbox.config.raw_settings);
        let (mode, mono_secs) = (self.encryption_mode(), (now / 1000) as i64);
        for retry in self.network.handshakes.take_retries() {
            let from = retry.utp.map_or(crate::peer::TransportKind::Tcp, |_| {
                crate::peer::TransportKind::Utp
            });
            if let Some(id) = retry.utp {
                self.network.dial.waiting.remove(&id);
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

    pub(in crate::session::actor) fn on_utp_command(
        &mut self,
        command: UtpCommand,
    ) -> Result<(), EngineError> {
        let now = self.now_utp();
        if let Err(UtpCmdErr::Fail(id)) = apply_utp_command(&mut self.network.utp, command, now) {
            if let Some(peer) = self.find_utp_peer(id) {
                self.disconnect_with(peer, DisconnectReason::IoError);
            } else {
                close_conn(&mut self.network.utp, id, now);
            }
        }
        let events = self.network.utp.drain_events();
        self.on_utp_events(events)
    }

    pub(super) fn find_utp_peer(&self, id: UtpConnectionId) -> Option<PeerConnectionId> {
        self.network
            .utp_ids
            .iter()
            .find_map(|(&peer, &stream)| (id == stream).then_some(peer))
    }

    pub(in crate::session::actor) fn now_utp(&self) -> u64 {
        self.network.timers.utp_millis(tokio::time::Instant::now())
    }

    #[cfg(test)]
    pub(in crate::session::actor) fn disconnect(&mut self, peer: PeerConnectionId) {
        self.disconnect_with(peer, DisconnectReason::StopOrShutdown);
    }

    pub(in crate::session::actor) fn disconnect_with(
        &mut self,
        peer: PeerConnectionId,
        reason: DisconnectReason,
    ) {
        self.work.clear_peer_uploads(peer);
        let state = &mut self.inbox.state;
        let mut control = PeerControl {
            manager: &mut self.network.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        self.network
            .book
            .disconnect_with(&mut control, peer, reason);
        self.network.peers_by_id.remove(&peer);
        self.network.dial.cursor.remove(&peer);
        if let Some(id) = self.network.utp_ids.remove(&peer) {
            let now = self.now_utp();
            close_conn(&mut self.network.utp, id, now);
        }
        self.touch_view();
    }
}

#[cfg(test)]
#[path = "actor_peer_retry_tests.rs"]
mod retry_tests;
