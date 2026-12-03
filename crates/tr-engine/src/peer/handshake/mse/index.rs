//! Incremental `req2_hash -> InfoHash` index so MSE responder lookups are O(log n), not a SHA-1 scan.

use std::collections::BTreeMap;

use tr_codec::InfoHash;
use tr_codec::wire::handshake_frame::req2_hash;

#[derive(Debug, Default, Clone)]
pub struct Req2Index {
    map: BTreeMap<[u8; 20], InfoHash>,
}

impl Req2Index {
    pub fn insert(&mut self, info_hash: InfoHash) {
        self.map.insert(req2_hash(&info_hash), info_hash);
    }

    pub fn remove(&mut self, info_hash: &InfoHash) {
        self.map.remove(&req2_hash(info_hash));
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
}
