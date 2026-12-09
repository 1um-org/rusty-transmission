#![forbid(unsafe_code)]

//! Verification start/dispatch helpers and unified torrent I/O fault teardown.

use crate::discovery::announcer::AnnounceEvent;
use crate::disk::{DiskJobKind, cache::is_pad_path, open_files::OpenFiles};
use crate::error::EngineError;
use crate::session::actor::SessionActor;
use crate::session::actor::actor_work::{
    Completion, VerifyCompletion, VerifyOut, VerifySlot, VerifyWork,
};
use crate::session::io_faults::{IoFault, record_io_fault};
use crate::session::on_io::{layout_spec, open_layout_checked};
use crate::torrent::state::TorrentEntry;
use crate::torrent::storage_loc::file_wanted;
use crate::torrent::verify::{VERIFY_SPAN_SIZE, VerifyCursor, VerifyStep, VerifyTarget};
use crate::torrent::{TorrentId, TorrentState};

impl SessionActor {
    pub(super) fn dispatch_verify<F>(
        &mut self,
        id: TorrentId,
        generation: u64,
        progress: f64,
        open_files: u64,
        job: F,
    ) -> Result<(), EngineError>
    where
        F: FnOnce() -> Result<VerifyOut, EngineError> + Send + 'static,
    {
        self.work.reserve()?;
        self.work.disk(DiskJobKind::Verify, job, move |result| {
            Completion::Verify(VerifyCompletion {
                id,
                generation,
                result: result.and_then(std::convert::identity),
            })
        })?;
        self.work.verifying = VerifySlot::Running(id, progress, open_files);
        self.work.torrent_jobs.insert(id);
        Ok(())
    }
    pub(in crate::session) fn start_verify(&mut self) -> Result<(), EngineError> {
        loop {
            let Some((id, generation)) = self.inbox.state.torrents.verify.active() else {
                if matches!(self.work.verifying, VerifySlot::Paused(..)) {
                    self.release_paused_verify();
                }
                return Ok(());
            };
            if matches!(self.work.verifying, VerifySlot::Running(..))
                || self.work.torrent_jobs.contains(&id)
            {
                return Ok(());
            }
            if self.inbox.state.cache.has_torrent_blocks(id.0) {
                // Flush cached sub-piece blocks before verify hashes them as missing.
                self.rearm_disk_flush();
                return Ok(());
            }
            if let VerifySlot::Paused(pid, pgen, mut work) =
                std::mem::take(&mut self.work.verifying)
            {
                if (pid, pgen) == (id, generation) {
                    if self.work.reserve().is_err() || !self.work.disk.has_capacity() {
                        self.work.verifying = VerifySlot::Paused(id, generation, work);
                        return Ok(());
                    }
                    let progress = work.progress();
                    let open = self.fold_verify_files(Some(&mut work));
                    return self.dispatch_verify(id, generation, progress, open, move || {
                        Ok(step_verify_work(work))
                    });
                }
                self.fold_verify_files(Some(&mut work));
            }
            let Some(entry) = self.inbox.state.torrents.torrents.get(&id) else {
                return Ok(());
            };
            let spec = match layout_spec(entry) {
                Ok(spec) => spec,
                Err(error) => {
                    let now = self.inbox.seams.clock.now_unix();
                    self.fail_torrent_io(id, IoFault::Layout, &error.to_string(), now);
                    continue;
                }
            };
            let (profile, t) = (self.inbox.config.profile, &entry.torrent);
            let blocks = t.blocks;
            let fcount = t.file_pieces.as_ref().map_or(0, |m| m.file_count());
            let wanted: Vec<bool> = (0..fcount).map(|f| file_wanted(entry, f)).collect();
            let meta = t.metainfo.as_ref();
            let hashes = meta.map_or_else(Vec::new, |m| m.pieces.clone());
            let preserved = self.preserved_unmounted_hash(id).is_some();
            let has_pad = spec.paths.iter().any(|p| is_pad_path(p));
            let started = self.dispatch_verify(id, generation, 0.0, 0, move || {
                let (root_path, layout, any_found) = open_layout_checked(spec, profile)?;
                if !any_found && (preserved || !has_pad) {
                    return Ok((None, VerifyStep::Finished, Some(false), Some(root_path), 0));
                }
                let target = VerifyTarget {
                    torrent_id: id,
                    verify_gen: generation,
                    root: layout.root,
                    profile,
                    file_paths: layout.paths,
                    blocks,
                    file_pieces: layout.file_pieces,
                    piece_hashes: hashes,
                };
                let skip_physical = !any_found;
                let w = |i: usize| wanted.get(i).copied().unwrap_or(false);
                let bad = target.missing_wanted_empty_pieces_checked(skip_physical, w);
                let work = Box::new(VerifyWork {
                    target,
                    cursor: VerifyCursor::with_bad_pieces(bad).with_skip_physical(skip_physical),
                    files: OpenFiles::new(),
                    buf: vec![0; VERIFY_SPAN_SIZE],
                    root_path,
                });
                let (work, step, _, root, hashed) = step_verify_work(work);
                Ok((work, step, Some(any_found), root, hashed))
            });
            // One enqueue per verification generation, not per slice.
            if started.is_ok() {
                self.tel().verify_enqueued = self.tel().verify_enqueued.saturating_add(1);
            }
            return started;
        }
    }
    pub(super) fn preserved_unmounted_hash(&self, id: TorrentId) -> Option<tr_codec::InfoHash> {
        let e = self.inbox.state.torrents.torrents.get(&id)?;
        let h = e.torrent.info_hash;
        let has_data =
            e.torrent.checked_pieces.count() > 0 || e.torrent.completed_blocks.count() > 0;
        (has_data
            && self.inbox.state.preserve_resume.contains(&h)
            && !self.inbox.state.unreadable_resume.contains(&h))
        .then_some(h)
    }
    /// Stops a torrent on an I/O fault, drops peers/layout, and notifies trackers.
    pub(in crate::session) fn fail_torrent_io(
        &mut self,
        id: TorrentId,
        fault: IoFault,
        detail: &str,
        now: i64,
    ) {
        self.count_fault(fault);
        self.stop_faulted_torrent(id, now, |entry| {
            record_io_fault(entry, fault, detail, now);
        });
    }
    pub(in crate::session) fn stop_faulted_torrent(
        &mut self,
        id: TorrentId,
        now: i64,
        record: impl FnOnce(&mut TorrentEntry),
    ) {
        let info = self.inbox.state.torrents.torrents.get(&id).map(|e| {
            (
                e.torrent.info_hash,
                e.torrent.state == TorrentState::Running,
            )
        });
        let _ = self.inbox.state.torrents.stop(id, now, false);
        if let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id) {
            record(entry);
            entry.flags.mark_dirty(&mut entry.torrent);
            entry.torrent.mark_changed(now);
        }
        self.clear_layout_state(id);
        self.network.layout_queue.remove(id);
        self.network.local.layout_pending.remove(&id);
        self.work.close_torrent_files(id);
        self.work.retry_moves.remove(&id);
        self.network.dial.want_plans.remove(&id);
        self.cancel_paused_verify(id);
        for peer in self.network.book.torrent_peers(id).to_vec() {
            self.disconnect_with(
                peer,
                crate::stats::telemetry::DisconnectReason::StopOrShutdown,
            );
        }
        if let Some((hash, was_running)) = info {
            let ann = &mut self.network.discovery.announcer;
            if was_running || ann.is_running(hash) {
                ann.queue_event(hash, AnnounceEvent::Stopped, now);
            }
        }
        self.sync_swarm_state(id);
        self.touch_view();
    }
}

pub(super) fn step_verify_work(mut work: Box<VerifyWork>) -> VerifyOut {
    let w = &mut *work;
    let step = w.cursor.step_span(&w.target, &mut w.files, &mut w.buf);
    let root = Some(w.root_path.clone());
    let hashed = w.cursor.take_hashed_bytes();
    (Some(work), step, None, root, hashed)
}

#[cfg(test)]
#[path = "actor_verify_start_tests.rs"]
mod tests;
