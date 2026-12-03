//! Write-back block cache bounded by the single-owner `BlockPool` ceiling.

use std::ops::Range;

use bytes::Bytes;
use tr_codec::geometry::{BlockInfo, Span};

use super::pool::einval;
pub use super::pool::*;
use crate::error::EngineError;

#[derive(Debug, Clone)]
struct CacheEntry {
    torrent_id: u64,
    block: u32,
    data: Bytes,
}

/// Sorted `(TorrentId, block)` write-back cache with longest-span eviction.
#[derive(Debug)]
pub struct BlockCache {
    max_blocks: usize,
    blocks: Vec<CacheEntry>,
}

impl Default for BlockCache {
    fn default() -> Self {
        Self::new(DEFAULT_CACHE_BYTES)
    }
}

impl BlockCache {
    pub fn new(max_size_bytes: usize) -> Self {
        Self {
            max_blocks: max_size_bytes / BLOCK_SIZE,
            blocks: Vec::new(),
        }
    }

    pub const fn max_blocks(&self) -> usize {
        self.max_blocks
    }

    pub fn cached_blocks(&self) -> usize {
        self.blocks.len()
    }

    pub fn set_limit(
        &mut self,
        pool: &mut BlockPool,
        max_bytes: usize,
        store: &mut dyn BlockStorage,
    ) -> Result<(), EngineError> {
        self.max_blocks = max_bytes / BLOCK_SIZE;
        log::debug!(
            "Maximum cache size set to {max_bytes} ({} blocks)",
            self.max_blocks
        );
        self.cache_trim(pool, store)
    }

    pub(crate) fn insert_block(
        &mut self,
        pool: &mut BlockPool,
        id: u64,
        blk: u32,
        data: Bytes,
    ) -> Result<(), EngineError> {
        match self.blocks.binary_search_by_key(&(id, blk), entry_key) {
            Ok(idx) => {
                let entry = self.blocks.get_mut(idx).ok_or_else(einval)?;
                let (old_len, new_len) = (entry.data.len(), data.len());
                if new_len > old_len {
                    pool.reserve_bytes(new_len - old_len)?;
                } else {
                    pool.release_bytes(old_len - new_len);
                }
                pool.recycle_buffer(std::mem::replace(&mut entry.data, data));
            }
            Err(idx) => {
                pool.reserve_bytes(data.len())?;
                self.blocks.insert(
                    idx,
                    CacheEntry {
                        torrent_id: id,
                        block: blk,
                        data,
                    },
                );
            }
        }
        Ok(())
    }

    pub fn write_block(
        &mut self,
        pool: &mut BlockPool,
        id: u64,
        blk: u32,
        data: Bytes,
        store: &mut dyn BlockStorage,
    ) -> Result<(), EngineError> {
        if self.max_blocks == 0 {
            if !self.blocks.is_empty() {
                self.cache_trim(pool, store)?;
            }
            return store.write_torrent_bytes(id, block_offset_bytes(blk), &data);
        }
        self.insert_block(pool, id, blk, data)?;
        self.cache_trim(pool, store)
    }

    pub fn read_block(
        &self,
        id: u64,
        blk: u32,
        off: u32,
        dst: &mut [u8],
        store: &mut dyn BlockStorage,
    ) -> Result<(), EngineError> {
        if let Ok(idx) = self.blocks.binary_search_by_key(&(id, blk), entry_key) {
            let entry = self.blocks.get(idx).ok_or_else(einval)?;
            let start = usize::try_from(off).map_err(|_| einval())?;
            let end = start.checked_add(dst.len()).ok_or_else(einval)?;
            dst.copy_from_slice(entry.data.get(start..end).ok_or_else(einval)?);
            return Ok(());
        }
        store.read_torrent_bytes(
            id,
            block_offset_bytes(blk).saturating_add(u64::from(off)),
            dst,
        )
    }

    pub fn flush_file(
        &mut self,
        pool: &mut BlockPool,
        id: u64,
        span: Span<u32>,
        store: &mut dyn BlockStorage,
    ) -> Result<(), EngineError> {
        let lo = self
            .blocks
            .partition_point(|e| entry_key(e) < (id, span.begin));
        let hi = self
            .blocks
            .partition_point(|e| entry_key(e) < (id, span.end));
        self.flush_range(pool, lo..hi, store)
    }

    /// Transfers all cached blocks for one torrent without changing their pool charge.
    pub(crate) fn take_torrent_blocks(&mut self, torrent_id: u64) -> Vec<(u32, Bytes)> {
        self.blocks
            .drain(self.torrent_range(torrent_id))
            .map(|entry| (entry.block, entry.data))
            .collect()
    }

    /// Restores blocks whose pool charge was retained during a disk job.
    pub(crate) fn restore_torrent_blocks(
        &mut self,
        torrent_id: u64,
        blocks: Vec<(u32, Bytes)>,
        pool: &mut BlockPool,
    ) {
        for (block, data) in blocks {
            match self
                .blocks
                .binary_search_by_key(&(torrent_id, block), entry_key)
            {
                Ok(_) => pool.reclaim(data),
                Err(index) => self.blocks.insert(
                    index,
                    CacheEntry {
                        torrent_id,
                        block,
                        data,
                    },
                ),
            }
        }
    }

    pub(crate) fn needs_trim(&self, pool: &BlockPool) -> bool {
        self.blocks.len() > self.max_blocks || (pool.at_watermark() && !self.blocks.is_empty())
    }

    pub(crate) fn has_torrent_blocks(&self, id: u64) -> bool {
        !self.torrent_range(id).is_empty()
    }

    pub(crate) fn take_evictable(
        &mut self,
        busy: impl Fn(u64) -> bool,
    ) -> Option<(u64, Vec<(u32, Bytes)>)> {
        let (mut best, mut pos) = (None::<(u64, usize)>, 0);
        while let Some(first) = self.blocks.get(pos) {
            let tid = first.torrent_id;
            let count = self
                .blocks
                .get(pos..)?
                .partition_point(|e| e.torrent_id == tid);
            if !busy(tid) && best.is_none_or(|(_, n)| count > n) {
                best = Some((tid, count));
            }
            pos += count;
        }
        best.map(|(tid, _)| (tid, self.take_torrent_blocks(tid)))
    }

    pub fn flush_torrent(
        &mut self,
        pool: &mut BlockPool,
        id: u64,
        store: &mut dyn BlockStorage,
    ) -> Result<(), EngineError> {
        self.flush_range(pool, self.torrent_range(id), store)
    }

    fn torrent_range(&self, id: u64) -> Range<usize> {
        let start = self.blocks.partition_point(|entry| entry.torrent_id < id);
        let end = self.blocks.partition_point(|entry| entry.torrent_id <= id);
        start..end
    }

    pub fn flush_all(
        &mut self,
        pool: &mut BlockPool,
        store: &mut dyn BlockStorage,
    ) -> Result<(), EngineError> {
        self.flush_range(pool, 0..self.blocks.len(), store)
    }

    pub fn cache_trim(
        &mut self,
        pool: &mut BlockPool,
        store: &mut dyn BlockStorage,
    ) -> Result<(), EngineError> {
        while self.needs_trim(pool) {
            let Some(span) = find_biggest_span(&self.blocks) else {
                break;
            };
            self.flush_range(pool, span, store)?;
        }
        Ok(())
    }

    fn flush_range(
        &mut self,
        pool: &mut BlockPool,
        range: Range<usize>,
        store: &mut dyn BlockStorage,
    ) -> Result<(), EngineError> {
        if range.is_empty() {
            return Ok(());
        }
        for entry in self.blocks.get(range.clone()).ok_or_else(einval)? {
            store.write_torrent_bytes(
                entry.torrent_id,
                block_offset_bytes(entry.block),
                &entry.data,
            )?;
        }
        for entry in self.blocks.drain(range) {
            pool.reclaim(entry.data);
        }
        Ok(())
    }
}

fn find_biggest_span(blocks: &[CacheEntry]) -> Option<Range<usize>> {
    let (mut best, mut span_begin) = (0..0, 0);
    while let Some(first) = blocks.get(span_begin) {
        let (mut span_end, mut expected) = (span_begin + 1, first.block.checked_add(1));
        while let (Some(next), Some(exp)) = (blocks.get(span_end), expected) {
            if next.torrent_id != first.torrent_id || next.block != exp {
                break;
            }
            span_end += 1;
            expected = exp.checked_add(1);
        }
        if span_end - span_begin > best.len() {
            best = span_begin..span_end;
        }
        span_begin = span_end;
    }
    (!blocks.is_empty()).then_some(best)
}

fn entry_key(entry: &CacheEntry) -> (u64, u32) {
    (entry.torrent_id, entry.block)
}

fn block_offset_bytes(block: u32) -> u64 {
    u64::from(block).saturating_mul(u64::from(BlockInfo::BLOCK_SIZE))
}
