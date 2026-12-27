use super::*;
use crate::peer::wire::{
    PeerWire, inbound::Inbound, outbound::Outbound, peer_io_channels, peer_io_event_channel,
};
use crate::peer::{
    PeerAddr, PeerConnection, PeerDirection, PeerIoChannels, TransportKind, mgr::PeerManager,
};
use crate::session::on_peer::{ActivePeer, PeerRates, PieceIo};
use crate::torrent::{Torrent, TorrentId};
use crate::{
    bandwidth::BandwidthTree, disk::cache::BlockPool, net::FamilyPolicy, seams::PrivacyProfile,
};
use bytes::{Bytes, BytesMut};
use std::collections::{BTreeMap, BTreeSet};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};
use tr_codec::{InfoHash, PeerId, wire::handshake_frame::BtHandshakeFlags};

fn add_peer(
    book: &mut PeerBook,
    tid: TorrentId,
    pid: u64,
    n: usize,
    b: tr_codec::geometry::BlockInfo,
) -> Result<PeerIoChannels, Box<dyn std::error::Error>> {
    let (tx, _rx) = peer_io_event_channel();
    let (mailbox, ch) = peer_io_channels(tx);
    let id = PeerConnectionId(pid);
    let addr = PeerAddr::new(SocketAddr::new(
        IpAddr::V4(Ipv4Addr::new(198, 51, 100, pid as u8)),
        6881,
    ))?;
    let mut wire = PeerWire::new(
        false,
        BtHandshakeFlags {
            ltep: true,
            ..Default::default()
        },
        0,
    );
    wire.remote_extensions.ut_pex = Some(1);
    book.peers.insert(
        id,
        ActivePeer {
            connection: PeerConnection {
                id,
                torrent: tid,
                addr,
                transport: TransportKind::Tcp,
                direction: PeerDirection::Outbound,
            },
            peer_id: PeerId([pid as u8; 20]),
            encrypted: false,
            wire,
            inbound: Inbound::new(Some(n)),
            pieces: PieceIo::new(b),
            input: BytesMut::new(),
            outbound: Outbound::new(id),
            reqq: UPLOAD_QUEUE_CAP,
            uploads: BTreeSet::new(),
            rates: PeerRates::default(),
            bytes_to_peer: 0,
            bytes_to_client: 0,
            client_name: String::new(),
            pex: crate::peer::pex::PexPeerState::new(),
            mailbox,
            abort: Box::new(|| {}),
        },
    );
    book.by_torrent.entry(tid).or_default().push(id);
    Ok(ch)
}

fn make_entry(
    tid: TorrentId,
    f0: u64,
    f1: u64,
    dnd0: bool,
) -> Result<TorrentEntry, Box<dyn std::error::Error>> {
    let (ps, count) = (16_384u32, (f0 + f1) / 16_384);
    let file = |i, len| TorrentFile {
        path: format!("f{i}"),
        length: len,
        is_pad: false,
        ..Default::default()
    };
    let meta = TorrentMetainfo {
        info_hash: Some(InfoHash::from_bytes([1; 20])),
        name: "t".into(),
        piece_size: ps,
        piece_count: count as u32,
        pieces: vec![[1; 20]; count as usize],
        total_size: f0 + f1,
        files: vec![file(0, f0), file(1, f1)],
        ..TorrentMetainfo::default()
    };
    let mut entry = TorrentEntry::new(Torrent::from_metainfo(tid, meta)?, String::new(), None, 0);
    entry.resume.dnd = vec![dnd0, false];
    Ok(entry)
}

#[test]
fn dnd_endgame_cancels_and_empty_pex_diff_preserves_last_sent()
-> Result<(), Box<dyn std::error::Error>> {
    let (tid, opts) = (
        TorrentId(1),
        WireOptions {
            dht_enabled: false,
            pex_enabled: true,
        },
    );
    let (mut mgr, mut bw, mut pool) = (
        PeerManager::new(10, FamilyPolicy::V4Only),
        BandwidthTree::default(),
        BlockPool::new(),
    );
    let mut ctrl = PeerControl {
        manager: &mut mgr,
        bandwidth: &mut bw,
        pool: &mut pool,
    };
    assert!(!is_endgame(&make_entry(
        tid,
        600 * 16_384,
        2 * 16_384,
        false
    )?));
    let (mut book, mut entry) = (
        PeerBook::default(),
        make_entry(tid, 600 * 16_384, 2 * 16_384, true)?,
    );
    let (b, n) = (
        entry.torrent.blocks,
        entry.torrent.blocks.piece_count() as usize,
    );
    let (ch1, mut ch2) = (
        add_peer(&mut book, tid, 1, n, b)?,
        add_peer(&mut book, tid, 2, n, b)?,
    );
    let req = BlockRequest {
        piece: 600,
        offset: 0,
        length: 16_384,
    };
    for id in [PeerConnectionId(1), PeerConnectionId(2)] {
        if let Some(p) = book.peers.get_mut(&id) {
            assert!(p.pieces.track(&p.wire, req, 0)?);
        }
    }
    let (mut cache, bl, dir) = (
        BlockCache::new(1 << 20),
        Blocklist::new(false),
        ConfinedDir::open_root(std::env::temp_dir(), PrivacyProfile::UpstreamCompat)?,
    );
    let input = WireInput {
        entry: &mut entry,
        storage: Some(WireStorage { cache: &mut cache }),
        blocklist: &bl,
        torrent_dir: &dir,
        now_unix: 1,
    };
    let act = book.apply_wire(
        &mut ctrl,
        PeerConnectionId(1),
        WireEvent::Piece {
            piece: 600,
            offset: 0,
            bytes: Bytes::from(vec![0u8; 16_384]),
        },
        input,
        opts,
        100,
    )?;
    assert!(
        matches!(act, PeerAction::CheckPieces(_))
            && book
                .peers
                .get(&PeerConnectionId(2))
                .is_some_and(|p| p.pieces.pending() == 0)
            && ch2.commands.try_recv().is_ok()
    );

    let (mut pex_book, pex_entry) = (PeerBook::default(), make_entry(tid, 16_384, 16_384, false)?);
    let (pb, pn) = (
        pex_entry.torrent.blocks,
        pex_entry.torrent.blocks.piece_count() as usize,
    );
    let (mut c1, torrents) = (
        add_peer(&mut pex_book, tid, 1, pn, pb)?,
        BTreeMap::from([(tid, pex_entry)]),
    );
    pex_book.broadcast_pex(&mut ctrl, &torrents, opts, 0);
    assert!(
        c1.commands.try_recv().is_err()
            && pex_book
                .peers
                .get(&PeerConnectionId(1))
                .is_some_and(|p| p.pex.is_due(0))
    );
    let c2 = add_peer(&mut pex_book, tid, 2, pn, pb)?;
    pex_book.broadcast_pex(&mut ctrl, &torrents, opts, 1_000);
    assert!(c1.commands.try_recv().is_ok());
    pex_book.broadcast_pex(&mut ctrl, &torrents, opts, 91_000);
    assert!(
        c1.commands.try_recv().is_err()
            && pex_book
                .peers
                .get(&PeerConnectionId(1))
                .is_some_and(|p| p.pex.is_due(91_000))
    );
    let c3 = add_peer(&mut pex_book, tid, 3, pn, pb)?;
    pex_book.broadcast_pex(&mut ctrl, &torrents, opts, 92_000);
    assert!(c1.commands.try_recv().is_ok());
    drop((ch1, c2, c3));
    Ok(())
}

#[test]
fn request_downloads_keeps_tracking_when_mailbox_backpressures()
-> Result<(), Box<dyn std::error::Error>> {
    let tid = TorrentId(1);
    let entry = make_entry(tid, 32_768, 0, false)?;
    let (mut book, mut mgr, mut bw, mut pool) = (
        PeerBook::default(),
        PeerManager::new(10, FamilyPolicy::V4Only),
        BandwidthTree::default(),
        BlockPool::new(),
    );
    let mut ch = add_peer(&mut book, tid, 1, 2, entry.torrent.blocks)?;
    let pid = PeerConnectionId(1);
    let mailbox = book.mailbox(pid).ok_or("missing mailbox")?.clone();
    while mailbox
        .try_send(crate::peer::PeerIoCommand::ReadAllowance(1))
        .is_ok()
    {}
    let mut ctrl = PeerControl {
        manager: &mut mgr,
        bandwidth: &mut bw,
        pool: &mut pool,
    };
    let req = BlockRequest {
        piece: 0,
        offset: 0,
        length: 16_384,
    };
    assert!(book.request_downloads(&mut ctrl, pid, &[req], WireOptions::default(), 100)?);
    let peer = book
        .get(pid)
        .ok_or("peer dropped on transient backpressure")?;
    assert!(peer.pieces.is_pending(&req));
    assert!(!peer.outbound.is_empty());
    // Duplicate attempt while queued is ignored rather than re-sending over the wire.
    assert!(!book.request_downloads(&mut ctrl, pid, &[req], WireOptions::default(), 101)?);
    while ch.commands.try_recv().is_ok() {}
    Ok(())
}

#[test]
fn completed_block_piece_clears_pending_request() -> Result<(), Box<dyn std::error::Error>> {
    let (tid, pid) = (TorrentId(1), PeerConnectionId(1));
    let mut entry = make_entry(tid, 32_768, 0, false)?;
    let (mut book, mut mgr, mut bw, mut pool) = (
        PeerBook::default(),
        PeerManager::new(10, FamilyPolicy::V4Only),
        BandwidthTree::default(),
        BlockPool::new(),
    );
    let _ch = add_peer(&mut book, tid, 1, 2, entry.torrent.blocks)?;
    let mut ctrl = PeerControl {
        manager: &mut mgr,
        bandwidth: &mut bw,
        pool: &mut pool,
    };
    let req = BlockRequest {
        piece: 0,
        offset: 0,
        length: 16_384,
    };
    assert!(book.request_downloads(&mut ctrl, pid, &[req], WireOptions::default(), 10)?);
    entry.torrent.completed_blocks.set(0, true);
    let (mut cache, bl) = (BlockCache::default(), Blocklist::default());
    let dir = ConfinedDir::open_root(
        &std::env::temp_dir().canonicalize()?,
        crate::seams::PrivacyProfile::UpstreamCompat,
    )?;
    let input = WireInput {
        entry: &mut entry,
        storage: Some(WireStorage { cache: &mut cache }),
        blocklist: &bl,
        torrent_dir: &dir,
        now_unix: 10,
    };
    let ev = WireEvent::Piece {
        piece: 0,
        offset: 0,
        bytes: Bytes::from(vec![5; 16_384]),
    };
    let _ = book.apply_wire(&mut ctrl, pid, ev, input, WireOptions::default(), 20)?;
    assert_eq!(book.get(pid).map(|p| p.pieces.pending()), Some(0));
    Ok(())
}
