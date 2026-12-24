//! Resume snapshots that never claim blocks which may not be on disk yet.

use std::collections::BTreeSet;

use tr_codec::{bitfield::Bitfield, resume::ResumeData};

use crate::disk::cache::BlockCache;
use crate::torrent::state::TorrentEntry;
use crate::torrent::{Torrent, TorrentId};

impl Torrent {
    /// Unsets the blocks of every unverified piece, except those shared with a verified piece.
    pub(in crate::session) fn unset_unverified(&self, blocks: &mut Bitfield) {
        let (geometry, checked) = (&self.blocks, &self.checked_pieces);
        let shared = |block: u32| {
            let last = geometry.block_last_loc(block).piece as usize;
            checked.count_range(geometry.block_loc(block).piece as usize, last + 1) > 0
        };
        for piece in (0..geometry.piece_count()).filter(|&p| !checked.test(p as usize)) {
            let span = geometry.block_span_for_piece(piece);
            // Only the first and the last block can reach into another piece.
            let begin = span.begin + u32::from(shared(span.begin));
            let end = span.end - u32::from(span.end > begin && shared(span.end - 1));
            blocks.unset_span(begin as usize, end as usize);
        }
    }
}

/// Serialized-only view of the resume: cached blocks, and every unverified block of a torrent
/// with in-flight jobs (see `unset_unverified`), are unset. Live in-memory state is never touched.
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
        t.unset_unverified(&mut blocks);
    }
    resume.blocks = Some(blocks);
    resume.pieces = pieces;
    resume
}
