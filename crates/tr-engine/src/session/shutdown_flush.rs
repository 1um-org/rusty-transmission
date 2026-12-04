//! Makes the resume snapshot truthful about blocks that never reached disk.

use std::collections::BTreeSet;

use crate::session::init::StartupState;
use crate::torrent::TorrentId;

/// Unsets completion bits for blocks still held in the cache after the final flush,
/// and for every unverified block of a torrent whose move was unsettled at the deadline.
pub(super) fn clear_unflushed(state: &mut StartupState, unsettled: &BTreeSet<TorrentId>) {
    let ids: Vec<TorrentId> = state.torrents.torrents.keys().copied().collect();
    for id in ids {
        let remaining = state.cache.take_torrent_blocks(id.0);
        let Some(entry) = state.torrents.torrents.get_mut(&id) else {
            continue;
        };
        let torrent = &mut entry.torrent;
        let mut changed = false;
        for (block, _) in remaining {
            torrent.completed_blocks.unset(block as usize);
            changed = true;
        }
        if unsettled.contains(&id) {
            for piece in 0..torrent.blocks.piece_count() {
                if !torrent.checked_pieces.test(piece as usize) {
                    let span = torrent.blocks.block_span_for_piece(piece);
                    torrent
                        .completed_blocks
                        .unset_span(span.begin as usize, span.end as usize);
                    changed = true;
                }
            }
        }
        if changed {
            torrent.dirty = true;
        }
    }
}
