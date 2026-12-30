//! Completion of batched peer-wire disk jobs.

use crate::discovery::announcer::AnnounceEvent;
use crate::disk::cache::BLOCK_SIZE;
use crate::error::EngineError;
use crate::session::actor::actor_verify::post::{verified_completeness, will_be_complete};
use crate::session::cmd_torrent::CompleteMove;
use crate::session::io_faults::IoFault;
use crate::session::scripts::{CheckedPiece, ScriptEvent};
use crate::torrent::TorrentId;
use crate::torrent::completion::{
    Completeness, CompletionAction, CompletionCheck, recheck_completeness,
};
use crate::torrent::state::{TorrentEntry, apply_file_stamps};
use crate::torrent::storage_loc::file_subpath;
use std::path::{Path, PathBuf};
use tokio::time::Instant;

use super::{SessionActor, WireDiskDone};
const POOL_HEADROOM_BYTES: usize = 4 * 1024 * 1024;

impl SessionActor {
    /// Pool bytes the wire may hold: the configured cache plus headroom for in-flight blocks.
    pub(in crate::session) fn wire_pool_ceiling(&self) -> usize {
        let blocks = self.inbox.state.cache.max_blocks();
        blocks
            .saturating_mul(BLOCK_SIZE)
            .saturating_add(POOL_HEADROOM_BYTES)
            .min(self.inbox.state.blocks.ceiling_bytes - POOL_HEADROOM_BYTES)
    }

    pub(in crate::session) fn finish_wire_disk(&mut self, done: WireDiskDone) {
        self.work.wire_disk_active = self.work.wire_disk_active.saturating_sub(1);
        let mut worker = done.worker;
        self.note_checkin(done.open_at_checkout, Some(worker.files_mut()));
        worker.sync_fd_epoch(self.work.fd_epoch);
        if self.work.disk_workers.is_empty() {
            self.work.disk_workers.push(worker);
        }
        for (item, checks) in done.results {
            let (id, writes, hash_read_bytes) = (item.id, item.writes, item.piece_hash_read_bytes);
            if hash_read_bytes > 0 {
                let t = self.tel();
                t.piece_hash_read_bytes = t.piece_hash_read_bytes.saturating_add(hash_read_bytes);
                self.record_logical_disk_read(hash_read_bytes);
            }
            self.work.ownership.release_job(&id);
            let pieces = match item.pieces {
                Ok(pieces) => pieces,
                Err(error) => {
                    self.fail_wire_disk(id, writes, checks, IoFault::Write, &error);
                    continue;
                }
            };
            let mut written_bytes = 0u64;
            for (_, d) in writes {
                written_bytes = written_bytes.saturating_add(d.len() as u64);
                self.inbox.state.blocks.reclaim(d);
            }
            if written_bytes > 0 {
                self.work.last_download_write = Some(Instant::now());
                self.record_logical_disk_write(written_bytes);
            }
            let now = self.inbox.seams.clock.now_unix();
            let (mut relocated, mut move_fault) = (false, None);
            if let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id) {
                match item.moved_to {
                    Some(Ok(_)) => {
                        entry.resume.incomplete_dir = None;
                        entry.file_stamps.clear();
                        apply_file_stamps(entry, &item.file_stamps);
                        entry.flags.mark_dirty(&mut entry.torrent);
                        self.network.layouts.remove(&id);
                        self.network.layout_gen.remove(&id);
                        relocated = true;
                    }
                    Some(Err(err)) => {
                        apply_file_stamps(entry, &item.file_stamps);
                        move_fault = Some(err);
                    }
                    None => apply_file_stamps(entry, &item.file_stamps),
                }
            }
            self.commit_pieces(id, pieces, move_fault.is_none());
            if let Some(err) = move_fault {
                self.work.retry_moves.remove(&id);
                self.fail_torrent_io(id, IoFault::Write, &err.to_string(), now);
            } else if relocated {
                self.prepare_layout(id);
            }
        }
        if !self.work.closing {
            let stalled = !self.work.pending_pieces.is_empty() && self.work.disk_flush.is_none();
            self.flush_wire_disk_if_needed(stalled);
            self.pump_layouts();
            if self.work.pool_throttled
                && self.inbox.state.blocks.used_bytes() < self.wire_pool_ceiling()
            {
                self.set_pool_throttled(false);
                self.refill_idle_peers();
            }
        }
    }

    fn commit_pieces(&mut self, id: TorrentId, pieces: Vec<CheckedPiece>, hook: bool) {
        let before = self
            .inbox
            .state
            .torrents
            .torrents
            .get(&id)
            .map(verified_completeness);
        let any = !pieces.is_empty();
        pieces.into_iter().for_each(|p| self.commit_piece(p));
        let after = self
            .inbox
            .state
            .torrents
            .torrents
            .get(&id)
            .map(verified_completeness);
        if any
            && let (Some(p), Some(c)) = (before, after)
            && c != p
        {
            self.recheck_after_commit(id, p, hook, None);
        }
    }

    pub(in crate::session) fn prepare_complete_move(
        &self,
        entry: &TorrentEntry,
        pieces: &[u32],
    ) -> Result<Option<CompleteMove>, EngineError> {
        let r = &entry.resume;
        let (Some(inc), Some(dl)) = (r.incomplete_dir.as_deref(), r.download_dir.as_deref()) else {
            return Ok(None);
        };
        if pieces.is_empty() || inc.is_empty() || dl.is_empty() || inc == dl {
            return Ok(None);
        }
        let Some(meta) = entry.torrent.metainfo.as_ref() else {
            return Ok(None);
        };
        if !will_be_complete(entry, pieces) {
            return Ok(None);
        }
        let paths = crate::disk::cache::layout_paths_with_pads(&meta.files, |i, f| {
            PathBuf::from(file_subpath(entry, i).unwrap_or(&f.path))
        });
        Ok(Some(CompleteMove {
            info_hash: entry.torrent.info_hash,
            source_root: inc.into(),
            target_root: dl.into(),
            config_dir: self.inbox.state.dirs.config.try_clone()?,
            roots: self.inbox.config.roots.clone(),
            paths,
        }))
    }

    pub(in crate::session) fn recheck_after_commit(
        &mut self,
        id: TorrentId,
        previous: Completeness,
        allow_done_hook: bool,
        downloaded_override: Option<u64>,
    ) {
        let now = self.inbox.seams.clock.now_unix();
        let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id) else {
            return;
        };
        let r = &entry.resume;
        let (dl, had_done) = (
            downloaded_override.or(r.downloaded).unwrap_or(0),
            r.done_date.is_some(),
        );
        let dir = r
            .incomplete_dir
            .as_deref()
            .or(r.download_dir.as_deref())
            .unwrap_or_default()
            .to_owned();
        let (hash, mut move_to, mut run_hook, mut announce, mut save_resume) =
            (entry.torrent.info_hash, None, false, false, false);
        let ok = allow_done_hook && entry.flags.local_error.is_none();
        let check = CompletionCheck {
            previous,
            verify_when_complete: false,
            just_verified: true,
            downloaded_this_session: dl,
            current_dir: Path::new(&dir),
            now,
        };
        let actions = recheck_completeness(entry, check);
        if !ok && !had_done {
            entry.resume.done_date = None;
        }
        for action in actions {
            match action {
                CompletionAction::CloseFiles => {
                    self.work.close_torrent_files(id);
                    self.create_empty_files_on_done(id);
                }
                CompletionAction::AnnounceCompleted => announce = ok,
                CompletionAction::RunDoneHook if ok && !had_done => run_hook = true,
                CompletionAction::MoveTo(dest) if ok => move_to = Some(dest),
                CompletionAction::SaveResume => save_resume = true,
                CompletionAction::Verify
                | CompletionAction::Done { .. }
                | CompletionAction::Changed { .. }
                | CompletionAction::MoveTo(_)
                | CompletionAction::RunDoneHook => {}
            }
        }
        let moved = move_to
            .as_ref()
            .is_none_or(|d| self.finish_completion_move(id, hash, None, d.clone(), run_hook));
        if !moved
            && !had_done
            && let Some(e) = self.inbox.state.torrents.torrents.get_mut(&id)
        {
            e.resume.done_date = None;
        } else if announce {
            self.network
                .discovery
                .announcer
                .queue_event(hash, AnnounceEvent::Completed, now);
        }
        if move_to.is_none() && run_hook {
            self.run_hook_event(id, ScriptEvent::Done, Path::new(&dir));
        }
        if save_resume {
            if let Some(e) = self.inbox.state.torrents.torrents.get_mut(&id) {
                e.flags.mark_dirty(&mut e.torrent);
            }
            if !self.work.closing
                && !self.work.saving
                && let Err(err) = self.save_state(&mut None)
            {
                log::debug!("completion resume save deferred: {err}");
            }
        }
    }

    /// A failed flush drops its blocks, stops the torrent and keeps resume data truthful.
    pub(in crate::session) fn fail_wire_disk(
        &mut self,
        id: TorrentId,
        writes: Vec<(u32, bytes::Bytes)>,
        checks: Vec<u32>,
        fault: IoFault,
        error: &EngineError,
    ) {
        let now = self.inbox.seams.clock.now_unix();
        let pending = self.work.pending_pieces.remove(&id).unwrap_or_default();
        let state = &mut self.inbox.state;
        let cached = state.cache.take_torrent_blocks(id.0);
        if !writes.is_empty() || !cached.is_empty() {
            self.work.last_download_write = Some(Instant::now());
        }
        let mut entry = state.torrents.torrents.get_mut(&id);
        for (b, data) in writes.into_iter().chain(cached) {
            state.blocks.reclaim(data);
            if let Some(entry) = entry.as_mut() {
                let t = &mut entry.torrent;
                let mut pieces = t.blocks.block_loc(b).piece..=t.blocks.block_last_loc(b).piece;
                if !pieces.any(|p| t.checked_pieces.test(p as usize)) {
                    t.completed_blocks.unset(b as usize);
                }
            }
        }
        if let Some(entry) = entry {
            let t = &mut entry.torrent;
            for piece in checks.into_iter().chain(pending) {
                if piece < t.blocks.piece_count() && !t.checked_pieces.test(piece as usize) {
                    crate::torrent::verify::apply_piece_result(t, piece, false);
                }
            }
        }
        self.fail_torrent_io(id, fault, &error.to_string(), now);
    }

    fn refill_idle_peers(&mut self) {
        let (opts, now, book) = (self.wire_options(), self.now_utp(), &self.network.book);
        let idle: Vec<_> = self
            .network
            .peers_by_id
            .iter()
            .filter_map(|(&p, &t)| {
                book.get(p)
                    .filter(|a| !a.wire.remote_choking)
                    .map(|_| (p, t))
            })
            .collect();
        idle.into_iter()
            .for_each(|(p, t)| self.refill_peer(p, t, opts, now));
    }
}
