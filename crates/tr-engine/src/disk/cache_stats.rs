use bytes::{Bytes, BytesMut};

use super::{BLOCK_SIZE, BlockCache, Key};

/// Plain single-owner counters and gauges for `BlockCache` telemetry (zero atomics).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BlockCacheDeltas {
    pub hits: u64,
    pub misses: u64,
    pub evictions: u64,
    pub bytes_now: u64,
    pub bytes_peak: u64,
}

impl BlockCacheDeltas {
    pub(super) fn note_add(&mut self, len: usize) {
        self.bytes_now = self.bytes_now.saturating_add(len as u64);
        self.bytes_peak = self.bytes_peak.max(self.bytes_now);
    }

    pub(super) fn note_sub(&mut self, len: usize) {
        self.bytes_now = self.bytes_now.saturating_sub(len as u64);
    }

    pub(super) fn note_replace(&mut self, old_len: usize, new_len: usize) {
        self.bytes_now = self
            .bytes_now
            .saturating_sub(old_len as u64)
            .saturating_add(new_len as u64);
        self.bytes_peak = self.bytes_peak.max(self.bytes_now);
    }

    pub(super) fn note_hit(&mut self) {
        self.hits = self.hits.saturating_add(1);
    }

    pub(super) fn note_miss(&mut self) {
        self.misses = self.misses.saturating_add(1);
    }

    pub(super) fn note_evictions(&mut self, count: usize) {
        self.evictions = self.evictions.saturating_add(count as u64);
    }
}

impl BlockCache {
    /// Returns live byte gauges and undrained hit/miss/eviction deltas.
    pub const fn stats(&self) -> BlockCacheDeltas {
        self.stats
    }

    /// Drains hit/miss/eviction deltas since the previous call while keeping live/peak bytes.
    pub fn take_telemetry_deltas(&mut self) -> BlockCacheDeltas {
        let out = self.stats;
        self.stats.hits = 0;
        self.stats.misses = 0;
        self.stats.evictions = 0;
        out
    }

    /// Copies nothing for a range inside one block and joins ranges that cross blocks.
    /// `None` unless every byte is cached. Counts nothing: see `note_upload_lookup`.
    pub fn get_slice(&self, id: u64, offset: u64, len: usize) -> Option<Bytes> {
        let mut block = u32::try_from(offset / BLOCK_SIZE as u64).ok()?;
        let start = usize::try_from(offset % BLOCK_SIZE as u64).ok()?;
        let part = |block: u32, start: usize, want: usize| {
            let data = self.blocks.get(&(id, block))?;
            let end = start.checked_add(want)?.min(BLOCK_SIZE);
            (end <= data.len()).then(|| data.slice(start..end))
        };
        let first = part(block, start, len)?;
        if first.len() == len {
            return Some(first);
        }
        let mut out = BytesMut::with_capacity(len);
        out.extend_from_slice(&first);
        while out.len() < len {
            block = block.checked_add(1)?;
            out.extend_from_slice(&part(block, 0, len - out.len())?);
        }
        Some(out.freeze())
    }

    /// Records the final outcome of one upload request's cache lookup.
    pub fn note_upload_lookup(&mut self, hit: bool) {
        if hit {
            self.stats.note_hit();
        } else {
            self.stats.note_miss();
        }
    }

    /// Keys of the longest run of consecutive blocks within one torrent.
    pub(super) fn biggest_span(&self) -> Option<Vec<Key>> {
        let mut best = (None::<Key>, 0usize);
        let mut run = (None::<Key>, 0usize, None::<Key>);
        for &key in self.blocks.keys() {
            let continues = run
                .2
                .is_some_and(|(t, b)| t == key.0 && b.checked_add(1) == Some(key.1));
            run = if continues {
                (run.0, run.1 + 1, Some(key))
            } else {
                (Some(key), 1, Some(key))
            };
            if run.1 > best.1 {
                best = (run.0, run.1);
            }
        }
        let first = best.0?;
        Some(
            self.blocks
                .range(first..)
                .take(best.1)
                .map(|(key, _)| *key)
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::disk::cache::BlockPool;

    #[test]
    fn get_slice_needs_every_byte_and_joins_blocks() -> Result<(), Box<dyn std::error::Error>> {
        let (mut pool, mut cache) = (BlockPool::new(), BlockCache::new(8 * BLOCK_SIZE));
        cache.insert_block(&mut pool, 1, 0, Bytes::from(vec![1; BLOCK_SIZE]))?;
        cache.insert_block(&mut pool, 1, 1, Bytes::from(vec![2; 100]))?;
        let edge = BLOCK_SIZE as u64 - 3;
        let inside = cache.get_slice(1, 10, 20).ok_or("inside")?;
        let stored = cache.blocks.get(&(1, 0)).ok_or("stored")?;
        assert_eq!(inside.as_ptr(), stored.as_ptr().wrapping_add(10));
        assert_eq!(cache.get_slice(1, edge, 3).as_deref(), Some(&[1, 1, 1][..]));
        let joined = cache.get_slice(1, edge, 5);
        assert_eq!(joined.as_deref(), Some(&[1, 1, 1, 2, 2][..]));
        // Past the end of the short last block, an absent block, another torrent, overflow.
        assert_eq!(cache.get_slice(1, edge, 104), None);
        assert_eq!(cache.get_slice(1, 2 * BLOCK_SIZE as u64, 1), None);
        assert_eq!(cache.get_slice(2, 0, 1), None);
        assert_eq!(cache.get_slice(1, u64::MAX, 1), None);
        assert_eq!((cache.stats().hits, cache.stats().misses), (0, 0));
        Ok(())
    }
}
