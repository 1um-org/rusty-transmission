//! Peer endpoints and single-owner socket task interfaces.

pub mod choke;
pub mod handshake;
pub mod io;
pub mod mgr;
pub mod pex;
pub mod utp;
pub mod webseed;
pub mod wire;
pub mod wishlist;

#[cfg(test)]
mod wishlist_tests;

use std::future::Future;
use std::io::Error as IoError;
use std::net::SocketAddr;

use bytes::Bytes;

use crate::error::EngineError;
use crate::net::{FamilyPolicy, IpFamily};
use crate::torrent::TorrentId;

pub use webseed::{HttpWebseedFetch, Webseed, WebseedKind};
pub use wire::{
    BlockRequest, PeerIoChannels, PeerIoEventSender, PeerIoEvents, PeerIoMailbox, peer_io_channels,
    peer_io_event_channel,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PeerAddr(SocketAddr);

impl PeerAddr {
    pub fn new(address: SocketAddr) -> Result<Self, EngineError> {
        if address.port() == 0
            || address.ip().is_unspecified()
            || address.ip().is_multicast()
            || matches!(address, SocketAddr::V4(addr) if addr.ip().is_broadcast())
            || matches!(address, SocketAddr::V6(addr) if addr.ip().to_ipv4_mapped().is_some())
        {
            return Err(
                IoError::new(std::io::ErrorKind::InvalidInput, "invalid peer endpoint").into(),
            );
        }
        Ok(Self(address))
    }

    pub const fn socket_addr(self) -> SocketAddr {
        self.0
    }

    pub const fn family(self) -> IpFamily {
        IpFamily::of(self.0.ip())
    }

    pub fn require_family(self, policy: FamilyPolicy) -> Result<Self, EngineError> {
        policy.require(self.family())?;
        Ok(self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportKind {
    Tcp,
    Utp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeerDirection {
    Inbound,
    Outbound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeerSource {
    Incoming,
    Lpd,
    Tracker,
    Dht,
    Pex,
    Resume,
    Ltep,
}

/// Session-assigned identity. An address alone cannot distinguish a reconnected peer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PeerConnectionId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeerConnection {
    pub id: PeerConnectionId,
    pub torrent: TorrentId,
    pub addr: PeerAddr,
    pub transport: TransportKind,
    pub direction: PeerDirection,
}

pub enum PeerIoCommand {
    /// Reservation is released as bytes leave the queue, including on cancellation.
    Write {
        data: Bytes,
        upload_credit: usize,
    },
    ReadAllowance(usize),
    Bandwidth {
        read: usize,
        write: usize,
    },
    Close,
}

pub enum PeerIoEvent {
    Read {
        peer: PeerConnectionId,
        bytes: Bytes,
    },
    Written {
        peer: PeerConnectionId,
        bytes: usize,
        upload_credit: usize,
    },
    UploadReleased {
        peer: PeerConnectionId,
        bytes: usize,
    },
    Closed {
        peer: PeerConnectionId,
        error: Option<IoError>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WebseedRequest<'a> {
    pub torrent: TorrentId,
    pub block: BlockRequest,
    pub file_path: &'a str,
    pub file_offset: u64,
    pub length: u32,
}

pub trait WebseedSource {
    /// Fetch the requested file range. A block can consist of ranges in multiple files.
    fn fetch_range(
        &mut self,
        request: WebseedRequest<'_>,
    ) -> impl Future<Output = Result<Bytes, EngineError>> + Send;
}
