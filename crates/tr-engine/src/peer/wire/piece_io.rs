#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::time::Duration;

use bytes::Bytes;
use tr_codec::CodecError;
use tr_codec::geometry::{BlockInfo, Location};

use crate::disk::cache::{BlockCache, BlockPool, BlockStorage};
use crate::error::EngineError;
use crate::torrent::TorrentId;

use super::ltep_state::CLIENT_REQUEST_LIMIT;
use super::{BlockRequest, PeerWire};

pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(25);
const REQUEST_TIMEOUT_MS: u64 = REQUEST_TIMEOUT.as_secs() * 1_000;

/// One reactor's shared block budget, cache and access to the torrent's files.
pub struct PieceStorage<'a> {
    pub torrent: TorrentId,
    pub cache: &'a mut BlockCache,
    pub pool: &'a mut BlockPool,
    pub files: &'a mut dyn BlockStorage,
}

impl PieceStorage<'_> {
    /// Preserve the pool allocation until the caller reclaims it or transfers it to upload credit.
    pub fn read_request(
        &mut self,
        geometry: BlockInfo,
        request: BlockRequest,
    ) -> Result<Bytes, EngineError> {
        let location = request_location(geometry, request)?;
        let mut output = self.pool.allocate(request.length as usize)?;
        let read = |files: &mut dyn BlockStorage, output: &mut [u8]| {
            let mut absolute = location.byte;
            let mut remaining = output;
            while !remaining.is_empty() {
                let loc = geometry.byte_loc(absolute);
                let count = remaining
                    .len()
                    .min((geometry.block_size_at(loc.block) - loc.block_offset) as usize);
                let (chunk, rest) = remaining.split_at_mut_checked(count).ok_or_else(invalid)?;
                if chunk.is_empty() {
                    return Err(invalid().into());
                }
                self.cache
                    .read_block(self.torrent.0, loc.block, loc.block_offset, chunk, files)?;
                absolute += count as u64;
                remaining = rest;
            }
            Ok(())
        };
        if let Err(error) = read(self.files, &mut output) {
            self.pool.reclaim(output.freeze());
            return Err(error);
        }
        Ok(output.freeze())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PieceStatus {
    Unrequested,
    Buffered,
    Written(u32),
}

struct Fragment(u32, Bytes);

/// Tracks this peer's requests and assembles the two wire fragments of a boundary block.
pub struct PieceIo {
    geometry: BlockInfo,
    requests: BTreeMap<BlockRequest, u64>,
    partial: BTreeMap<u32, Fragment>,
}

impl PieceIo {
    pub fn new(geometry: BlockInfo) -> Self {
        Self {
            geometry,
            requests: BTreeMap::new(),
            partial: BTreeMap::new(),
        }
    }

    pub fn pending(&self) -> usize {
        self.requests.len()
    }

    pub fn is_pending(&self, request: &BlockRequest) -> bool {
        self.requests.contains_key(request)
    }

    /// A storage block can straddle two pieces. Each wire request stays within one piece.
    pub fn requests_for_block(&self, block: u32) -> impl Iterator<Item = BlockRequest> {
        block_requests(self.geometry, block).into_iter().flatten()
    }

    /// Reserve a request slot before enqueueing. Cancel it if enqueueing fails.
    pub fn track(
        &mut self,
        wire: &PeerWire,
        request: BlockRequest,
        now_ms: u64,
    ) -> Result<bool, CodecError> {
        let loc = request_location(self.geometry, request)?;
        if !self
            .requests_for_block(loc.block)
            .any(|fragment| fragment == request)
        {
            return Err(invalid());
        }
        if self.requests.len() >= wire.remote_request_limit.min(CLIENT_REQUEST_LIMIT)
            || self.requests.contains_key(&request)
            || self
                .partial
                .get(&loc.block)
                .is_some_and(|part| part.0 == loc.block_offset)
        {
            return Ok(false);
        }
        self.requests
            .insert(request, now_ms.saturating_add(REQUEST_TIMEOUT_MS));
        Ok(true)
    }

    pub fn cancel(&mut self, request: BlockRequest) -> bool {
        self.requests.remove(&request).is_some()
    }

    /// The caller emits a Cancel for each expired request.
    pub fn expire(&mut self, now_ms: u64) -> Vec<BlockRequest> {
        let mut expired = Vec::new();
        self.requests.retain(|request, deadline| {
            let timed_out = now_ms >= *deadline;
            if timed_out {
                expired.push(*request);
            }
            !timed_out
        });
        expired
    }

    pub fn receive(
        &mut self,
        s: &mut PieceStorage<'_>,
        piece: u32,
        offset: u32,
        data: Bytes,
    ) -> Result<PieceStatus, EngineError> {
        self.receive_with(
            s.cache,
            s.pool,
            s.torrent,
            (piece, offset),
            data,
            Some(s.files),
        )
    }

    pub(crate) fn receive_cached(
        &mut self,
        cache: &mut BlockCache,
        pool: &mut BlockPool,
        torrent: TorrentId,
        piece: u32,
        offset: u32,
        data: Bytes,
    ) -> Result<PieceStatus, EngineError> {
        self.receive_with(cache, pool, torrent, (piece, offset), data, None)
    }

    fn receive_with(
        &mut self,
        cache: &mut BlockCache,
        pool: &mut BlockPool,
        torrent: TorrentId,
        pos: (u32, u32),
        data: Bytes,
        store: Option<&mut dyn BlockStorage>,
    ) -> Result<PieceStatus, EngineError> {
        let length = u32::try_from(data.len()).map_err(|_| invalid())?;
        let req = BlockRequest {
            piece: pos.0,
            offset: pos.1,
            length,
        };
        if !self.requests.contains_key(&req) {
            return Ok(PieceStatus::Unrequested);
        }
        let loc = request_location(self.geometry, req)?;
        let block_size = self.geometry.block_size_at(loc.block);
        let payload = if loc.block_offset == 0 && length == block_size {
            if store.is_some() || cache.max_blocks() == 0 {
                data
            } else {
                match data.try_into_mut() {
                    Ok(b) if b.capacity() <= block_size as usize + 512 => b.freeze(),
                    Ok(b) => pool.copy_owned(&b),
                    Err(s) => pool.copy_owned(&s),
                }
            }
        } else if let Some(prior) = self.partial.get(&loc.block) {
            let mut combined = pool.allocate(block_size as usize)?;
            copy_fragment(&mut combined, prior.0, &prior.1)
                .and_then(|()| copy_fragment(&mut combined, loc.block_offset, &data))
                .inspect_err(|_| pool.release_bytes(block_size as usize))?;
            pool.release_bytes(block_size as usize);
            combined.freeze()
        } else {
            pool.reserve_bytes(data.len())?;
            self.partial
                .insert(loc.block, Fragment(loc.block_offset, data));
            self.requests.remove(&req);
            return Ok(PieceStatus::Buffered);
        };
        match store {
            Some(store) => cache.write_block(pool, torrent.0, loc.block, payload, store)?,
            None => cache.insert_block(pool, torrent.0, loc.block, payload)?,
        }
        if let Some(previous) = self.partial.remove(&loc.block) {
            pool.reclaim(previous.1);
        }
        self.requests.remove(&req);
        Ok(PieceStatus::Written(loc.block))
    }

    pub(crate) fn discard_block_into(
        &mut self,
        block: u32,
        pool: &mut BlockPool,
        mut on_cancel: impl FnMut(BlockRequest),
    ) {
        if let Some(partial) = self.partial.remove(&block) {
            pool.reclaim(partial.1);
        }
        if !self.requests.is_empty() {
            for req in block_requests(self.geometry, block).into_iter().flatten() {
                if self.requests.remove(&req).is_some() {
                    on_cancel(req);
                }
            }
        }
    }

    /// Releases reservations for incomplete blocks when the connection closes.
    pub fn clear(&mut self, pool: &mut BlockPool) {
        for partial in std::mem::take(&mut self.partial).into_values() {
            pool.reclaim(partial.1);
        }
        self.requests.clear();
    }
}

fn request_location(geometry: BlockInfo, r: BlockRequest) -> Result<Location, CodecError> {
    let end = r.offset.checked_add(r.length).ok_or_else(invalid)?;
    if r.length == 0 || r.length > BlockInfo::BLOCK_SIZE || end > geometry.piece_size_at(r.piece) {
        return Err(invalid());
    }
    Ok(geometry.piece_loc(r.piece, r.offset, 0))
}

fn copy_fragment(dst: &mut [u8], offset: u32, data: &[u8]) -> Result<(), CodecError> {
    let start = offset as usize;
    let range = start..start.saturating_add(data.len());
    dst.get_mut(range)
        .ok_or_else(invalid)?
        .copy_from_slice(data);
    Ok(())
}

fn block_requests(geometry: BlockInfo, block: u32) -> [Option<BlockRequest>; 2] {
    let (start, total) = (geometry.block_loc(block), geometry.block_size_at(block));
    let cap = geometry
        .piece_size_at(start.piece)
        .saturating_sub(start.piece_offset);
    let (first, rest) = (total.min(cap), total - total.min(cap));
    let req = |p, o, l| BlockRequest {
        piece: p,
        offset: o,
        length: l,
    };
    [
        (first != 0).then_some(req(start.piece, start.piece_offset, first)),
        (rest != 0).then_some(req(start.piece.saturating_add(1), 0, rest)),
    ]
}

fn invalid() -> CodecError {
    CodecError::Invalid("invalid piece block range".into())
}
