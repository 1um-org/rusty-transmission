//! Who supplied each block of a piece, and who sent the bad bytes of a failed one.
//!
//! A piece with one supplier is blamed as soon as its hash fails. A mixed one keeps the supplier
//! and SHA-1 of every block until a good refetch shows which blocks differ.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::io;
use std::net::IpAddr;

use bytes::Bytes;
use tr_codec::crypto::sha1_digest;
use tr_codec::geometry::{BlockInfo, Span};

use crate::disk::cache::BlockStorage;
use crate::error::EngineError;
use crate::session::scripts::PieceCheck;
use crate::stats::telemetry::CorruptSource;
use crate::torrent::{Torrent, TorrentId};

/// Failed pieces awaiting a good refetch; the oldest goes first.
const MAX_FAILED: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::session) enum PieceSource {
    /// The address, so blame outlives the connection.
    Peer(IpAddr),
    Webseed {
        generation: u64,
        index: usize,
    },
}

type Key = (TorrentId, u32);
/// One entry per block of the piece; `None` is an unknown supplier.
type Sources = Vec<Option<PieceSource>>;

struct FailedPiece {
    key: Key,
    sources: Sources,
    hashes: Vec<[u8; 20]>,
}

#[derive(Default)]
pub(in crate::session) struct PieceBlame {
    /// Pieces not yet hash-checked.
    open: BTreeMap<Key, Sources>,
    failed: VecDeque<FailedPiece>,
}

impl PieceBlame {
    pub(in crate::session) fn take(&mut self, id: TorrentId, piece: u32) -> Sources {
        self.open.remove(&(id, piece)).unwrap_or_default()
    }

    /// Has the check hash the blocks of pieces that failed before.
    pub(in crate::session) fn compare(
        &self,
        id: TorrentId,
        check: Option<PieceCheck>,
    ) -> Option<PieceCheck> {
        let failed = |piece| self.failed.iter().any(|f| f.key == (id, piece));
        check.map(|c| c.compare_blocks(failed))
    }

    pub(in crate::session) fn keep_failed(
        &mut self,
        id: TorrentId,
        piece: u32,
        sources: Sources,
        hashes: Vec<[u8; 20]>,
    ) {
        if hashes.len() != sources.len() || sources.iter().all(Option::is_none) {
            return;
        }
        if self.failed.len() >= MAX_FAILED {
            self.failed.pop_front();
        }
        let key = (id, piece);
        self.failed.push_back(FailedPiece {
            key,
            sources,
            hashes,
        });
    }

    /// Forgets the piece's failed attempts and returns each supplier of a block that differs
    /// from the `good` bytes.
    pub(in crate::session) fn resolve(
        &mut self,
        id: TorrentId,
        piece: u32,
        good: &[[u8; 20]],
    ) -> BTreeSet<PieceSource> {
        let mut culprits = BTreeSet::<Option<PieceSource>>::new();
        self.failed.retain(|f| {
            let matches = f.key == (id, piece);
            if matches && f.hashes.len() == good.len() {
                let blocks = f.sources.iter().zip(f.hashes.iter().zip(good));
                culprits.extend(blocks.filter(|(_, (bad, good))| bad != good).map(|b| b.0));
            }
            !matches
        });
        culprits.into_iter().flatten().collect()
    }

    pub(in crate::session) fn forget_torrent(&mut self, id: TorrentId) {
        self.open.retain(|&(t, _), _| t != id);
        self.failed.retain(|f| f.key.0 != id);
    }

    #[cfg(test)]
    pub(in crate::session) fn get(&self, id: TorrentId, piece: u32) -> Option<&Sources> {
        self.open.get(&(id, piece))
    }

    #[cfg(test)]
    pub(in crate::session) fn is_empty(&self) -> bool {
        self.open.is_empty() && self.failed.is_empty()
    }
}

/// The one supplier of every block, if there is one.
pub(in crate::session) fn sole(sources: &[Option<PieceSource>]) -> Option<PieceSource> {
    let first = sources.first().copied().flatten();
    first.filter(|&f| sources.iter().all(|&s| s == Some(f)))
}

pub(in crate::session) fn corrupt_source(sole: Option<PieceSource>) -> CorruptSource {
    match sole {
        Some(PieceSource::Peer(_)) => CorruptSource::Peer,
        Some(PieceSource::Webseed { .. }) => CorruptSource::Webseed,
        None => CorruptSource::Mixed,
    }
}

/// Called after accepting a new block. Blocks never recorded have unknown suppliers.
pub(in crate::session) fn record_block(
    blame: &mut PieceBlame,
    torrent: &Torrent,
    block: u32,
    source: Option<PieceSource>,
) {
    let g = torrent.blocks;
    for piece in g.block_loc(block).piece..=g.block_last_loc(block).piece {
        let span = g.block_span_for_piece(piece);
        let slots = blame
            .open
            .entry((torrent.id, piece))
            .or_insert_with(|| vec![None; span.end.saturating_sub(span.begin) as usize]);
        if let Some(slot) = slots.get_mut(block.saturating_sub(span.begin) as usize) {
            *slot = source;
        }
    }
}

/// SHA-1 of each block's share of a piece, from the buffered writes or else from disk.
#[cfg(test)]
pub(in crate::session) fn block_hashes(
    blocks: BlockInfo,
    spans: (Span<u64>, Span<u32>),
    id: u64,
    writes: &[(u32, Bytes)],
    scratch: &mut Vec<u8>,
    store: &mut dyn BlockStorage,
) -> Result<Vec<[u8; 20]>, EngineError> {
    let mut read_bytes = 0u64;
    block_hashes_counted(blocks, spans, id, writes, scratch, store, &mut read_bytes)
}

/// Like [`block_hashes`], accumulating bytes read back from `store` into `read_bytes`.
pub(in crate::session) fn block_hashes_counted(
    blocks: BlockInfo,
    (bytes, span): (Span<u64>, Span<u32>),
    id: u64,
    writes: &[(u32, Bytes)],
    scratch: &mut Vec<u8>,
    store: &mut dyn BlockStorage,
    read_bytes: &mut u64,
) -> Result<Vec<[u8; 20]>, EngineError> {
    debug_assert!(
        writes
            .iter()
            .zip(writes.iter().skip(1))
            .all(|(a, b)| a.0 < b.0)
    );
    (span.begin..span.end)
        .map(|b| {
            let start = blocks.block_loc(b).byte;
            let lo = bytes.begin.max(start);
            let hi = bytes.end.min(start + u64::from(blocks.block_size_at(b)));
            let len = usize::try_from(hi.saturating_sub(lo))
                .map_err(|_| io::Error::other("block slice"))?;
            let off = (lo - start) as usize;
            let buffered = writes
                .binary_search_by_key(&b, |(blk, _)| *blk)
                .ok()
                .and_then(|i| writes.get(i)?.1.get(off..off + len));
            if let Some(data) = buffered {
                return Ok(sha1_digest(data));
            }
            scratch.resize(scratch.len().max(len), 0);
            let dst = scratch
                .get_mut(..len)
                .ok_or_else(|| io::Error::other("block slice"))?;
            store.read_torrent_bytes(id, lo, dst)?;
            *read_bytes = read_bytes.saturating_add(len as u64);
            Ok(sha1_digest(dst))
        })
        .collect()
}
