//! Worker-side cache of resolved layouts keyed by `(torrent id, layout generation)`.

use std::collections::BTreeMap;

/// Maximum cached torrent layouts held per worker to bound RSS.
pub const MAX_LAYOUT_CACHE: usize = 256;
/// Smaller worker cache cap when multiple blocking workers hold layout clones.
pub const WORKER_LAYOUT_CACHE: usize = 32;

/// Caches a resolved layout per torrent generation so workers skip re-resolving paths.
#[derive(Debug)]
pub struct LayoutCache<L> {
    entries: BTreeMap<(u64, u64), L>,
    max_entries: usize,
}

impl<L> Default for LayoutCache<L> {
    fn default() -> Self {
        Self {
            entries: BTreeMap::new(),
            max_entries: MAX_LAYOUT_CACHE,
        }
    }
}

impl<L> LayoutCache<L> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_capacity(max_entries: usize) -> Self {
        Self {
            entries: BTreeMap::new(),
            max_entries: max_entries.max(1),
        }
    }

    pub fn lookup(&self, torrent_id: u64, layout_gen: u64) -> Option<&L> {
        self.entries.get(&(torrent_id, layout_gen))
    }

    pub fn take(&mut self, torrent_id: u64, layout_gen: u64) -> Option<L> {
        self.entries.remove(&(torrent_id, layout_gen))
    }

    /// Stores a layout, dropping any older generation for the same torrent and capping total size.
    pub fn insert(&mut self, torrent_id: u64, layout_gen: u64, layout: L) {
        self.entries
            .retain(|&(id, generation), _| id != torrent_id || generation > layout_gen);
        if !self.entries.contains_key(&(torrent_id, layout_gen)) {
            while self.entries.len() >= self.max_entries {
                let Some(oldest) = self
                    .entries
                    .keys()
                    .min_by_key(|&&(id, generation)| (generation, id))
                    .copied()
                else {
                    break;
                };
                self.entries.remove(&oldest);
            }
        }
        self.entries.insert((torrent_id, layout_gen), layout);
    }

    pub fn invalidate(&mut self, torrent_id: u64) {
        self.entries.retain(|&(id, _), _| id != torrent_id);
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_cache_caps_entries_at_max() {
        let mut cache = LayoutCache::new();
        for i in 1..=(MAX_LAYOUT_CACHE as u64 + 32) {
            cache.insert(i, i, i);
            assert!(cache.len() <= MAX_LAYOUT_CACHE);
        }
        assert_eq!(cache.len(), MAX_LAYOUT_CACHE);
        assert!(cache.lookup(1, 1).is_none());
        assert!(cache.lookup(32, 32).is_none());
        assert_eq!(cache.lookup(33, 33), Some(&33));
        cache.clear();
        assert!(cache.is_empty());
    }

    #[test]
    fn worker_layout_cache_bounds_entries_at_worker_cap() {
        let mut cache = LayoutCache::with_capacity(WORKER_LAYOUT_CACHE);
        for i in 1..=(WORKER_LAYOUT_CACHE as u64 + 32) {
            cache.insert(i, i, i);
            assert!(cache.len() <= WORKER_LAYOUT_CACHE);
        }
        assert_eq!(cache.len(), WORKER_LAYOUT_CACHE);
        assert!(cache.lookup(32, 32).is_none());
        assert_eq!(cache.lookup(33, 33), Some(&33));
    }
}
