#![forbid(unsafe_code)]

//! Reactor-side application of disk results and torrent completion effects.

use bytes::Bytes;

use crate::disk::MoveJournal;
use crate::disk::open_files::OpenFiles;
use crate::disk::relocate::{RelocateError, RelocateOutcome};
use crate::error::{EngineError, TorrentError};
use crate::peer::{BlockRequest, PeerConnectionId};
use crate::torrent::lifecycle::TorrentLifecycle;
use crate::torrent::state::{TorrentEntry, finish_relocate, set_state};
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
        return Ok(
            if on_verify_result(lifecycle, id, generation, result, now)? {
                DiskAction::VerifyApplied(result)
            } else {
                DiskAction::Stale
            },
        );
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
            let entry = lifecycle
                .torrents
                .get_mut(&id)
                .ok_or(TorrentError::NotFound)?;
            let ready = on_block_received(entry, block)?;
            entry.torrent.mark_changed(now);
            Ok(DiskAction::CheckPieces(ready))
        }
        DiskCompletion::CacheFlush(result) => {
            finish_io(lifecycle, files, id, result, now)?;
            Ok(DiskAction::CacheFlushed)
        }
        DiskCompletion::Relocate(completion) => {
            let entry = lifecycle
                .torrents
                .get_mut(&id)
                .ok_or(TorrentError::NotFound)?;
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
    let Some(entry) = lifecycle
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
    let MoveCompletion {
        journal,
        previous,
        result,
    } = completion;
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
