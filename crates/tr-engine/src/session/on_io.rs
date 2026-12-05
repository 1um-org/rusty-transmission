#![forbid(unsafe_code)]

//! Reactor-side application of disk results and torrent completion effects.

use std::{collections::BTreeSet, io, path::{Component, Path, PathBuf}};

use bytes::Bytes;

use crate::disk::MoveJournal;
use crate::disk::open_files::{OpenFileRequest, OpenFiles};
use crate::disk::prealloc::Preallocation;
use crate::disk::relocate::{RelocateError, RelocateOutcome};
use crate::error::{EngineError, TorrentError};
use crate::peer::{BlockRequest, PeerConnectionId};
use crate::seams::PrivacyProfile;
use crate::torrent::completion::update_file_path;
use crate::torrent::lifecycle::TorrentLifecycle;
use crate::torrent::state::{FileStamp, TorrentEntry, finish_relocate, set_state};
use crate::torrent::storage_loc::file_subpath;
use crate::torrent::verify::apply_piece_result;
use crate::torrent::{TorrentId, TorrentState};

#[path = "on_io_completion.rs"]
mod on_io_completion;
pub use on_io_completion::{
    MetadataServeDone, can_serve_metadata, check_piece, completion_actions, move_completed,
    on_block_received, on_piece_completed, on_piece_failed, on_verified_files,
    prepare_metadata_serve, read_metadata_piece, run_done_hook, transport_prefs,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerifyResult {
    Piece { piece: u32, passed: bool },
    Finished,
}

pub enum DiskCompletion {
    Read(PeerConnectionId, BlockRequest, Result<Bytes, EngineError>),
    Write(u32, Result<(), EngineError>),
    CacheFlush(Result<(), EngineError>),
    Verify(u64, VerifyResult),
    Relocate(Box<MoveCompletion>),
}

pub struct MoveCompletion {
    pub journal: MoveJournal,
    pub previous: TorrentState,
    pub result: Result<RelocateOutcome, RelocateError>,
}

#[derive(Debug)]
pub enum DiskAction {
    Stale,
    Upload(PeerConnectionId, BlockRequest, Bytes),
    CheckPieces(Vec<u32>),
    CacheFlushed,
    VerifyApplied(VerifyResult),
    Relocated(RelocateOutcome),
}

/// Apply a completed disk job. Read buffers retain their ownership for the upload consumer.
pub fn on_disk_complete(
    lifecycle: &mut TorrentLifecycle,
    files: &mut OpenFiles,
    id: TorrentId,
    job: DiskCompletion,
    now: i64,
) -> Result<DiskAction, TorrentError> {
    if let DiskCompletion::Verify(generation, result) = job {
        let applied = on_verify_result(lifecycle, id, generation, result, now)?;
        return Ok(if applied { DiskAction::VerifyApplied(result) } else { DiskAction::Stale });
    }
    if !lifecycle.torrents.contains_key(&id) {
        return Ok(DiskAction::Stale);
    }
    match job {
        DiskCompletion::Read(peer, request, result) => {
            let bytes = finish_io(lifecycle, files, id, result, now)?;
            if bytes.len() != request.length as usize {
                return Err(invalid("disk read length differs from the peer request"));
            }
            Ok(DiskAction::Upload(peer, request, bytes))
        }
        DiskCompletion::Write(block, result) => {
            finish_io(lifecycle, files, id, result, now)?;
            let entry = lifecycle.torrents.get_mut(&id).ok_or(TorrentError::NotFound)?;
            let ready = on_block_received(entry, block)?;
            entry.torrent.mark_changed(now);
            Ok(DiskAction::CheckPieces(ready))
        }
        DiskCompletion::CacheFlush(result) => {
            finish_io(lifecycle, files, id, result, now)?;
            Ok(DiskAction::CacheFlushed)
        }
        DiskCompletion::Relocate(completion) => {
            let entry = lifecycle.torrents.get_mut(&id).ok_or(TorrentError::NotFound)?;
            finish_move(entry, files, *completion, now)
        }
        DiskCompletion::Verify(..) => Ok(DiskAction::Stale),
    }
}

pub fn on_verify_result(
    lifecycle: &mut TorrentLifecycle,
    id: TorrentId,
    generation: u64,
    result: VerifyResult,
    now: i64,
) -> Result<bool, TorrentError> {
    if !lifecycle.verify.is_current(id, generation) {
        return Ok(false);
    }
    let Some(entry) = lifecycle.torrents.get_mut(&id) else {
        return Ok(false);
    };
    if entry.torrent.verify_generation != generation {
        return Ok(false);
    }
    match result {
        VerifyResult::Piece { piece, passed } => {
            if piece >= entry.torrent.blocks.piece_count() {
                return Err(invalid("verify result has an invalid piece index"));
            }
            apply_piece_result(&mut entry.torrent, piece, passed);
            entry.torrent.mark_changed(now);
            entry.flags.mark_dirty(&mut entry.torrent);
            Ok(true)
        }
        VerifyResult::Finished => lifecycle.complete_verify(id, generation, now),
    }
}

fn finish_io<T>(
    lifecycle: &mut TorrentLifecycle,
    files: &mut OpenFiles,
    id: TorrentId,
    result: Result<T, EngineError>,
    now: i64,
) -> Result<T, TorrentError> {
    result.map_err(|error| {
        files.close_torrent(id.0);
        if let Err(stop_error) = lifecycle.stop(id, now, false) {
            log::error!("cannot stop torrent after disk error: {stop_error}");
        }
        if let Some(entry) = lifecycle.torrents.get_mut(&id) {
            entry.flags.local_error = Some(error.to_string());
            entry.torrent.mark_changed(now);
        }
        error.into()
    })
}

fn finish_move(
    entry: &mut TorrentEntry,
    files: &mut OpenFiles,
    completion: MoveCompletion,
    now: i64,
) -> Result<DiskAction, TorrentError> {
    let MoveCompletion { journal, previous, result } = completion;
    if !matches!(&entry.torrent.state, TorrentState::Relocating(active) if active == &journal) {
        return Ok(DiskAction::Stale);
    }
    files.close_torrent(entry.torrent.id.0);
    let running = previous == TorrentState::Running && result.is_ok();
    finish_relocate(&mut entry.torrent.state, running)?;
    match result {
        Ok(outcome) => {
            if previous == TorrentState::Queued {
                set_state(&mut entry.torrent.state, TorrentState::Queued)?;
            }
            entry.resume.download_dir =
                Some(journal.destination_root.to_string_lossy().into_owned());
            entry.resume.incomplete_dir = None;
            entry.flags.local_error = None;
            entry.file_stamps.clear();
            entry.mark_edited(now);
            Ok(DiskAction::Relocated(outcome))
        }
        Err(error) => {
            entry.flags.local_error = Some(error.to_string());
            entry.torrent.mark_changed(now);
            entry.flags.mark_dirty(&mut entry.torrent);
            Err(error.into())
        }
    }
}

fn invalid(message: &str) -> TorrentError {
    TorrentError::InvalidArgument(message.into())
}

pub(crate) fn stat_stamp(
    root: &crate::disk::ConfinedDir,
    path: &Path,
    profile: PrivacyProfile,
) -> Option<FileStamp> {
    let leaf = path.file_name()?;
    let mut held = None;
    for part in path.parent()?.components() {
        let Component::Normal(seg) = part else {
            return None;
        };
        held = Some(held.as_ref().unwrap_or(root).open_subdir(seg, profile).ok()?);
    }
    let dir = held.as_ref().unwrap_or(root);
    let stat = dir.stat_entry(leaf, !profile.is_strict()).ok()?;
    Some(FileStamp::from_stat(&stat))
}

pub(crate) fn finish_checked_files(
    id: u64,
    root: &crate::disk::ConfinedDir,
    profile: PrivacyProfile,
    rename: bool,
    open: &mut OpenFiles,
    completing: Vec<(usize, PathBuf, bool)>,
    failed_files: &BTreeSet<usize>,
) -> Result<Vec<(usize, FileStamp)>, EngineError> {
    let mut files = Vec::new();
    for (f, path, empty_wanted) in completing
        .into_iter()
        .filter(|(f, _, _)| !failed_files.contains(f))
    {
        if empty_wanted {
            let req = OpenFileRequest {
                root,
                path: &path,
                writable: true,
                expected_len: 0,
                preallocation: Default::default(),
                profile,
            };
            open.get_or_open(id, f as u32, req)?;
            open.close_file(id, f as u32);
        }
        update_file_path(root, &path, true, rename, profile);
        if let Some(stamp) = stat_stamp(root, &path, profile) {
            files.push((f, stamp));
        }
    }
    Ok(files)
}

pub(in crate::session) use super::init::{ReadyLayout, open_layout_checked, resolve_layout};

pub(in crate::session) struct LayoutSpec {
    pub(in crate::session) base: PathBuf,
    pub(in crate::session) download_dir: Option<PathBuf>,
    pub(in crate::session) paths: Vec<PathBuf>,
    pub(in crate::session) pieces: tr_codec::geometry::FilePieceMap,
    pub(in crate::session) preallocation: Preallocation,
}

pub(in crate::session) fn layout_spec(entry: &TorrentEntry) -> Result<LayoutSpec, EngineError> {
    let pieces = entry
        .torrent
        .file_pieces
        .clone()
        .ok_or_else(|| io::Error::other("missing file layout"))?;
    let done = crate::torrent::state::is_complete(&entry.torrent)
        && (entry.torrent.blocks.piece_count() == 0 || entry.torrent.checked_pieces.has_all());
    let inc = entry.resume.incomplete_dir.as_deref().filter(|p| !p.is_empty() && !done);
    let dl = entry.resume.download_dir.as_deref().filter(|p| !p.is_empty());
    let base = inc
        .or(entry.resume.download_dir.as_deref())
        .ok_or_else(|| io::Error::other("missing download dir"))?;
    let paths = (0..pieces.file_count())
        .map(|i| {
            file_subpath(entry, i)
                .map(PathBuf::from)
                .ok_or_else(|| io::Error::other("missing path"))
        })
        .collect::<Result<_, _>>()?;
    let download_dir = inc.and(dl).map(PathBuf::from);
    Ok(LayoutSpec {
        base: base.into(),
        download_dir,
        paths,
        pieces,
        preallocation: Preallocation::default(),
    })
}

pub(in crate::session) fn layout_spec_with(
    entry: &TorrentEntry,
    raw: &tr_codec::json::Value,
) -> Result<LayoutSpec, EngineError> {
    let mut spec = layout_spec(entry)?;
    spec.preallocation = match super::settings::number(raw, "preallocation", 1) {
        1 => Preallocation::Sparse,
        2 => Preallocation::Full,
        _ => Preallocation::None,
    };
    Ok(spec)
}
