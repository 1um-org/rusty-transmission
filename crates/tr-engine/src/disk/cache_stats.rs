use super::{BlockCache, Key};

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
