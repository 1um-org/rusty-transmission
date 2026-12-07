//! File suffix changes and torrent completeness transitions.

use std::path::{Path, PathBuf};

use super::state::{TorrentEntry, is_complete};
use super::storage_loc::{
    file_subpath, file_wanted, find_file, is_pad_file, parent_dir, with_part_suffix,
};
use super::{Torrent, TorrentState};
use crate::disk::ConfinedDir;
use crate::disk::cache::is_pad_path;
use crate::disk::open_files::{OpenFileRequest, OpenFiles};
use crate::error::TorrentError;
use crate::seams::PrivacyProfile;

pub struct CompletionIo<'a> {
    pub root: &'a ConfinedDir,
    pub profile: PrivacyProfile,
    pub rename_partial_files: bool,
    pub now: i64,
}

impl CompletionIo<'_> {
    fn rename(&self, path: &str, ok: bool) {
        let p = Path::new(path);
        update_file_path(self.root, p, ok, self.rename_partial_files, self.profile);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PieceCompletion {
    pub piece: u32,
    pub completed_files: Vec<usize>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Completeness {
    #[default]
    Leech,
    PartialSeed,
    Seed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompletionAction {
    Verify,
    CloseFiles,
    AnnounceCompleted,
    MoveTo(PathBuf),
    Done {
        recently_downloaded: bool,
    },
    Changed {
        completeness: Completeness,
        was_running: bool,
    },
    SaveResume,
    RunDoneHook,
}

pub struct CompletionCheck<'a> {
    pub previous: Completeness,
    pub verify_when_complete: bool,
    pub just_verified: bool,
    pub downloaded_this_session: u64,
    pub current_dir: &'a Path,
    pub now: i64,
}

/// Adjusts a persisted filename in both directions. Rename failures are logged.
pub fn update_file_path(
    root: &ConfinedDir,
    path: &Path,
    complete: bool,
    rename_partial_files: bool,
    profile: PrivacyProfile,
) -> bool {
    if is_pad_path(path) {
        return false;
    }
    let target = if rename_partial_files && !complete {
        with_part_suffix(path)
    } else {
        path.to_path_buf()
    };
    let change = || -> Result<bool, TorrentError> {
        let Some(source) = find_file(root, path, profile)? else {
            return Ok(false);
        };
        if source == target {
            return Ok(false);
        }
        let old = source.file_name().ok_or_else(|| invalid_file(&source))?;
        let new = target.file_name().ok_or_else(|| invalid_file(&target))?;
        parent_dir(root, path, profile)?.rename_within(old, new)?;
        Ok(true)
    };
    match change() {
        Ok(changed) => changed,
        Err(e) => {
            let (src, dst) = (path.display(), target.display());
            log::error!("Couldn't move '{src}' to '{dst}': {e}");
            false
        }
    }
}

fn invalid_file(path: &Path) -> TorrentError {
    TorrentError::InvalidArgument(format!("invalid file path '{}'", path.display()))
}

pub fn file_complete(torrent: &Torrent, file: usize) -> bool {
    let map = torrent.file_pieces.as_ref();
    let Some(span) = map.and_then(|m| m.byte_span_for_file(file)) else {
        return false;
    };
    if span.begin == span.end {
        return true;
    }
    let begin = torrent.blocks.byte_loc(span.begin).block as usize;
    let end = torrent.blocks.byte_loc(span.end - 1).block as usize + 1;
    let need = end - begin;
    torrent.completed_blocks.count() >= need
        && torrent.completed_blocks.count_range(begin, end) == need
}

fn piece_complete(torrent: &Torrent, piece: u32) -> bool {
    let s = torrent.blocks.block_span_for_piece(piece);
    let (b, e) = (s.begin as usize, s.end as usize);
    torrent.completed_blocks.count_range(b, e) == e - b
}

/// Marks the piece verified, flushes writes, closes finished files, and updates their names and mtimes.
pub fn on_piece_completed(
    entry: &mut TorrentEntry,
    piece: u32,
    files: &mut OpenFiles,
    io: CompletionIo<'_>,
    flush: impl FnOnce() -> Result<(), TorrentError>,
) -> Result<PieceCompletion, TorrentError> {
    let torrent = &mut entry.torrent;
    let map = torrent
        .file_pieces
        .as_ref()
        .filter(|_| piece < torrent.blocks.piece_count())
        .ok_or_else(|| TorrentError::InvalidArgument(format!("invalid piece index {piece}")))?;
    let span = torrent.blocks.block_span_for_piece(piece);
    torrent
        .completed_blocks
        .set_span(span.begin as usize, span.end as usize, true);
    torrent.checked_pieces.set(piece as usize, true);
    let span = map.file_span_for_piece(piece);
    let completed_files: Vec<_> = (span.begin..span.end)
        .filter(|&file| !is_pad_file(torrent, file) && file_complete(torrent, file))
        .collect();
    entry.flags.mark_dirty(&mut entry.torrent);

    if entry.resume.sequential_download == Some(true) || !completed_files.is_empty() {
        flush()?;
    }
    for &file in &completed_files {
        on_file_completed(entry, file, files, &io)?;
    }
    Ok(PieceCompletion {
        piece,
        completed_files,
    })
}

pub fn on_file_completed(
    entry: &mut TorrentEntry,
    file: usize,
    files: &mut OpenFiles,
    io: &CompletionIo<'_>,
) -> Result<(), TorrentError> {
    if is_pad_file(&entry.torrent, file) {
        return Ok(());
    }
    let path = file_subpath(entry, file)
        .ok_or_else(|| TorrentError::InvalidArgument(format!("invalid file index {file}")))?;
    let file_index =
        u32::try_from(file).map_err(|error| TorrentError::InvalidArgument(error.to_string()))?;
    files.close_file(entry.torrent.id.0, file_index);
    let map = entry.torrent.file_pieces.as_ref();
    let span = map.and_then(|m| m.byte_span_for_file(file));
    if span.is_some_and(|s| s.begin == s.end) && file_wanted(entry, file) {
        files.get_or_open(
            entry.torrent.id.0,
            file_index,
            OpenFileRequest {
                root: io.root,
                path: Path::new(path),
                writable: true,
                expected_len: 0,
                preallocation: Default::default(),
                profile: io.profile,
            },
        )?;
        files.close_file(entry.torrent.id.0, file_index);
    }
    io.rename(path, true);
    let count = map.map_or(0, |m| m.file_count());
    entry.resume.mtimes.resize(count, 0);
    if let Some(mtime) = entry.resume.mtimes.get_mut(file) {
        *mtime = io.now;
    }
    entry.flags.mark_dirty(&mut entry.torrent);
    Ok(())
}

/// Reapplies naming after verification, including restoring suffixes to damaged files.
pub fn refresh_file_paths_after_verify(entry: &TorrentEntry, io: &CompletionIo<'_>) {
    let Some(map) = &entry.torrent.file_pieces else {
        return;
    };
    for file in 0..map.file_count() {
        if !is_pad_file(&entry.torrent, file)
            && let Some(path) = file_subpath(entry, file)
        {
            io.rename(path, file_complete(&entry.torrent, file));
        }
    }
}

pub fn completeness(entry: &TorrentEntry) -> Completeness {
    let torrent = &entry.torrent;
    let Some(map) = &torrent.file_pieces else {
        return Completeness::Leech;
    };
    if is_complete(torrent) {
        return Completeness::Seed;
    }
    for index in (0..map.file_count()).filter(|&file| file_wanted(entry, file)) {
        let nonempty = map
            .byte_span_for_file(index)
            .is_some_and(|s| s.begin < s.end);
        if nonempty
            && let Some(span) = map.piece_span_for_file(index)
            && !(span.begin..span.end).all(|piece| piece_complete(torrent, piece))
        {
            return Completeness::Leech;
        }
    }
    Completeness::PartialSeed
}

/// Component-wise path equality (ignores trailing slashes).
pub fn paths_equal(a: &str, b: &str) -> bool {
    Path::new(a).components().eq(Path::new(b).components())
}

/// Returns actor actions in execution order. Persist the returned Changed state for the next check.
pub fn recheck_completeness(
    entry: &mut TorrentEntry,
    input: CompletionCheck<'_>,
) -> Vec<CompletionAction> {
    let current = completeness(entry);
    if input.previous == current {
        return Vec::new();
    }
    let running = entry.torrent.state == TorrentState::Running;
    let done = current != Completeness::Leech;
    let recent = input.downloaded_this_session != 0;
    if done && running && input.verify_when_complete && !input.just_verified {
        return vec![CompletionAction::Verify];
    }

    let mut actions = Vec::new();
    if done {
        actions.push(CompletionAction::CloseFiles);
        if recent {
            actions.push(CompletionAction::AnnounceCompleted);
        }
        entry.resume.done_date = Some(input.now);
        if let (Some(incomplete), Some(download)) = (
            entry.resume.incomplete_dir.as_deref(),
            entry.resume.download_dir.as_deref(),
        ) && input.current_dir == Path::new(incomplete)
            && !paths_equal(incomplete, download)
        {
            actions.push(CompletionAction::MoveTo(download.into()));
        }
        actions.push(CompletionAction::Done {
            recently_downloaded: recent,
        });
    }
    actions.push(CompletionAction::Changed {
        completeness: current,
        was_running: running,
    });
    entry.torrent.mark_changed(input.now);
    entry.flags.mark_dirty(&mut entry.torrent);
    actions.extend(done.then_some(CompletionAction::SaveResume));
    actions.extend((done && recent).then_some(CompletionAction::RunDoneHook));
    actions
}
