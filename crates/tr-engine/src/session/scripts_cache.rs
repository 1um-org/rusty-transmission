//! Bounded least-recently-used cache of partial piece hashes.

use std::collections::BTreeMap;

use tr_codec::crypto::Sha1Hasher;

const CAPACITY: usize = 512;

type Key = (u64, u32);
type Partial = (u64, Sha1Hasher);

/// Partial SHA-1 prefixes keyed by `(torrent, piece)`; evicts the oldest-used at capacity.
#[derive(Default)]
pub(crate) struct HashPrefixCache {
    map: BTreeMap<Key, (u64, Partial)>,
    tick: u64,
}

impl HashPrefixCache {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn remove(&mut self, key: &Key) -> Option<Partial> {
        self.map.remove(key).map(|(_, v)| v)
    }

    pub(crate) fn insert(&mut self, key: Key, value: Partial) {
        if !self.map.contains_key(&key) && self.map.len() >= CAPACITY {
            let oldest = self
                .map
                .iter()
                .min_by_key(|(_, (t, _))| *t)
                .map(|(k, _)| *k);
            if let Some(old) = oldest {
                self.map.remove(&old);
            }
        }
        self.tick = self.tick.wrapping_add(1);
        self.map.insert(key, (self.tick, value));
    }

    pub(crate) fn get_mut(&mut self, key: &Key) -> Option<&mut Partial> {
        self.tick = self.tick.wrapping_add(1);
        let tick = self.tick;
        self.map.get_mut(key).map(|(t, v)| {
            *t = tick;
            v
        })
    }

    pub(crate) fn drop_torrent(&mut self, id: u64) {
        self.map.retain(|&(tid, _), _| tid != id);
    }
}
