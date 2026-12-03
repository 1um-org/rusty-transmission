//! Worker-side cache of resolved layouts keyed by `(torrent id, layout generation)`.

use std::collections::BTreeMap;

/// Caches a resolved layout per torrent generation so workers skip re-resolving paths.
#[derive(Debug)]
pub struct LayoutCache<L> {
    entries: BTreeMap<(u64, u64), L>,
}

impl<L> Default for LayoutCache<L> {
    fn default() -> Self {
        Self {
            entries: BTreeMap::new(),
        }
    }
}

impl<L> LayoutCache<L> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn lookup(&self, torrent_id: u64, layout_gen: u64) -> Option<&L> {
        self.entries.get(&(torrent_id, layout_gen))
    }

    /// Stores a layout, dropping any older generation for the same torrent.
    pub fn insert(&mut self, torrent_id: u64, layout_gen: u64, layout: L) {
        self.entries
            .retain(|&(id, generation), _| id != torrent_id || generation > layout_gen);
        self.entries.insert((torrent_id, layout_gen), layout);
    }

    pub fn invalidate(&mut self, torrent_id: u64) {
        self.entries.retain(|&(id, _), _| id != torrent_id);
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
