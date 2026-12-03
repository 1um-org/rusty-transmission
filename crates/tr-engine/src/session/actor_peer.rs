//! Attach transports and apply peer events to current torrents.

use std::future::{Future, ready};
use std::io;

use tokio::task::JoinError;
use tokio::time::Instant;
use tr_codec::InfoHash;

use crate::discovery::DiscoveryPolicy;
use crate::error::EngineError;
use crate::peer::handshake::mse::{DhPool, drive_mse_handshake};
use crate::peer::handshake::{
    EncryptionMode, HandshakeAttempt, HandshakeMediator, HandshakeTorrent,
};
use crate::peer::io::PeerTransport;
use crate::peer::utp::{UtpCommand, UtpEvent, UtpMux};
use crate::peer::{PeerAddr, PeerConnectionId};
use crate::seams::RngMode;
use crate::session::listeners::{AcceptedPeer, HANDSHAKE_TIMEOUT};
use crate::session::on_peer::PeerControl;
use crate::torrent::TorrentId;

use super::actor_network::HandshakeReady;
use super::actor_settings::handshake_attempt;
use super::{SessionActor, accepts_wire, apply_utp_command, close_conn};

impl SessionActor {
    pub(super) fn on_tcp(&mut self, peer: AcceptedPeer) -> Result<(), EngineError> {
        if self.network.handshakes.is_full()
            || self.network.manager.total_connected() >= self.network.manager.global_limit
            || self.inbox.state.blocklist.is_blocked(peer.remote.ip())
        {
            return Ok(());
        }
        let addr = PeerAddr::new(peer.remote)?;
        let family = self.network.discovery.policy.family_policy();
        let transport = PeerTransport::tcp(peer.stream, addr, family)?;
        let attempt = handshake_attempt(addr, transport.kind(), None);
        self.schedule_handshake(attempt, peer.expires, None, ready(Ok(transport)))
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
                    let hash = self.network.dial.waiting.get(&id).map(|dial| dial.0);
                    let at_cap = incoming
                        && self.network.manager.total_connected()
                            >= self.network.manager.global_limit;
                    if (!incoming && hash.is_none())
                        || at_cap
                        || self.network.handshakes.is_full()
                        || self.inbox.state.blocklist.is_blocked(remote.ip())
                    {
                        let now = self.now_utp();
                        close_conn(&mut self.network.utp, id, now);
                        continue;
                    }
                    let peer = PeerAddr::new(remote)?;
                    let family = self.network.discovery.policy.family_policy();
                    let transport = PeerTransport::utp(stream, peer, family)?;
                    let attempt = handshake_attempt(peer, transport.kind(), hash);
                    self.schedule_handshake(
                        attempt,
                        Instant::now() + HANDSHAKE_TIMEOUT,
                        Some(id),
                        ready(Ok(transport)),
                    )?;
                }
                UtpEvent::Closed(id) | UtpEvent::TimedOut(id) | UtpEvent::Reset(id) => {
                    self.retry_utp_tcp(id);
                    if let Some(peer) = self.find_utp_peer(id) {
                        self.disconnect(peer);
                    }
                }
                UtpEvent::Readable(_) => {}
            }
        }
        Ok(())
    }

    pub(super) fn on_utp_command(&mut self, command: UtpCommand) -> Result<(), EngineError> {
        let now = self.now_utp();
        if let Err(id) = apply_utp_command(&mut self.network.utp, command, now) {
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
    ) -> Result<(), EngineError> {
        let context = self.handshake_context()?;
        let queued = self
            .network
            .handshakes
            .try_start_until(expires, async move {
                context.run(transport.await?, attempt, utp).await
            })?;
        if !queued && let Some(id) = utp {
            let now = self.now_utp();
            close_conn(&mut self.network.utp, id, now);
        }
        Ok(())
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
        let Ok(Ok(ready)) = ready else {
            return Ok(());
        };
        let torrent = ready.outcome.torrent.torrent;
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
            self.network.peers_by_id.insert(peer, torrent);
            if let Some(id) = ready.utp {
                self.network.dial.waiting.remove(&id);
                self.network.utp_ids.insert(peer, id);
            }
            self.prime_peer(peer, torrent);
            self.touch_view();
        } else if let Some(id) = ready.utp {
            let now = self.now_utp();
            close_conn(&mut self.network.utp, id, now);
        }
        Ok(())
    }

    pub(super) fn disconnect(&mut self, peer: PeerConnectionId) {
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

struct TorrentCatalog {
    policy: DiscoveryPolicy,
    torrents: Vec<HandshakeTorrent>,
}

impl HandshakeMediator for TorrentCatalog {
    fn lookup(&self, hash: &InfoHash) -> Option<HandshakeTorrent> {
        self.torrents
            .iter()
            .copied()
            .find(|entry| &entry.info_hash == hash)
    }

    fn lookup_obfuscated(&self, hash: &[u8; 20]) -> Option<HandshakeTorrent> {
        self.torrents
            .iter()
            .copied()
            .find(|entry| &entry.obfuscated_hash() == hash)
    }

    fn allows_dht(&self, torrent: TorrentId, peer: PeerAddr) -> bool {
        self.torrents
            .iter()
            .find(|entry| entry.torrent == torrent)
            .is_some_and(|entry| self.policy.allows_dht(entry.private, peer.family()))
    }

    fn set_utp_failed(&mut self, _hash: InfoHash, _peer: PeerAddr) {
        // This catalog serves incoming handshakes. Only outbound uTP attempts report failures.
    }
}

pub(super) fn torrent_changed(id: crate::torrent::TorrentId) -> crate::session::EngineEvent {
    crate::session::EngineEvent::TorrentChanged(u32::try_from(id.0).unwrap_or(u32::MAX))
}

pub(super) struct HandshakeContext {
    catalog: TorrentCatalog,
    mode: EncryptionMode,
    rng: RngMode,
}

impl HandshakeContext {
    pub(super) async fn run(
        mut self,
        mut transport: PeerTransport,
        attempt: HandshakeAttempt,
        utp: Option<crate::peer::utp::UtpConnectionId>,
    ) -> Result<HandshakeReady, EngineError> {
        let outcome = drive_mse_handshake(
            &mut transport,
            attempt,
            self.mode,
            &self.catalog,
            &mut DhPool::default(),
            &mut self.rng,
            false,
        )
        .await
        .map_err(io::Error::other)?;
        Ok(HandshakeReady {
            outcome,
            transport,
            utp,
        })
    }
}
