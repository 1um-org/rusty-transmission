//! Handshake catalog and driver for inbound and outbound peer transports.

use std::io;

use tr_codec::InfoHash;

use crate::discovery::DiscoveryPolicy;
use crate::error::EngineError;
use crate::peer::PeerAddr;
use crate::peer::handshake::mse::{DhPool, Req2Index, drive_mse_handshake};
use crate::peer::handshake::{
    EncryptionMode, HandshakeAttempt, HandshakeMediator, HandshakeTorrent,
};
use crate::peer::io::PeerTransport;
use crate::seams::RngMode;
use crate::session::actor::actor_network::HandshakeReady;
use crate::torrent::TorrentId;

pub(super) struct TorrentCatalog {
    pub(super) policy: DiscoveryPolicy,
    pub(super) torrents: Vec<HandshakeTorrent>,
    pub(super) index: Req2Index,
}

impl HandshakeMediator for TorrentCatalog {
    fn lookup(&self, hash: &InfoHash) -> Option<HandshakeTorrent> {
        self.torrents
            .iter()
            .copied()
            .find(|entry| &entry.info_hash == hash)
    }

    fn lookup_obfuscated(&self, hash: &[u8; 20]) -> Option<HandshakeTorrent> {
        let info_hash = self.index.lookup(hash)?;
        self.lookup(&info_hash)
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

pub(in crate::session::actor) fn torrent_changed(
    id: crate::torrent::TorrentId,
) -> crate::session::EngineEvent {
    crate::session::EngineEvent::TorrentChanged(u32::try_from(id.0).unwrap_or(u32::MAX))
}

pub(in crate::session::actor) struct HandshakeContext {
    pub(super) catalog: TorrentCatalog,
    pub(super) mode: EncryptionMode,
    pub(super) rng: RngMode,
}

impl HandshakeContext {
    pub(in crate::session::actor) async fn run(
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
