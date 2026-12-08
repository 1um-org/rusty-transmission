use super::OpenFiles;

/// Plain cache counters drained into telemetry by the session actor.
#[derive(Debug, Clone, Copy, Default)]
pub struct OpenFilesStats {
    pub hits: u64,
    pub misses: u64,
    pub evict_idle: u64,
    pub evict_cap: u64,
    pub now: u64,
}

/// Per-instance counter deltas since the previous `take_deltas`.
pub type OpenFilesDeltas = OpenFilesStats;

impl OpenFilesStats {
    pub fn fold(&mut self, d: Self) {
        self.hits = self.hits.saturating_add(d.hits);
        self.misses = self.misses.saturating_add(d.misses);
        self.evict_idle = self.evict_idle.saturating_add(d.evict_idle);
        self.evict_cap = self.evict_cap.saturating_add(d.evict_cap);
    }
}

impl OpenFiles {
    /// Drains the counters accumulated since the last call; `now` is the live entry count.
    pub fn take_deltas(&mut self) -> OpenFilesDeltas {
        let now = self.open_count();
        OpenFilesStats {
            now,
            ..std::mem::take(&mut self.stats)
        }
    }

    /// Folds counter deltas taken elsewhere (e.g. by a one-shot job) into this cache's stats.
    pub fn fold_deltas(&mut self, d: OpenFilesDeltas) {
        self.stats.fold(d);
    }

    /// Number of files currently held open.
    pub fn open_count(&self) -> u64 {
        u64::try_from(self.entries.len()).unwrap_or(u64::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deltas_drain_and_saturate() {
        let mut f = OpenFiles::new();
        assert!(f.get_cached(1, 0, false).is_none());
        let d = f.take_deltas();
        assert_eq!((d.misses, d.hits, d.now), (1, 0, 0));
        assert_eq!(f.take_deltas().misses, 0);
        f.stats.misses = u64::MAX;
        f.get_cached(1, 0, false);
        assert_eq!(f.take_deltas().misses, u64::MAX);
    }
}
