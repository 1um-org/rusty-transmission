//! Incremental `req2_hash -> InfoHash` index so MSE responder lookups are O(log n), not a SHA-1 scan.

use std::collections::BTreeMap;

use tr_codec::InfoHash;
use tr_codec::wire::handshake_frame::req2_hash;

#[derive(Debug, Default, Clone)]
pub struct Req2Index {
    map: BTreeMap<[u8; 20], InfoHash>,
    by_id: BTreeMap<u64, [u8; 20]>,
}

impl Req2Index {
    pub fn insert(&mut self, info_hash: InfoHash) {
        self.map.insert(req2_hash(&info_hash), info_hash);
    }

    pub fn remove(&mut self, info_hash: &InfoHash) {
        self.map.remove(&req2_hash(info_hash));
    }

    /// Indexes `info_hash` under torrent `id`, replacing any hash previously recorded for `id`.
    pub fn insert_for(&mut self, id: u64, info_hash: InfoHash) {
        let key = req2_hash(&info_hash);
        if let Some(old) = self.by_id.insert(id, key)
            && old != key
        {
            self.map.remove(&old);
        }
        self.map.insert(key, info_hash);
    }

    /// Drops the hash recorded for torrent `id`, if any.
    pub fn remove_for(&mut self, id: u64) {
        if let Some(key) = self.by_id.remove(&id) {
            self.map.remove(&key);
        }
    }

    pub fn lookup(&self, obfuscated: &[u8; 20]) -> Option<InfoHash> {
        self.map.get(obfuscated).copied()
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_hits_without_scanning() {
        let mut index = Req2Index::default();
        for n in 0..5_000u32 {
            let mut bytes = [0u8; 20];
            bytes[..4].copy_from_slice(&n.to_be_bytes());
            index.insert(InfoHash::from_bytes(bytes));
        }
        let target = InfoHash::from_bytes([9; 20]);
        index.insert(target);
        assert_eq!(index.lookup(&req2_hash(&target)), Some(target));
        index.remove(&target);
        assert_eq!(index.lookup(&req2_hash(&target)), None);
        assert_eq!(index.len(), 5_000);
    }

    #[test]
    fn insert_for_replaces_and_remove_for_clears_by_id() {
        let mut index = Req2Index::default();
        let first = InfoHash::from_bytes([1; 20]);
        let second = InfoHash::from_bytes([2; 20]);

        index.insert_for(7, first);
        assert_eq!(index.lookup(&req2_hash(&first)), Some(first));

        // Re-registering id 7 with a new hash drops the stale entry.
        index.insert_for(7, second);
        assert_eq!(index.lookup(&req2_hash(&first)), None);
        assert_eq!(index.lookup(&req2_hash(&second)), Some(second));
        assert_eq!(index.len(), 1);

        // Re-registering with the same hash is a no-op on the map.
        index.insert_for(7, second);
        assert_eq!(index.len(), 1);

        index.remove_for(7);
        assert_eq!(index.lookup(&req2_hash(&second)), None);
        assert!(index.is_empty());

        // Removing an unknown id is harmless.
        index.remove_for(7);
        assert!(index.is_empty());
    }
}
