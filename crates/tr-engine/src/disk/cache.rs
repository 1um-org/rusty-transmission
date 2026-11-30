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

    pub fn flush_torrent(
        &mut self,
        pool: &mut BlockPool,
        id: u64,
        store: &mut dyn BlockStorage,
    ) -> Result<(), EngineError> {
        let lo = self.blocks.partition_point(|e| e.torrent_id < id);
        let hi = self.blocks.partition_point(|e| e.torrent_id <= id);
        self.flush_range(pool, lo..hi, store)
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
        while self.blocks.len() > self.max_blocks
            || (pool.at_watermark() && !self.blocks.is_empty())
        {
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
