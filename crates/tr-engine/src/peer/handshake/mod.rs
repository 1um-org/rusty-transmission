//! Shared handshake admission, lookup, and stream handoff contracts.

pub mod bt;
pub mod mse;

#[cfg(test)]
mod handshake_tests;

use std::collections::BTreeMap;
use std::future::Future;
use std::io;
use std::time::{Duration, Instant};

use bytes::Bytes;
use tr_codec::crypto::Rc4;
use tr_codec::{CodecError, InfoHash, PeerId};

pub use tr_codec::wire::handshake_frame::{BtHandshakeFlags, EncryptionMode, req2_hash};

use crate::peer::{PeerAddr, PeerDirection, TransportKind};
use crate::torrent::TorrentId;

pub const MAX_PENDING_HANDSHAKES: usize = 64;
pub const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HandshakeTorrent {
    pub torrent: TorrentId,
    pub info_hash: InfoHash,
    pub peer_id: PeerId,
    pub private: bool,
}

impl HandshakeTorrent {
    pub fn obfuscated_hash(self) -> [u8; 20] {
        req2_hash(&self.info_hash)
    }
}

/// The session supplies copied torrent data so a handshake never borrows a torrent across I/O.
pub trait HandshakeMediator {
    fn lookup(&self, hash: &InfoHash) -> Option<HandshakeTorrent>;
    fn lookup_obfuscated(&self, hash: &[u8; 20]) -> Option<HandshakeTorrent>;
    fn allows_dht(&self, torrent: TorrentId, peer: PeerAddr) -> bool;
    fn set_utp_failed(&mut self, hash: InfoHash, peer: PeerAddr);
}

pub fn advertised_flags(
    mediator: &impl HandshakeMediator,
    torrent: HandshakeTorrent,
    peer: PeerAddr,
) -> BtHandshakeFlags {
    BtHandshakeFlags::for_dht(!torrent.private && mediator.allows_dht(torrent.torrent, peer))
}

pub struct HandshakeCiphers {
    pub read: Rc4,
    pub write: Rc4,
}

pub enum HandshakeCrypto {
    Plaintext,
    Rc4(Box<HandshakeCiphers>),
}

/// Ciphers are positioned after the handshake. Buffered peer-wire bytes are already decoded.
pub struct HandshakeOutcome {
    pub torrent: HandshakeTorrent,
    pub peer: PeerAddr,
    pub peer_id: PeerId,
    pub flags: BtHandshakeFlags,
    pub transport: TransportKind,
    pub direction: PeerDirection,
    pub crypto: HandshakeCrypto,
    pub buffered: Bytes,
}

#[derive(Debug, thiserror::Error)]
pub enum HandshakeError {
    #[error("handshake queue is full")]
    Capacity,
    #[error("peer handshake timed out")]
    Timeout,
    #[error("peer handshake refers to an unknown torrent")]
    UnknownTorrent,
    #[error("peer handshake refers to a different torrent")]
    WrongTorrent,
    #[error("peer handshake used our own peer ID")]
    SelfConnection,
    #[error(transparent)]
    Codec(#[from] CodecError),
    #[error(transparent)]
    Io(#[from] io::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HandshakeId(u64);

#[derive(Debug, Clone, Copy)]
pub struct HandshakeAttempt {
    pub peer: PeerAddr,
    pub transport: TransportKind,
    pub direction: PeerDirection,
    pub expected_hash: Option<InfoHash>,
}

impl HandshakeAttempt {
    pub fn report_failure(self, mediator: &mut impl HandshakeMediator, error: &HandshakeError) {
        if matches!(error, HandshakeError::Timeout)
            && self.transport == TransportKind::Utp
            && self.direction == PeerDirection::Outbound
            && let Some(hash) = self.expected_hash
        {
            mediator.set_utp_failed(hash, self.peer);
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PendingHandshake {
    pub id: HandshakeId,
    pub attempt: HandshakeAttempt,
    pub deadline: Instant,
}

impl PendingHandshake {
    pub async fn run<T>(
        self,
        handshake: impl Future<Output = Result<T, HandshakeError>>,
    ) -> Result<T, HandshakeError> {
        let deadline = tokio::time::Instant::from_std(self.deadline);
        if tokio::time::Instant::now() >= deadline {
            return Err(HandshakeError::Timeout);
        }
        tokio::time::timeout_at(deadline, handshake)
            .await
            .map_err(|_| HandshakeError::Timeout)?
    }
}

/// A session owns the shared admission table for both incoming and outgoing handshakes.
#[derive(Default)]
pub struct HandshakeSlots {
    slots: BTreeMap<HandshakeId, PendingHandshake>,
    next: u64,
}

impl HandshakeSlots {
    pub fn begin(
        &mut self,
        attempt: HandshakeAttempt,
        now: Instant,
    ) -> Result<PendingHandshake, HandshakeError> {
        if self.slots.len() >= MAX_PENDING_HANDSHAKES {
            return Err(HandshakeError::Capacity);
        }
        let deadline = now
            .checked_add(HANDSHAKE_TIMEOUT)
            .ok_or(HandshakeError::Timeout)?;
        let id = HandshakeId(self.next);
        self.next = self.next.checked_add(1).ok_or(HandshakeError::Capacity)?;
        let pending = PendingHandshake {
            id,
            attempt,
            deadline,
        };
        self.slots.insert(id, pending);
        Ok(pending)
    }

    pub fn finish(&mut self, id: HandshakeId) -> Option<PendingHandshake> {
        self.slots.remove(&id)
    }

    pub fn expire(&mut self, now: Instant) -> Vec<PendingHandshake> {
        let mut expired = Vec::new();
        self.slots.retain(|_, slot| {
            if slot.deadline <= now {
                expired.push(*slot);
                false
            } else {
                true
            }
        });
        expired
    }

    pub fn next_deadline(&self) -> Option<Instant> {
        self.slots.values().map(|slot| slot.deadline).min()
    }

    pub fn len(&self) -> usize {
        self.slots.len()
    }

    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }
}
