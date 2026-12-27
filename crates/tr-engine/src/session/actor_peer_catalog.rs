#![forbid(unsafe_code)]

//! Handshake catalog, driver, DH key pool recycling, and bounded outbound reconnect retries.

use std::future::Future;
use std::time::Duration;

use tokio::sync::mpsc;
use tokio::time::Instant;
use tr_codec::InfoHash;

use crate::discovery::DiscoveryPolicy;
use crate::error::EngineError;
use crate::peer::handshake::mse::{
    DhPool, HandshakeFeedback, Req2Index, drive_mse_with_plain, plan_reconnect,
};
use crate::peer::handshake::{
    EncryptionMode, HandshakeAttempt, HandshakeError, HandshakeMediator, HandshakeTorrent,
};
use crate::peer::utp::UtpConnectionId;
use crate::peer::{PeerAddr, PeerConnectionId, PeerDirection, TransportKind, io::PeerTransport};
use crate::seams::RngMode;
use crate::session::EngineEvent;
use crate::session::actor::{
    SessionActor, accepts_wire, actor_network::HandshakeReady, close_conn,
};
use crate::session::listeners::HandshakeRetry;
use crate::session::on_peer::PeerControl;
use crate::stats::telemetry::DisconnectReason;
use crate::torrent::TorrentId;

pub(super) struct TorrentCatalog {
    pub(super) policy: DiscoveryPolicy,
    pub(super) torrents: Vec<HandshakeTorrent>,
    pub(super) index: Option<Req2Index>,
    pub(super) utp_failed: Option<(InfoHash, PeerAddr)>,
}

impl HandshakeMediator for TorrentCatalog {
    fn lookup(&self, hash: &InfoHash) -> Option<HandshakeTorrent> {
        self.torrents.iter().copied().find(|e| &e.info_hash == hash)
    }

    fn lookup_obfuscated(&self, hash: &[u8; 20]) -> Option<HandshakeTorrent> {
        self.lookup(&self.index.as_ref()?.lookup(hash)?)
    }

    fn allows_dht(&self, torrent: TorrentId, peer: PeerAddr) -> bool {
        self.torrents
            .iter()
            .find(|e| e.torrent == torrent)
            .is_some_and(|e| self.policy.allows_dht(e.private, peer.family()))
    }

    fn set_utp_failed(&mut self, hash: InfoHash, peer: PeerAddr) {
        self.utp_failed = Some((hash, peer));
    }
}

pub(in crate::session::actor) fn torrent_changed(id: TorrentId) -> EngineEvent {
    EngineEvent::TorrentChanged(u32::try_from(id.0).unwrap_or(u32::MAX))
}

pub(in crate::session::actor) struct HandshakeContext {
    pub(super) catalog: TorrentCatalog,
    pub(in crate::session::actor) mode: EncryptionMode,
    pub(super) rng: RngMode,
    pub(super) dh: DhPool,
    pub(super) feedback: Option<mpsc::Sender<HandshakeFeedback>>,
    pub(super) track: (
        Option<(InfoHash, PeerAddr)>,
        Option<TransportKind>,
        Option<Instant>,
    ),
}

impl Drop for HandshakeContext {
    fn drop(&mut self) {
        let unconsumed_dh = self.dh.pop_cached();
        let (t0, outbound_ok, due) = self.track;
        let timed_utp = outbound_ok.is_none() && due.is_some_and(|d| Instant::now() >= d);
        let utp_failed = self.catalog.utp_failed.is_some() || timed_utp;
        let target = self.catalog.utp_failed.or(t0);
        if (utp_failed || outbound_ok.is_some() || unconsumed_dh.is_some())
            && let Some(tx) = self.feedback.take()
        {
            let _ = tx.try_send(HandshakeFeedback {
                utp_failed,
                target,
                outbound_ok,
                unconsumed_dh,
            });
        }
    }
}

impl HandshakeContext {
    #[cfg(test)]
    pub(in crate::session::actor) fn has_obfuscated_index(&self) -> bool {
        self.catalog.index.is_some()
    }

    #[cfg(test)]
    pub(in crate::session::actor) fn peer_id_for(
        &self,
        hash: InfoHash,
    ) -> Option<tr_codec::PeerId> {
        let found = self.catalog.torrents.iter().find(|t| t.info_hash == hash);
        found.map(|t| t.peer_id)
    }

    pub(in crate::session::actor) async fn run_planned(
        mut self,
        mut transport: PeerTransport,
        attempt: HandshakeAttempt,
        utp: Option<UtpConnectionId>,
        plain_override: Option<bool>,
        deadline: Instant,
    ) -> Result<HandshakeReady, (EngineError, Option<HandshakeRetry>)> {
        if attempt.direction == PeerDirection::Outbound {
            self.track.0 = attempt.expected_hash.map(|h| (h, attempt.peer));
            self.track.2 = (attempt.transport == TransportKind::Utp).then_some(deadline);
        }
        let was_plain = self.mode != EncryptionMode::EncryptionRequired
            && plain_override.unwrap_or(
                attempt.direction == PeerDirection::Outbound
                    && self.mode == EncryptionMode::ClearPreferred,
            );
        let fut = drive_mse_with_plain(
            &mut transport,
            attempt,
            self.mode,
            &self.catalog,
            &mut self.dh,
            &mut self.rng,
            was_plain,
        );
        let res = tokio::time::timeout_at(deadline, fut)
            .await
            .unwrap_or(Err(HandshakeError::Timeout));
        match res {
            Ok(outcome) => {
                if attempt.direction == PeerDirection::Outbound {
                    self.track.0 = Some((outcome.torrent.info_hash, outcome.peer));
                    self.track.1 = Some(attempt.transport);
                }
                Ok(HandshakeReady {
                    outcome,
                    transport,
                    utp,
                })
            }
            Err(err) => {
                let retry = plain_override
                    .is_none()
                    .then(|| plan_reconnect(attempt, self.mode, was_plain, &err, &mut self.catalog))
                    .flatten()
                    .and_then(|plan| {
                        let (peer, hash) = (attempt.peer, attempt.expected_hash?);
                        Some(HandshakeRetry {
                            hash,
                            peer,
                            plan,
                            utp,
                        })
                    });
                Err((
                    super::actor_peer_pre::handshake_error_with_mode(err, was_plain),
                    retry,
                ))
            }
        }
    }
}

impl SessionActor {
    pub(in crate::session::actor) fn handshake_context(
        &mut self,
    ) -> Result<HandshakeContext, EngineError> {
        let dir = if self.has_pending_outbound_utp() {
            PeerDirection::Outbound
        } else {
            PeerDirection::Inbound
        };
        self.handshake_context_for(dir)
    }

    pub(in crate::session::actor) fn handshake_context_for(
        &mut self,
        direction: PeerDirection,
    ) -> Result<HandshakeContext, EngineError> {
        self.drain_handshake_feedback();
        let (mode, outbound) = (self.encryption_mode(), direction == PeerDirection::Outbound);
        let all = &self.inbox.state.torrents.torrents;
        let accepted: Vec<_> = all
            .values()
            .filter(|e| self.accepts_handshake(e))
            .map(|e| {
                let private = e.torrent.metainfo.as_ref().is_some_and(|m| m.is_private);
                (e.torrent.id, e.torrent.info_hash, private)
            })
            .collect();
        let torrents = accepted
            .into_iter()
            .map(|(torrent, info_hash, private)| HandshakeTorrent {
                torrent,
                info_hash,
                peer_id: if private {
                    self.identity.of(info_hash).0
                } else {
                    self.network.peer_id
                },
                private,
            })
            .collect();
        let index = (!outbound).then(|| self.network.mse_index.clone());
        let (policy, utp_failed) = (self.network.discovery.policy, None);
        let catalog = TorrentCatalog {
            policy,
            torrents,
            index,
            utp_failed,
        };
        let rng = match &mut self.inbox.seams.rng {
            RngMode::Os => RngMode::Os,
            s @ RngMode::Seeded(_) => RngMode::Seeded(s.next_u64()?),
        };
        let mut dh = DhPool::default();
        if !(outbound && mode == EncryptionMode::ClearPreferred)
            && let Some(pair) = self.network.manager.hs_aux.0.pop_cached()
        {
            dh.maybe_recycle_dh(pair, false);
        }
        let feedback = Some(self.network.manager.hs_aux.2.clone());
        Ok(HandshakeContext {
            catalog,
            mode,
            rng,
            dh,
            feedback,
            track: (None, None, None),
        })
    }

    pub(in crate::session::actor) fn schedule_outbound_tcp(
        &mut self,
        attempt: HandshakeAttempt,
        expires: Instant,
        plain_override: Option<bool>,
        transport: impl Future<Output = Result<PeerTransport, EngineError>> + Send + 'static,
    ) -> Result<bool, EngineError> {
        let Some(hash) = attempt.expected_hash else {
            return Ok(false);
        };
        let key = (hash, attempt.peer.socket_addr());
        if !self.network.handshakes.can_start_outbound(key) {
            return Ok(false);
        }
        let ctx = self.handshake_context_for(PeerDirection::Outbound)?;
        if plain_override == Some(true) && ctx.mode == EncryptionMode::EncryptionRequired {
            return Ok(false);
        }
        let fut = super::actor_peer_pre::drive_scheduled_handshake(
            ctx,
            attempt,
            None,
            plain_override,
            expires,
            transport,
        );
        self.network.handshakes.try_start_outbound_planned(
            key,
            None,
            expires + Duration::from_millis(50),
            fut,
        )
    }

    pub(in crate::session::actor) fn disconnect_with(
        &mut self,
        peer: PeerConnectionId,
        reason: DisconnectReason,
    ) {
        let tor_map = &self.inbox.state.torrents.torrents;
        if reason == DisconnectReason::StopOrShutdown
            && !self.work.closing
            && let Some(a) = self.network.book.get(peer)
            && let Some(e) = tor_map
                .get(&a.connection.torrent)
                .filter(|e| accepts_wire(e))
            && e.torrent.has_metadata()
            && a.inbound.availability().size() != e.torrent.blocks.piece_count() as usize
        {
            self.network.manager.telemetry_mut().note_metadata_reset();
        }
        self.work.clear_peer_uploads(peer);
        let st = &mut self.inbox.state;
        let mut ctl = PeerControl {
            manager: &mut self.network.manager,
            bandwidth: &mut st.bandwidth,
            pool: &mut st.blocks,
        };
        self.network.book.disconnect_with(&mut ctl, peer, reason);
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
