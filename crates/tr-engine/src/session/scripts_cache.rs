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

    pub(crate) fn clear(&mut self) {
        self.map.clear();
    }
}

pub(crate) fn absorb_piece_hashes(
    hashes: &mut HashPrefixCache,
    id: u64,
    blocks: tr_codec::geometry::BlockInfo,
    writes: &[(u32, bytes::Bytes)],
    checked: &[u32],
) {
    for (blk, data) in writes {
        let loc = blocks.block_loc(*blk);
        let span = blocks.byte_span_for_piece(loc.piece);
        let end = loc.byte + data.len() as u64;
        let key = (id, loc.piece);
        if loc.byte < span.begin || end > span.end || checked.contains(&loc.piece) {
            hashes.remove(&key);
            continue;
        }
        if loc.byte == span.begin {
            let mut h = Sha1Hasher::new();
            h.update(data);
            hashes.insert(key, (end, h));
        } else if let Some((next, h)) = hashes.get_mut(&key) {
            if *next == loc.byte {
                h.update(data);
                *next = end;
            } else if loc.byte < *next {
                hashes.remove(&key);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io;

    use bytes::Bytes;
    use tr_codec::crypto::Sha1Hasher;
    use tr_codec::geometry::BlockInfo;

    use super::HashPrefixCache;
    use crate::disk::cache::BlockStorage;
    use crate::error::EngineError;
    use crate::session::init::init_torrents::hash_piece_counted;
    use crate::session::scripts::absorb_piece_hashes;

    struct MemStore(Vec<u8>);

    impl BlockStorage for MemStore {
        fn read_torrent_bytes(
            &mut self,
            _id: u64,
            offset: u64,
            dst: &mut [u8],
        ) -> Result<(), EngineError> {
            let start = usize::try_from(offset).map_err(|_| io::Error::other("offset"))?;
            let end = start + dst.len();
            let src = self
                .0
                .get(start..end)
                .ok_or_else(|| io::Error::other("oob"))?;
            dst.copy_from_slice(src);
            Ok(())
        }

        fn write_torrent_bytes(
            &mut self,
            _id: u64,
            offset: u64,
            src: &[u8],
        ) -> Result<(), EngineError> {
            let start = usize::try_from(offset).map_err(|_| io::Error::other("offset"))?;
            let end = start + src.len();
            let dst = self
                .0
                .get_mut(start..end)
                .ok_or_else(|| io::Error::other("oob"))?;
            dst.copy_from_slice(src);
            Ok(())
        }
    }

    fn sha1_of(data: &[u8]) -> [u8; 20] {
        let mut h = Sha1Hasher::new();
        h.update(data);
        h.finalize()
    }

    #[test]
    fn interior_overlapping_rewrite_invalidates_cached_prefix_and_recomputes_true_sha1()
    -> Result<(), Box<dyn std::error::Error>> {
        let blk = BlockInfo::BLOCK_SIZE as usize;
        let blocks = BlockInfo::new(64 * 1024, 64 * 1024)?;
        let (b0, b1_bad, b1_good, b2, b3) = (
            Bytes::from(vec![0x10; blk]),
            Bytes::from(vec![0xee; blk]),
            Bytes::from(vec![0x22; blk]),
            Bytes::from(vec![0x30; blk]),
            Bytes::from(vec![0x40; blk]),
        );
        let mut expected_buf = Vec::with_capacity(4 * blk);
        expected_buf.extend_from_slice(&b0);
        expected_buf.extend_from_slice(&b1_good);
        expected_buf.extend_from_slice(&b2);
        expected_buf.extend_from_slice(&b3);
        let expected_good = sha1_of(&expected_buf);

        let mut store = MemStore(vec![0u8; 4 * blk]);
        let mut hashes = HashPrefixCache::new();
        let tid = 7u64;

        // Batch 1: absorb blocks 0, 1 (corrupt), 2 -> cached prefix reaches 48 KiB.
        let batch1 = vec![(0, b0.clone()), (1, b1_bad), (2, b2.clone())];
        for (idx, data) in &batch1 {
            store.write_torrent_bytes(tid, blocks.block_loc(*idx).byte, data)?;
        }
        absorb_piece_hashes(&mut hashes, tid, blocks, &batch1, &[]);
        assert_eq!(hashes.get_mut(&(tid, 0)).map(|(n, _)| *n), Some(48 * 1024));

        // Batch 2: interior overlapping rewrite of block 1 with good bytes MUST invalidate prefix.
        let batch2 = vec![(1, b1_good.clone())];
        store.write_torrent_bytes(tid, blocks.block_loc(1).byte, &b1_good)?;
        absorb_piece_hashes(&mut hashes, tid, blocks, &batch2, &[]);
        assert!(hashes.remove(&(tid, 0)).is_none());

        // Batch 3: final block arrives; hashing recomputes true SHA-1 from updated bytes.
        let batch3 = vec![(3, b3.clone())];
        store.write_torrent_bytes(tid, blocks.block_loc(3).byte, &b3)?;
        let mut scratch = Vec::new();
        let item = (
            blocks.byte_span_for_piece(0),
            blocks.block_span_for_piece(0),
            &expected_good,
            hashes.remove(&(tid, 0)),
        );
        let mut read_bytes = 0u64;
        assert!(hash_piece_counted(
            blocks,
            item,
            tid,
            &batch3,
            &mut scratch,
            &mut store,
            &mut read_bytes,
        )?);
        assert_eq!(read_bytes, 3 * 16_384);
        let mut zero_reads = 0u64;
        let all = vec![(0, b0), (1, b1_good), (2, b2), (3, b3)];
        let full = (
            blocks.byte_span_for_piece(0),
            blocks.block_span_for_piece(0),
            &expected_good,
            None,
        );
        assert!(hash_piece_counted(
            blocks,
            full,
            tid,
            &all,
            &mut scratch,
            &mut store,
            &mut zero_reads,
        )?);
        assert_eq!(zero_reads, 0);
        Ok(())
    }
}
