#![forbid(unsafe_code)]

use std::io;

use bytes::Bytes;
use tr_codec::geometry::BlockInfo;
use tr_codec::wire::bt_msg::BtMsg;

use crate::EngineError;
use crate::disk::cache::{BlockCache, BlockPool, BlockStorage};
use crate::peer::wire::inbound::{Inbound, InboundFrame};
use crate::peer::wire::piece_io::{PieceIo, PieceStatus, PieceStorage, REQUEST_TIMEOUT};
use crate::peer::wire::{BlockRequest, WireEvent};
use crate::torrent::TorrentId;

use super::{OPTIONS, TestResult, frame, peer};

struct Memory {
    data: Vec<u8>,
    source: Option<usize>,
}

impl BlockStorage for Memory {
    fn read_torrent_bytes(&mut self, _: u64, off: u64, dst: &mut [u8]) -> Result<(), EngineError> {
        let off = off as usize;
        dst.copy_from_slice(self.data.get(off..off + dst.len()).ok_or_else(missing)?);
        Ok(())
    }

    fn write_torrent_bytes(&mut self, _: u64, off: u64, src: &[u8]) -> Result<(), EngineError> {
        let off = off as usize;
        self.data
            .get_mut(off..off + src.len())
            .ok_or_else(missing)?
            .copy_from_slice(src);
        self.source = Some(src.as_ptr() as usize);
        Ok(())
    }
}

fn missing() -> io::Error {
    io::Error::other("missing test block bytes")
}

#[test]
fn owns_the_frame_slice_through_pool_and_cache_roundtrip() -> TestResult {
    let size = BlockInfo::BLOCK_SIZE;
    let geometry = BlockInfo::new(u64::from(size), size)?;
    let mut wire = peer(false);
    let mut inbound = Inbound::new(Some(1));
    let mut cache = BlockCache::default();
    let mut pool = BlockPool::new();
    let mut files = Memory {
        data: vec![0; size as usize],
        source: None,
    };
    let mut io = PieceIo::new(geometry);
    let mut storage = PieceStorage {
        torrent: TorrentId(1),
        cache: &mut cache,
        pool: &mut pool,
        files: &mut files,
    };
    let request = io.requests_for_block(0).next().ok_or_else(missing)?;
    assert!(io.track(&wire, request, 10)?);
    let bytes = vec![0x31; size as usize];
    let mut frame = frame(BtMsg::Piece {
        index: 0,
        offset: 0,
        block: &bytes,
    })?;
    let address = frame.as_ptr().wrapping_add(13);
    let InboundFrame::Event(WireEvent::Piece {
        piece,
        offset,
        bytes: received,
    }) = inbound.receive(&mut wire, &mut frame, OPTIONS, 11)?
    else {
        return Err(missing().into());
    };
    assert_eq!(received.as_ptr(), address);
    assert_eq!(
        io.receive(&mut storage, piece, offset, received)?,
        PieceStatus::Written(0)
    );
    assert_eq!(storage.pool.used_bytes(), size as usize);
    let upload = storage.read_request(geometry, request)?;
    assert_eq!(storage.pool.used_bytes(), 2 * size as usize);
    assert_eq!(upload.as_ref(), bytes.as_slice());
    storage.pool.reclaim(upload);
    storage.cache.flush_all(storage.pool, storage.files)?;
    assert_eq!(storage.pool.used_bytes(), 0);
    assert_eq!(files.source, Some(address as usize));
    assert_eq!(files.data, bytes);
    Ok(())
}

#[test]
fn splits_requests_at_piece_boundaries_handles_cancel_and_assembles_out_of_order() -> TestResult {
    let size = BlockInfo::BLOCK_SIZE;
    let piece_size = size + 1;
    let geometry = BlockInfo::new(u64::from(piece_size) * 2, piece_size)?;
    let mut peer = peer(false);
    peer.remote_request_limit = 1;
    let mut engine = PieceIo::new(geometry);
    let requests: Vec<_> = engine.requests_for_block(1).collect();
    let [first, second] = requests.as_slice() else {
        return Err(missing().into());
    };
    assert_eq!(
        *first,
        BlockRequest {
            piece: 0,
            offset: size,
            length: 1
        }
    );
    assert_eq!(
        *second,
        BlockRequest {
            piece: 1,
            offset: 0,
            length: size - 1
        }
    );
    assert!(engine.track(&peer, *first, 10)?);
    assert!(!engine.track(&peer, *second, 10)?);
    assert!(
        engine
            .expire(9 + REQUEST_TIMEOUT.as_millis() as u64)
            .is_empty()
    );
    assert_eq!(
        engine.expire(10 + REQUEST_TIMEOUT.as_millis() as u64),
        [*first]
    );
    assert!(engine.track(&peer, *first, 30_000)?);
    assert!(engine.cancel(*first));
    assert!(!engine.cancel(*first));
    assert!(engine.track(&peer, *second, 30_000)?);
    let mut cache = BlockCache::default();
    let mut pool = BlockPool::new();
    let mut files = Memory {
        data: vec![0; 2 * piece_size as usize],
        source: None,
    };
    let mut storage = PieceStorage {
        torrent: TorrentId(1),
        cache: &mut cache,
        pool: &mut pool,
        files: &mut files,
    };
    assert_eq!(
        engine.receive(&mut storage, 0, 0, Bytes::from_static(b"unrequested"))?,
        PieceStatus::Unrequested
    );
    let tail = Bytes::from(vec![2; second.length as usize]);
    assert_eq!(
        engine.receive(&mut storage, second.piece, second.offset, tail)?,
        PieceStatus::Buffered
    );
    assert!(!engine.track(&peer, *second, 30_001)?);
    assert!(engine.track(&peer, *first, 30_001)?);
    assert_eq!(
        engine.receive(
            &mut storage,
            first.piece,
            first.offset,
            Bytes::from_static(&[1])
        )?,
        PieceStatus::Written(1)
    );
    assert_eq!(engine.pending(), 0);
    let cross_block = BlockRequest {
        length: size,
        ..*second
    };
    let upload = storage.read_request(geometry, cross_block)?;
    assert_eq!(upload.last(), Some(&0));
    assert_eq!(
        upload.as_ref().get(..second.length as usize),
        Some(vec![2; second.length as usize].as_slice())
    );
    storage.pool.reclaim(upload);
    storage.cache.flush_all(storage.pool, storage.files)?;
    assert_eq!(storage.pool.used_bytes(), 0);
    assert_eq!(files.data.get(size as usize), Some(&1));
    Ok(())
}

#[test]
fn receive_cached_backpressure_clears_pending_request() -> TestResult {
    let size = 16_384u32;
    let geometry = BlockInfo::new(u64::from(size) * 2, size)?;
    let peer = crate::peer::wire::PeerWire::new(false, Default::default(), 0);
    let mut engine = PieceIo::new(geometry);
    let req = BlockRequest {
        piece: 0,
        offset: 0,
        length: size,
    };
    assert!(engine.track(&peer, req, 10)?);
    let mut cache = BlockCache::default();
    let mut pool = BlockPool::with_limits(size as usize, size as usize);
    pool.reserve_bytes(size as usize)?;
    let Err(err) = engine.receive_cached(
        &mut cache,
        &mut pool,
        TorrentId(1),
        0,
        0,
        Bytes::from(vec![7; size as usize]),
    ) else {
        return Err("full pool must return backpressure".into());
    };
    assert!(crate::disk::cache::is_backpressure(&err));
    assert_eq!(
        engine.pending(),
        0,
        "dropped backpressure block must release its request slot immediately"
    );
    Ok(())
}

#[test]
fn receive_fragment_backpressure_clears_pending_request() -> TestResult {
    // 24 KiB pieces straddle 16 KiB storage blocks: block 1 is split into two 8 KiB wire fragments.
    let geometry = BlockInfo::new(48 * 1024, 24 * 1024)?;
    let peer = crate::peer::wire::PeerWire::new(false, Default::default(), 0);
    let mut engine = PieceIo::new(geometry);
    let reqs: Vec<_> = engine.requests_for_block(1).collect();
    let [r0, r1] = reqs.as_slice().try_into().map_err(|_| "two fragments")?;
    assert!(engine.track(&peer, r0, 10)? && engine.track(&peer, r1, 10)?);
    let mut cache = BlockCache::default();
    let mut pool = BlockPool::with_limits(16_384, 16_384);
    pool.reserve_bytes(16_384)?;
    let Err(err1) = engine.receive_cached(
        &mut cache,
        &mut pool,
        TorrentId(1),
        r0.piece,
        r0.offset,
        Bytes::from(vec![1; r0.length as usize]),
    ) else {
        return Err("full pool must return backpressure for first fragment".into());
    };
    assert!(crate::disk::cache::is_backpressure(&err1) && !engine.is_pending(&r0));
    pool.release_bytes(16_384);
    assert!(engine.track(&peer, r0, 11)?);
    assert_eq!(
        engine.receive_cached(
            &mut cache,
            &mut pool,
            TorrentId(1),
            r0.piece,
            r0.offset,
            Bytes::from(vec![1; r0.length as usize]),
        )?,
        PieceStatus::Buffered
    );
    let Err(err2) = engine.receive_cached(
        &mut cache,
        &mut pool,
        TorrentId(1),
        r1.piece,
        r1.offset,
        Bytes::from(vec![2; r1.length as usize]),
    ) else {
        return Err("full pool must return backpressure for second fragment combine".into());
    };
    assert!(crate::disk::cache::is_backpressure(&err2) && !engine.is_pending(&r1));
    Ok(())
}
