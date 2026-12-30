#![forbid(unsafe_code)]

//! Per-peer block request tracking, adaptive pipeline window, and fragment assembly.

use std::collections::BTreeMap;
use std::time::Duration;

use bytes::Bytes;
use tr_codec::{CodecError, bitfield::Bitfield, geometry::BlockInfo};

use crate::disk::cache::{BlockCache, BlockPool, BlockStorage};
use crate::error::EngineError;
use crate::torrent::TorrentId;

use super::ltep_state::CLIENT_REQUEST_LIMIT;
use super::piece_geom::{block_requests, copy_fragment, invalid, request_location};
use super::{BlockRequest, PeerWire};

#[path = "piece_counts.rs"]
mod piece_counts;
#[path = "piece_storage.rs"]
mod piece_storage;
use piece_counts::AdaptiveWindow;
pub use piece_counts::{INITIAL_REQUEST_WINDOW, MAX_REQUEST_WINDOW, PieceCounts};
pub use piece_storage::PieceStorage;

pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(25);
const MAX_PARTIAL_BLOCKS: usize = 64;
const REQUEST_TIMEOUT_MS: u64 = REQUEST_TIMEOUT.as_secs() * 1_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PieceStatus {
    Unrequested,
    Buffered,
    Written(u32),
}

#[derive(Debug)]
struct Fragment(u32, Bytes);

/// Tracks this peer's requests, adaptive request window, and boundary fragments.
#[derive(Debug)]
pub struct PieceIo {
    geometry: BlockInfo,
    requests: BTreeMap<BlockRequest, u64>,
    partial: BTreeMap<u32, Fragment>,
    window: AdaptiveWindow,
}

impl PieceIo {
    pub fn new(geometry: BlockInfo) -> Self {
        Self {
            geometry,
            requests: BTreeMap::new(),
            partial: BTreeMap::new(),
            window: AdaptiveWindow::new(),
        }
    }
    pub fn pending(&self) -> usize {
        self.requests.len()
    }
    pub fn is_pending(&self, request: &BlockRequest) -> bool {
        self.requests.contains_key(request)
    }
    pub const fn is_backed_off(&self, now_ms: u64) -> bool {
        self.window.is_backed_off(now_ms)
    }
    pub const fn probe_window(&self) -> usize {
        self.window.probe_window()
    }
    pub fn pending_age_ms(&self, request: &BlockRequest, now_ms: u64) -> Option<u64> {
        self.requests
            .get(request)
            .map(|&d| now_ms.saturating_sub(d.saturating_sub(REQUEST_TIMEOUT_MS)))
    }
    pub fn target_window(&self, down_rate_bps: u64, now_ms: u64, ceiling: usize) -> usize {
        self.window.target(down_rate_bps, now_ms, ceiling)
    }
    pub fn requests_for_block(&self, block: u32) -> impl Iterator<Item = BlockRequest> {
        block_requests(self.geometry, block).into_iter().flatten()
    }

    /// Reserve a request slot before enqueueing. Cancel it if enqueueing fails.
    pub fn track(
        &mut self,
        wire: &PeerWire,
        req: BlockRequest,
        now_ms: u64,
    ) -> Result<bool, CodecError> {
        let loc = request_location(self.geometry, req)?;
        if !self.requests_for_block(loc.block).any(|f| f == req) {
            return Err(invalid());
        }
        let lim = wire.remote_request_limit.min(CLIENT_REQUEST_LIMIT);
        if self.requests.len() >= lim
            || self.requests.contains_key(&req)
            || self
                .partial
                .get(&loc.block)
                .is_some_and(|p| p.0 == loc.block_offset)
        {
            return Ok(false);
        }
        self.window.on_track(now_ms);
        self.requests
            .insert(req, now_ms.saturating_add(REQUEST_TIMEOUT_MS));
        Ok(true)
    }

    /// A remote choke drops every outstanding request unless Fast Extension keeps them alive.
    pub fn on_remote_choke(&mut self, wire: &PeerWire) -> Vec<BlockRequest> {
        if wire.remote_flags.fext {
            return Vec::new();
        }
        std::mem::take(&mut self.requests).into_keys().collect()
    }
    pub fn cancel(&mut self, request: BlockRequest) -> bool {
        self.requests.remove(&request).is_some()
    }

    /// Drop only requests whose piece is no longer wanted; wanted requests keep their deadlines.
    pub fn cancel_unwanted(&mut self, wanted: &Bitfield) -> Vec<BlockRequest> {
        let mut dropped = Vec::new();
        self.requests.retain(|request, _| {
            let keep = wanted.test(request.piece as usize);
            if !keep {
                dropped.push(*request);
            }
            keep
        });
        dropped
    }

    /// Expires timed-out requests, shrinks the peer window, and arms bounded refill backoff.
    pub fn expire(&mut self, now_ms: u64) -> Vec<BlockRequest> {
        let mut expired = Vec::new();
        self.requests.retain(|request, deadline| {
            let timed_out = now_ms >= *deadline;
            if timed_out {
                expired.push(*request);
            }
            !timed_out
        });
        if !expired.is_empty() {
            self.window.on_timeout(now_ms, self.requests.is_empty());
        }
        expired
    }

    pub fn receive(
        &mut self,
        s: &mut PieceStorage<'_>,
        p: u32,
        off: u32,
        d: Bytes,
    ) -> Result<PieceStatus, EngineError> {
        self.receive_counted(s, p, off, d).0
    }
    pub fn receive_counted(
        &mut self,
        s: &mut PieceStorage<'_>,
        p: u32,
        off: u32,
        d: Bytes,
    ) -> (Result<PieceStatus, EngineError>, PieceCounts) {
        let (len, r) = (
            d.len(),
            self.receive_with(s.cache, s.pool, s.torrent, (p, off), d, Some(s.files)),
        );
        let counts = PieceCounts::of(len, &r);
        (r, counts)
    }
    #[cfg(test)]
    pub fn receive_cached(
        &mut self,
        c: &mut BlockCache,
        pool: &mut BlockPool,
        t: TorrentId,
        p: u32,
        off: u32,
        d: Bytes,
    ) -> Result<PieceStatus, EngineError> {
        self.receive_cached_counted(c, pool, t, p, off, d).0
    }
    pub fn receive_cached_counted(
        &mut self,
        c: &mut BlockCache,
        pool: &mut BlockPool,
        t: TorrentId,
        p: u32,
        off: u32,
        d: Bytes,
    ) -> (Result<PieceStatus, EngineError>, PieceCounts) {
        let (len, r) = (d.len(), self.receive_with(c, pool, t, (p, off), d, None));
        let counts = PieceCounts::of(len, &r);
        (r, counts)
    }

    fn receive_with(
        &mut self,
        cache: &mut BlockCache,
        pool: &mut BlockPool,
        torrent: TorrentId,
        (piece, offset): (u32, u32),
        data: Bytes,
        store: Option<&mut dyn BlockStorage>,
    ) -> Result<PieceStatus, EngineError> {
        let length = u32::try_from(data.len()).map_err(|_| invalid())?;
        let req = BlockRequest {
            piece,
            offset,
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
            let mut combined = pool.allocate(block_size as usize).inspect_err(|_| {
                let _ = self.requests.remove(&req);
            })?;
            copy_fragment(&mut combined, prior.0, &prior.1)
                .and_then(|()| copy_fragment(&mut combined, loc.block_offset, &data))
                .inspect_err(|_| pool.release_bytes(block_size as usize))?;
            pool.release_bytes(block_size as usize);
            combined.freeze()
        } else {
            if self.partial.len() >= MAX_PARTIAL_BLOCKS {
                return Err(invalid().into());
            }
            pool.reserve_bytes(data.len()).inspect_err(|_| {
                let _ = self.requests.remove(&req);
            })?;
            self.partial
                .insert(loc.block, Fragment(loc.block_offset, data));
            self.requests.remove(&req);
            self.window.on_delivery();
            return Ok(PieceStatus::Buffered);
        };
        let write = match store {
            Some(store) => cache.write_block(pool, torrent.0, loc.block, payload, store),
            None => cache.insert_block(pool, torrent.0, loc.block, payload),
        };
        if let Err(error) = write {
            if crate::disk::cache::is_backpressure(&error) {
                self.requests.remove(&req);
            }
            return Err(error);
        }
        if let Some(previous) = self.partial.remove(&loc.block) {
            pool.reclaim(previous.1);
        }
        self.requests.remove(&req);
        self.window.on_delivery();
        Ok(PieceStatus::Written(loc.block))
    }

    pub fn discard_block_into(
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

    pub fn clear(&mut self, pool: &mut BlockPool) {
        for partial in std::mem::take(&mut self.partial).into_values() {
            pool.reclaim(partial.1);
        }
        self.requests.clear();
        self.window = AdaptiveWindow::new();
    }

    pub fn memory_bytes(&self) -> usize {
        let partial: usize = self.partial.values().map(|f| f.1.len()).sum();
        self.requests
            .len()
            .saturating_mul(std::mem::size_of::<(BlockRequest, u64)>())
            .saturating_add(partial)
    }
}
