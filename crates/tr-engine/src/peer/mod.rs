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
use tokio::sync::mpsc::error::TrySendError;

use crate::bandwidth::{BandwidthTree, Direction, PeerKey};
use crate::error::EngineError;
use crate::net::{FamilyPolicy, IpFamily};
use crate::peer::wire::UploadCredit;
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
        is_piece: bool,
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
        piece_bytes: usize,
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

pub fn grant_bandwidth(
    tree: &BandwidthTree,
    peer: PeerConnectionId,
    mailbox: &PeerIoMailbox,
    read: u64,
    write: u64,
) -> Result<(), TrySendError<PeerIoCommand>> {
    let peer = PeerKey(peer.0);
    let read = usize::try_from(tree.clamp(peer, Direction::Download, read)).unwrap_or(usize::MAX);
    let write = usize::try_from(tree.clamp(peer, Direction::Upload, write)).unwrap_or(usize::MAX);
    mailbox.try_send(PeerIoCommand::Bandwidth { read, write })
}

pub fn grant_bandwidth_amount(
    mailbox: &PeerIoMailbox,
    read: u64,
    write: u64,
) -> Result<(), TrySendError<PeerIoCommand>> {
    let read = usize::try_from(read).unwrap_or(usize::MAX);
    let write = usize::try_from(write).unwrap_or(usize::MAX);
    mailbox.try_send(PeerIoCommand::Bandwidth { read, write })
}

/// Charge completed I/O to the bandwidth tree. `piece_bytes` is a subset of `bytes` already charged
/// as raw traffic, so it goes to the piece history only (`consume(.., piece = true)` never touches
/// `left`), which keeps the raw budget from being debited twice.
pub fn account_io(
    tree: &mut BandwidthTree,
    credit: &mut UploadCredit,
    event: &PeerIoEvent,
    now_ms: i64,
) {
    match event {
        PeerIoEvent::Read { peer, bytes } => {
            let key = PeerKey(peer.0);
            tree.consume(key, Direction::Download, bytes.len() as u64, false, now_ms);
        }
        PeerIoEvent::Written {
            peer,
            bytes,
            upload_credit,
            piece_bytes,
        } => {
            let key = PeerKey(peer.0);
            tree.consume(key, Direction::Upload, *bytes as u64, false, now_ms);
            if *piece_bytes > 0 {
                tree.consume(key, Direction::Upload, *piece_bytes as u64, true, now_ms);
            }
            credit.release(*peer, *upload_credit);
        }
        PeerIoEvent::UploadReleased { peer, bytes } => {
            credit.release(*peer, *bytes);
        }
        PeerIoEvent::Closed { peer, .. } => {
            credit.release_peer(*peer);
        }
    }
}

/// BEP 40 canonical peer priority (`crc32c` over masked sorted IP pair, or port pair on equal IP).
pub fn bep40_priority(local: std::net::SocketAddr, remote: std::net::SocketAddr) -> u32 {
    use std::net::IpAddr;
    match (local.ip(), remote.ip()) {
        (a, b) if a == b => {
            let (a, b) = (local.port(), remote.port());
            let (lo, hi) = (a.min(b), a.max(b));
            tr_codec::crypto::crc32c(&[(lo >> 8) as u8, lo as u8, (hi >> 8) as u8, hi as u8])
        }
        (IpAddr::V4(a), IpAddr::V4(b)) => masked_crc(&a.octets(), &b.octets(), 2),
        (IpAddr::V6(a), IpAddr::V6(b)) => masked_crc(&a.octets(), &b.octets(), 6),
        _ => 0,
    }
}

fn masked_crc(a: &[u8], b: &[u8], base: usize) -> u32 {
    let (first, second) = if a <= b { (a, b) } else { (b, a) };
    let start = first
        .iter()
        .zip(second)
        .position(|(x, y)| x != y)
        .map_or(first.len(), |m| base.max(m + 1));
    let (mut buf, n) = ([0u8; 32], first.len());
    for (i, (&x, &y)) in first.iter().zip(second).enumerate() {
        let mask = if i >= start { 0x55 } else { 0xff };
        if let Some(d) = buf.get_mut(i) {
            *d = x & mask;
        }
        if let Some(d) = buf.get_mut(n + i) {
            *d = y & mask;
        }
    }
    buf.get(..n * 2).map_or(0, tr_codec::crypto::crc32c)
}

#[cfg(test)]
mod account_io_tests {
    use crate::bandwidth::{Limits, PeerKey, TorrentBandwidth, TorrentKey};
    use crate::peer::{
        BandwidthTree, Bytes, Direction, PeerConnectionId, PeerIoEvent, UploadCredit, account_io,
    };

    #[test]
    fn piece_bytes_are_not_debited_twice_from_the_raw_budget() {
        let mut tree = BandwidthTree::default();
        tree.session = Limits {
            download: Some(1_000),
            upload: Some(1_000),
        };
        let peer = PeerConnectionId(1);
        tree.put_torrent(TorrentKey(1), TorrentBandwidth::default());
        assert!(tree.set_peer_torrent(PeerKey(1), TorrentKey(1)));
        let mut credit = UploadCredit::default();
        tree.refill(Direction::Download, 1_000);
        tree.refill(Direction::Upload, 1_000);
        let read = PeerIoEvent::Read {
            peer,
            bytes: Bytes::from_static(&[0u8; 100]),
        };
        account_io(&mut tree, &mut credit, &read, 1);
        assert_eq!(tree.clamp(PeerKey(1), Direction::Download, u64::MAX), 900);
        tree.consume(PeerKey(1), Direction::Download, 40, true, 1);
        assert_eq!(tree.clamp(PeerKey(1), Direction::Download, u64::MAX), 900);
        assert!(credit.try_reserve(peer, 120));
        let written = PeerIoEvent::Written {
            peer,
            bytes: 120,
            upload_credit: 120,
            piece_bytes: 100,
        };
        account_io(&mut tree, &mut credit, &written, 2);
        assert_eq!(tree.clamp(PeerKey(1), Direction::Upload, u64::MAX), 880);
        assert_eq!(credit.used(), 0);
        account_io(&mut tree, &mut credit, &written, 3);
        assert_eq!(credit.used(), 0);
    }
}
