#![forbid(unsafe_code)]

//! Reactor-side application of disk results and torrent completion effects.

use crate::disk::cache::{is_pad_path, layout_paths_with_pads};
use crate::disk::open_files::{OpenFileRequest, OpenFiles};
use crate::disk::prealloc::Preallocation;
use crate::disk::relocate::{RelocateError, RelocateOutcome};
use crate::disk::{ConfinedDir, MoveJournal};
use crate::error::{EngineError, TorrentError};
use crate::seams::PrivacyProfile;
use crate::torrent::completion::update_file_path;
use crate::torrent::lifecycle::TorrentLifecycle;
use crate::torrent::state::{FileStamp, TorrentEntry, finish_relocate, set_state};
use crate::torrent::storage_loc::{file_subpath, probe_dirs};
use crate::torrent::verify::apply_piece_result;
use crate::torrent::{TorrentId, TorrentState};
use std::{
    collections::BTreeSet,
    io,
    path::{Component, Path, PathBuf},
};
#[path = "on_io_completion.rs"]
mod on_io_completion;
pub(crate) use on_io_completion::{HookOutcomeRx, submit_hook_outcome};
pub use on_io_completion::{
    MetadataServeDone, can_serve_metadata, on_block_received, on_piece_completed, on_piece_failed,
    prepare_metadata_serve, read_metadata_piece, run_done_hook, transport_prefs,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerifyResult {
    Piece { piece: u32, passed: bool },
    Finished,
}
pub enum DiskCompletion {
    Write(u32, Result<(), EngineError>),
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
    CheckPieces(Vec<u32>),
    VerifyApplied(VerifyResult),
    Relocated(RelocateOutcome),
}

/// Apply a completed disk job.
pub fn on_disk_complete(
    lc: &mut TorrentLifecycle,
    files: &mut OpenFiles,
    id: TorrentId,
    job: DiskCompletion,
    now: i64,
) -> Result<DiskAction, TorrentError> {
    match job {
        DiskCompletion::Verify(g, res) => Ok(if on_verify_result(lc, id, g, res, now)? {
            DiskAction::VerifyApplied(res)
        } else {
            DiskAction::Stale
        }),
        _ if !lc.torrents.contains_key(&id) => Ok(DiskAction::Stale),
        DiskCompletion::Write(block, res) => {
            finish_io(lc, files, id, res, now)?;
            let entry = lc.torrents.get_mut(&id).ok_or(TorrentError::NotFound)?;
            let ready = on_block_received(entry, block)?;
            entry.torrent.mark_changed(now);
            Ok(DiskAction::CheckPieces(ready))
        }
        DiskCompletion::Relocate(comp) => {
            let entry = lc.torrents.get_mut(&id).ok_or(TorrentError::NotFound)?;
            finish_move(entry, files, *comp, now)
        }
    }
}

pub fn on_verify_result(
    lc: &mut TorrentLifecycle,
    id: TorrentId,
    generation: u64,
    result: VerifyResult,
    now: i64,
) -> Result<bool, TorrentError> {
    if !lc.verify.is_current(id, generation) {
        return Ok(false);
    }
    let Some(entry) = lc
        .torrents
        .get_mut(&id)
        .filter(|e| e.torrent.verify_generation == generation)
    else {
        return Ok(false);
    };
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
        VerifyResult::Finished => lc.complete_verify(id, generation, now),
    }
}

fn finish_io<T>(
    lc: &mut TorrentLifecycle,
    files: &mut OpenFiles,
    id: TorrentId,
    res: Result<T, EngineError>,
    now: i64,
) -> Result<T, TorrentError> {
    res.map_err(|error| {
        files.close_torrent(id.0);
        let _ = lc
            .stop(id, now, false)
            .map_err(|e| log::error!("stop after disk error: {e}"));
        if let Some(entry) = lc.torrents.get_mut(&id) {
            entry.flags.local_error = Some(error.to_string());
            entry.torrent.mark_changed(now);
        }
        error.into()
    })
}

fn finish_move(
    entry: &mut TorrentEntry,
    files: &mut OpenFiles,
    comp: MoveCompletion,
    now: i64,
) -> Result<DiskAction, TorrentError> {
    let (journal, previous, result) = (comp.journal, comp.previous, comp.result);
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
            if entry.resume.incomplete_dir.is_some() {
                entry.resume.done_date = None;
            }
            entry.flags.local_error = Some(error.to_string());
            entry.torrent.mark_changed(now);
            entry.flags.mark_dirty(&mut entry.torrent);
            Err(error.into())
        }
    }
}

fn invalid(msg: &str) -> TorrentError {
    TorrentError::InvalidArgument(msg.into())
}

pub(crate) fn stat_stamp(
    root: &ConfinedDir,
    path: &Path,
    profile: PrivacyProfile,
) -> Option<FileStamp> {
    let leaf = path.file_name()?;
    let mut held = None;
    for part in path.parent()?.components() {
        let Component::Normal(seg) = part else {
            return None;
        };
        let cur = held.as_ref().unwrap_or(root);
        held = Some(cur.open_subdir(seg, profile).ok()?);
    }
    let dir = held.as_ref().unwrap_or(root);
    let stat = dir.stat_entry(leaf, !profile.is_strict()).ok()?;
    Some(FileStamp::from_stat(&stat))
}

pub(crate) fn finish_checked_files(
    id: u64,
    root: &ConfinedDir,
    profile: PrivacyProfile,
    rename: bool,
    open: &mut OpenFiles,
    completing: Vec<(usize, PathBuf, bool)>,
    failed_files: &BTreeSet<usize>,
) -> Result<Vec<(usize, FileStamp)>, EngineError> {
    let mut files = Vec::new();
    for (f, path, empty_wanted) in completing {
        if failed_files.contains(&f) || is_pad_path(&path) {
            continue;
        }
        if empty_wanted {
            let req = OpenFileRequest {
                root,
                path: &path,
                writable: true,
                expected_len: 0,
                preallocation: Preallocation::default(),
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
    pub(in crate::session) missing_part: Vec<bool>,
}

pub(in crate::session) fn layout_spec(entry: &TorrentEntry) -> Result<LayoutSpec, EngineError> {
    let (err, t) = (io::Error::other, &entry.torrent);
    let Some(pieces) = t.file_pieces.clone() else {
        return Err(err("missing file layout").into());
    };
    let Some(meta) = &t.metainfo else {
        return Err(err("missing metainfo").into());
    };
    let [first, second] = probe_dirs(entry);
    let Some(base) = first.or(second) else {
        return Err(err("missing download dir").into());
    };
    let paths = layout_paths_with_pads(&meta.files, |i, f| {
        PathBuf::from(file_subpath(entry, i).unwrap_or(&f.path))
    });
    let missing_part = vec![false; paths.len()];
    let secondary = first
        .and(second)
        .filter(|s| Some(*s) != first)
        .map(PathBuf::from);
    Ok(LayoutSpec {
        base: base.into(),
        download_dir: secondary,
        paths,
        pieces,
        preallocation: Preallocation::default(),
        missing_part,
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
    if super::settings::flag(raw, "rename_partial_files", true) {
        for (i, slot) in spec.missing_part.iter_mut().enumerate() {
            if spec.paths.get(i).is_some_and(|p| is_pad_path(p)) {
                continue;
            }
            *slot = !crate::torrent::completion::file_complete(&entry.torrent, i);
        }
    }
    Ok(spec)
}
