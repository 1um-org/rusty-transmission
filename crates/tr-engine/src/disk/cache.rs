//! Write-back block cache bounded by the single-owner `BlockPool` ceiling.

use std::collections::BTreeMap;

use bytes::Bytes;
use tr_codec::geometry::{BlockInfo, Span};

use super::pool::einval;
pub use super::pool::*;
use crate::error::EngineError;

#[path = "cache_stats.rs"]
mod cache_stats;
pub use cache_stats::BlockCacheDeltas;

type Key = (u64, u32);

/// Ordered `(TorrentId, block)` write-staging cache with longest-span eviction.
///
/// Unverified downloaded blocks live here until `take_torrent_blocks` (piece completion /
/// periodic flush) or `take_evictable` (cache pressure) hands them to `WireDiskJob`, which writes
/// them to disk and returns the reclaimed buffers to `BlockPool` without re-inserting. Because
/// upload requests are only served for `checked_pieces` (after `take_torrent_blocks` has drained
/// that torrent's staged blocks), `block_cache_hits == 0` under normal operation while
/// `block_cache_misses` records upload lookups on torrents that still have other unchecked
/// blocks staged in cache.
#[derive(Debug)]
pub struct BlockCache {
    max_blocks: usize,
    blocks: BTreeMap<Key, Bytes>,
    stats: BlockCacheDeltas,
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
            blocks: BTreeMap::new(),
            stats: BlockCacheDeltas::default(),
        }
    }
    pub const fn max_blocks(&self) -> usize {
        self.max_blocks
    }
    pub fn cached_blocks(&self) -> usize {
        self.blocks.len()
    }
    /// Estimated map-node overhead bytes (block payloads are already in `mem_block_pool_bytes`).
    pub fn overhead_bytes(&self) -> u64 {
        u64::try_from(
            self.blocks
                .len()
                .saturating_mul(std::mem::size_of::<(Key, Bytes)>()),
        )
        .unwrap_or(u64::MAX)
    }
    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }
    /// Changes the ceiling without flushing; the next trim pass evicts any excess.
    pub fn set_max_bytes(&mut self, max_bytes: usize) {
        self.max_blocks = max_bytes / BLOCK_SIZE;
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

    pub fn insert_block(
        &mut self,
        pool: &mut BlockPool,
        id: u64,
        blk: u32,
        data: Bytes,
    ) -> Result<(), EngineError> {
        if let Some(entry) = self.blocks.get_mut(&(id, blk)) {
            let (old_len, new_len) = (entry.len(), data.len());
            if new_len > old_len {
                pool.reserve_bytes(new_len - old_len)?;
            } else {
                pool.release_bytes(old_len - new_len);
            }
            pool.recycle_buffer(std::mem::replace(entry, data));
            self.stats.note_replace(old_len, new_len);
        } else {
            let len = data.len();
            pool.reserve_bytes(len)?;
            self.blocks.insert((id, blk), data);
            self.stats.note_add(len);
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
        &mut self,
        id: u64,
        blk: u32,
        off: u32,
        dst: &mut [u8],
        store: &mut dyn BlockStorage,
    ) -> Result<(), EngineError> {
        if let Some(data) = self.blocks.get(&(id, blk)) {
            let start = usize::try_from(off).map_err(|_| einval())?;
            let end = start.checked_add(dst.len()).ok_or_else(einval)?;
            dst.copy_from_slice(data.get(start..end).ok_or_else(einval)?);
            self.stats.note_hit();
            return Ok(());
        }
        self.stats.note_miss();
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
        if span.begin >= span.end {
            return Ok(());
        }
        let keys = self
            .blocks
            .range((id, span.begin)..(id, span.end))
            .map(|(key, _)| *key)
            .collect();
        self.flush_keys(pool, keys, store).map(|_| ())
    }
    pub fn torrent_block_indices(&self, id: u64) -> Vec<u32> {
        self.blocks
            .range((id, 0)..=(id, u32::MAX))
            .map(|(key, _)| key.1)
            .collect()
    }
    /// Transfers all cached blocks for one torrent without changing their pool charge.
    pub fn take_torrent_blocks(&mut self, torrent_id: u64) -> Vec<(u32, Bytes)> {
        let keys = self.torrent_keys(torrent_id);
        let mut out = Vec::with_capacity(keys.len());
        for key in keys {
            if let Some(data) = self.blocks.remove(&key) {
                self.stats.note_sub(data.len());
                out.push((key.1, data));
            }
        }
        out
    }
    /// Restores blocks whose pool charge was retained during a disk job.
    pub fn restore_torrent_blocks(
        &mut self,
        torrent_id: u64,
        blocks: Vec<(u32, Bytes)>,
        pool: &mut BlockPool,
    ) {
        for (block, data) in blocks {
            match self.blocks.entry((torrent_id, block)) {
                std::collections::btree_map::Entry::Occupied(_) => pool.reclaim(data),
                std::collections::btree_map::Entry::Vacant(slot) => {
                    self.stats.note_add(data.len());
                    slot.insert(data);
                }
            }
        }
    }

    pub fn needs_trim(&self, pool: &BlockPool) -> bool {
        self.blocks.len() > self.max_blocks || (pool.at_watermark() && !self.blocks.is_empty())
    }
    pub fn has_torrent_blocks(&self, id: u64) -> bool {
        self.blocks.range((id, 0)..=(id, u32::MAX)).next().is_some()
    }
    pub fn take_evictable(
        &mut self,
        busy: impl Fn(u64) -> bool,
    ) -> Option<(u64, Vec<(u32, Bytes)>)> {
        let mut counts: BTreeMap<u64, usize> = BTreeMap::new();
        for (tid, _) in self.blocks.keys() {
            *counts.entry(*tid).or_default() += 1;
        }
        let mut best = None::<(u64, usize)>;
        for (tid, count) in counts {
            if !busy(tid) && best.is_none_or(|(_, n)| count > n) {
                best = Some((tid, count));
            }
        }
        best.map(|(tid, _)| {
            let blocks = self.take_torrent_blocks(tid);
            self.stats.note_evictions(blocks.len());
            (tid, blocks)
        })
    }

    pub fn flush_torrent(
        &mut self,
        pool: &mut BlockPool,
        id: u64,
        store: &mut dyn BlockStorage,
    ) -> Result<(), EngineError> {
        let keys = self.torrent_keys(id);
        self.flush_keys(pool, keys, store).map(|_| ())
    }
    fn torrent_keys(&self, id: u64) -> Vec<Key> {
        self.blocks
            .range((id, 0)..=(id, u32::MAX))
            .map(|(key, _)| *key)
            .collect()
    }
    pub fn flush_all(
        &mut self,
        pool: &mut BlockPool,
        store: &mut dyn BlockStorage,
    ) -> Result<(), EngineError> {
        let keys = self.blocks.keys().copied().collect();
        self.flush_keys(pool, keys, store).map(|_| ())
    }
    pub fn cache_trim(
        &mut self,
        pool: &mut BlockPool,
        store: &mut dyn BlockStorage,
    ) -> Result<(), EngineError> {
        while self.needs_trim(pool) {
            let Some(keys) = self.biggest_span() else {
                break;
            };
            let evicted = self.flush_keys(pool, keys, store)?;
            self.stats.note_evictions(evicted);
        }
        Ok(())
    }
    fn flush_keys(
        &mut self,
        pool: &mut BlockPool,
        keys: Vec<Key>,
        store: &mut dyn BlockStorage,
    ) -> Result<usize, EngineError> {
        for key in &keys {
            let data = self.blocks.get(key).ok_or_else(einval)?;
            store.write_torrent_bytes(key.0, block_offset_bytes(key.1), data)?;
        }
        let mut removed = 0;
        for key in keys {
            if let Some(data) = self.blocks.remove(&key) {
                self.stats.note_sub(data.len());
                pool.reclaim(data);
                removed += 1;
            }
        }
        Ok(removed)
    }
}

fn block_offset_bytes(block: u32) -> u64 {
    u64::from(block).saturating_mul(u64::from(BlockInfo::BLOCK_SIZE))
}

#[test]
fn async_trim_respects_target_and_wire_ceiling() -> Result<(), EngineError> {
    let (mut pool, mut cache) = (BlockPool::new(), BlockCache::new(DEFAULT_CACHE_BYTES));
    let (wire_ceiling, tmpl) = (DEFAULT_CACHE_BYTES + 4 * 1024 * 1024, vec![1u8; BLOCK_SIZE]);
    for b in 0..192u32 {
        let buf = pool.copy_owned(&tmpl);
        cache.insert_block(&mut pool, 1, b, buf)?;
    }
    let in_flight = cache.take_torrent_blocks(1);
    for b in 0..318u32 {
        let buf = pool.copy_owned(&tmpl);
        cache.insert_block(&mut pool, 2, b, buf)?;
    }
    assert!(cache.needs_trim(&pool) && pool.used_bytes() <= wire_ceiling);
    let (id, evicted) = cache.take_evictable(|t| t == 1).ok_or_else(einval)?;
    assert_eq!((id, evicted.len(), cache.cached_blocks()), (2, 318, 0));
    assert_eq!(pool.used_bytes(), (192 + 318) * BLOCK_SIZE);
    in_flight
        .into_iter()
        .chain(evicted)
        .for_each(|(_, b)| pool.reclaim(b));
    assert_eq!((pool.used_bytes(), cache.stats().bytes_now), (0, 0));
    assert!(!cache.needs_trim(&pool));
    Ok(())
}
