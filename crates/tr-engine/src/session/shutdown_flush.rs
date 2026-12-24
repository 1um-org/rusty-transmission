//! Flushes cached blocks at shutdown, updates flushed mtimes, and masks unflushed state.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::Instant as StdInstant;

use crate::disk::ConfinedDir;
use crate::disk::cache::{TorrentDiskIo, TorrentFileLayout};
use crate::seams::PrivacyProfile;
use crate::session::init::StartupState;
use crate::session::on_io::stat_stamp;
use crate::torrent::TorrentId;
use crate::torrent::state::{FileStamp, apply_file_stamps};

use super::SharedLayout;
use super::shutdown_util::report_save;

/// Flushes cached blocks before deadline, records post-flush file mtimes, and clears leftovers.
pub(super) fn flush_and_stamp(
    state: &mut StartupState,
    root_paths: &[PathBuf],
    layouts: &BTreeMap<TorrentId, SharedLayout>,
    unsettled: &BTreeSet<TorrentId>,
    profile: PrivacyProfile,
    deadline: StdInstant,
) {
    // Their files may be in use by a running job, and one failed write would stop `flush_all`.
    clear_unflushed(state, unsettled.iter().copied().collect(), true);
    if StdInstant::now() < deadline && !layouts.is_empty() {
        let mut touched: BTreeMap<TorrentId, BTreeSet<usize>> = BTreeMap::new();
        for (&id, layout) in layouts {
            let Some(entry) = state.torrents.torrents.get(&id) else {
                continue;
            };
            for blk in state.cache.torrent_block_indices(id.0) {
                let piece = entry.torrent.blocks.block_loc(blk).piece;
                let span = layout.file_pieces.file_span_for_piece(piece);
                touched.entry(id).or_default().extend(span.begin..span.end);
            }
        }
        let roots: Vec<Option<ConfinedDir>> = root_paths
            .iter()
            .map(|path| {
                (StdInstant::now() < deadline)
                    .then(|| ConfinedDir::open_root(path, profile).ok())
                    .flatten()
            })
            .collect();
        let mut cache_io = TorrentDiskIo {
            open_files: &mut state.open_files,
            resolve: |id| {
                let layout = layouts.get(&TorrentId(id))?;
                Some(TorrentFileLayout {
                    root: roots.get(layout.root)?.as_ref()?,
                    file_pieces: &layout.file_pieces,
                    paths: &layout.paths,
                    preallocation: layout.preallocation,
                    profile,
                })
            },
        };
        report_save(state.cache.flush_all(&mut state.blocks, &mut cache_io));
        for (id, files) in touched {
            let (Some(layout), Some(entry)) =
                (layouts.get(&id), state.torrents.torrents.get_mut(&id))
            else {
                continue;
            };
            let root = roots.get(layout.root).and_then(Option::as_ref);
            let mut stamps = Vec::with_capacity(files.len());
            for idx in files {
                let stamp = u32::try_from(idx)
                    .ok()
                    .and_then(|file| state.open_files.get_cached(id.0, file, false))
                    .and_then(|fd| fd.as_file().metadata().ok())
                    .map(|meta| FileStamp::from_meta(&meta))
                    .or_else(|| {
                        root.zip(layout.paths.get(idx))
                            .and_then(|(dir, path)| stat_stamp(dir, path, profile))
                    });
                if let Some(stamp) = stamp {
                    stamps.push((idx, stamp));
                }
            }
            apply_file_stamps(entry, &stamps);
        }
    }
    let ids = state.torrents.torrents.keys().copied().collect();
    clear_unflushed(state, ids, false);
    state.open_files.close_all();
}

/// Drops cached blocks and unsets their completion bits and the checked bits of their pieces; for
/// an `unsettled` torrent also unsets every unverified block.
fn clear_unflushed(state: &mut StartupState, ids: Vec<TorrentId>, unsettled: bool) {
    for id in ids {
        let remaining = state.cache.take_torrent_blocks(id.0);
        let Some(entry) = state.torrents.torrents.get_mut(&id) else {
            continue;
        };
        let torrent = &mut entry.torrent;
        torrent.dirty |= unsettled || !remaining.is_empty();
        if unsettled {
            let mut blocks = std::mem::take(&mut torrent.completed_blocks);
            torrent.unset_unverified(&mut blocks);
            torrent.completed_blocks = blocks;
        }
        for (block, _) in remaining {
            torrent.completed_blocks.unset(block as usize);
            let first = torrent.blocks.block_loc(block).piece as usize;
            let last = torrent.blocks.block_last_loc(block).piece as usize;
            torrent.checked_pieces.unset_span(first, last + 1);
        }
    }
}
