//! Peer-wire state, owned frame events, and session-wide upload reservations.

mod delivery;
pub mod inbound;
pub mod ltep_state;
pub mod outbound;
mod piece_geom;
pub mod piece_io;
mod queued;
pub mod rates;

#[cfg(test)]
mod slow_peer_tests;
#[cfg(test)]
mod wire_tests;

use std::collections::{BTreeMap, VecDeque};
use std::time::Duration;

use bytes::Bytes;
use tokio::sync::mpsc;
use tr_codec::Port;
use tr_codec::wire::handshake_frame::BtHandshakeFlags;
use tr_codec::wire::ltep::{LtepExtIds, LtepHandshake};
use tr_codec::wire::pex::UtPex;

use crate::peer::{PeerConnectionId, PeerIoCommand, PeerIoEvent};

pub const UPLOAD_CREDIT_LIMIT: usize = 12 * 1024 * 1024;
pub const KEEPALIVE_INTERVAL: Duration = Duration::from_secs(100);
pub const DEFAULT_PEER_REQUEST_LIMIT: usize = 500;
pub const PEER_IO_COMMAND_CAPACITY: usize = 256;
pub const PEER_IO_EVENT_CAPACITY: usize = 256;

#[derive(Debug, Clone, Copy, Default)]
pub struct WireOptions {
    pub dht_enabled: bool,
    pub pex_enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlockRequest {
    pub piece: u32,
    pub offset: u32,
    pub length: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WireEvent {
    KeepAlive,
    Choke(bool),
    Interested(bool),
    Have(u32),
    Bitfield(Bytes),
    HaveAll,
    HaveNone,
    Suggest(u32),
    AllowedFast(u32),
    Request(BlockRequest),
    Cancel(BlockRequest),
    Reject(BlockRequest),
    Piece {
        piece: u32,
        offset: u32,
        bytes: Bytes,
    },
    DhtPort(Port),
    ExtensionHandshake(LtepHandshake),
    PeerExchange(UtPex),
    MetadataRequest(u32),
    MetadataData {
        piece: u32,
        total_size: u32,
        bytes: Bytes,
    },
    MetadataReject(u32),
}

/// Session-side state attached to a single established peer.
pub struct PeerWire {
    pub local_choking: bool,
    pub local_interested: bool,
    pub remote_choking: bool,
    pub remote_interested: bool,
    pub remote_flags: BtHandshakeFlags,
    pub remote_extensions: LtepExtIds,
    pub remote_listen_port: Option<u16>,
    pub remote_request_limit: usize,
    pub last_received_ms: u64,
    pub last_sent_ms: u64,
    private: bool,
    metadata_requests: VecDeque<u32>,
    remote_metadata_size: Option<u32>,
}

impl PeerWire {
    pub fn new(private: bool, remote_flags: BtHandshakeFlags, now_ms: u64) -> Self {
        Self {
            local_choking: true,
            local_interested: false,
            remote_choking: true,
            remote_interested: false,
            remote_flags,
            remote_extensions: LtepExtIds::default(),
            remote_listen_port: None,
            remote_request_limit: DEFAULT_PEER_REQUEST_LIMIT,
            last_received_ms: now_ms,
            last_sent_ms: now_ms,
            private,
            metadata_requests: VecDeque::new(),
            remote_metadata_size: None,
        }
    }

    pub fn set_private(&mut self, private: bool) {
        self.private = private;
        if private {
            self.metadata_requests.clear();
            self.remote_metadata_size = None;
        }
    }

    pub(crate) const fn remote_metadata_size(&self) -> Option<u32> {
        if self.allows_metadata() {
            self.remote_metadata_size
        } else {
            None
        }
    }

    pub const fn allows_dht(&self, dht_enabled: bool) -> bool {
        !self.private && dht_enabled && self.remote_flags.dht
    }

    pub const fn allows_metadata(&self) -> bool {
        !self.private && self.remote_flags.ltep
    }

    pub const fn allows_pex(&self) -> bool {
        !self.private && self.remote_flags.ltep
    }

    pub fn keepalive_due(&self, now_ms: u64) -> bool {
        u128::from(now_ms.saturating_sub(self.last_sent_ms)) >= KEEPALIVE_INTERVAL.as_millis()
    }
}

/// All peers reserve against the same ledger, owned by the session actor.
#[derive(Default)]
pub struct UploadCredit {
    used: usize,
    by_peer: BTreeMap<PeerConnectionId, usize>,
}

impl UploadCredit {
    pub const fn used(&self) -> usize {
        self.used
    }

    pub fn peer_used(&self, peer: PeerConnectionId) -> usize {
        self.by_peer.get(&peer).copied().unwrap_or(0)
    }

    pub const fn available(&self) -> usize {
        UPLOAD_CREDIT_LIMIT - self.used
    }

    pub fn try_reserve(&mut self, peer: PeerConnectionId, bytes: usize) -> bool {
        if bytes > self.available() {
            return false;
        }
        if bytes != 0 {
            *self.by_peer.entry(peer).or_default() += bytes;
            self.used += bytes;
        }
        true
    }

    /// Returns false if the task reports bytes it never reserved.
    pub fn release(&mut self, peer: PeerConnectionId, bytes: usize) -> bool {
        if bytes == 0 {
            return true;
        }
        let Some(remaining) = self
            .by_peer
            .get_mut(&peer)
            .filter(|remaining| **remaining >= bytes)
        else {
            return false;
        };
        *remaining -= bytes;
        self.used -= bytes;
        if *remaining == 0 {
            self.by_peer.remove(&peer);
        }
        true
    }

    pub fn release_peer(&mut self, peer: PeerConnectionId) -> usize {
        let released = self.by_peer.remove(&peer).unwrap_or(0);
        self.used -= released;
        released
    }
}

pub type PeerIoMailbox = mpsc::Sender<PeerIoCommand>;
pub type PeerIoEvents = mpsc::Receiver<PeerIoEvent>;
pub type PeerIoEventSender = mpsc::Sender<PeerIoEvent>;

/// The task owns its command receiver and sends to the shared session event channel.
pub struct PeerIoChannels {
    pub commands: mpsc::Receiver<PeerIoCommand>,
    pub events: mpsc::Sender<PeerIoEvent>,
}

/// Create once per session. Each socket task gets a clone of the sender.
pub fn peer_io_event_channel() -> (PeerIoEventSender, PeerIoEvents) {
    mpsc::channel(PEER_IO_EVENT_CAPACITY)
}

pub fn peer_io_channels(events: PeerIoEventSender) -> (PeerIoMailbox, PeerIoChannels) {
    let (mailbox, commands) = mpsc::channel(PEER_IO_COMMAND_CAPACITY);
    (mailbox, PeerIoChannels { commands, events })
}
