//! Resume snapshots that never claim blocks which may not be on disk yet.

use std::collections::BTreeSet;

use tr_codec::resume::ResumeData;

use crate::disk::cache::BlockCache;
use crate::torrent::TorrentId;
use crate::torrent::state::TorrentEntry;

/// Serialized-only view of the resume: cached blocks, and every unverified block of a torrent
/// with in-flight jobs, are unset. Live in-memory state is never touched.
pub(in crate::session) fn masked_resume(
    entry: &TorrentEntry,
    id: TorrentId,
    cache: &BlockCache,
    in_flight: &BTreeSet<TorrentId>,
) -> ResumeData {
    let mut resume = entry.snapshot_resume();
    let t = &entry.torrent;
    let (Some(blocks), mut pieces) = (resume.blocks.take(), resume.pieces.take()) else {
        resume.pieces = None;
        return resume;
    };
    let mut blocks = blocks;
    for block in cache.torrent_block_indices(id.0) {
        blocks.unset(block as usize);
        if let Some(pieces) = pieces.as_mut() {
            let first = t.blocks.block_loc(block).piece;
            let last = t.blocks.block_last_loc(block).piece;
            for piece in first..=last {
                pieces.unset(piece as usize);
            }
        }
    }
    if in_flight.contains(&id) {
        for piece in 0..t.blocks.piece_count() {
            if !t.checked_pieces.test(piece as usize) {
                let span = t.blocks.block_span_for_piece(piece);
                blocks.unset_span(span.begin as usize, span.end as usize);
            }
        }
    }
    resume.blocks = Some(blocks);
    resume.pieces = pieces;
    resume
}
