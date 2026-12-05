//! Completion of batched peer-wire disk jobs.

use crate::discovery::announcer::AnnounceEvent;
use crate::disk::cache::{BLOCK_SIZE, POOL_CEILING_BYTES};
use crate::error::EngineError;
use crate::session::cmd_torrent::CompleteMove;
use crate::session::io_faults::{IoFault, record_io_fault};
use crate::session::on_io::run_done_hook;
use crate::session::scripts::CheckedPiece;
use crate::torrent::TorrentId;
use crate::torrent::completion::{
    Completeness, CompletionAction, CompletionCheck, completeness, recheck_completeness,
};
use crate::torrent::state::{TorrentEntry, apply_file_stamps, record_file_stamp};
use crate::torrent::storage_loc::{file_subpath, file_wanted};
use std::path::{Path, PathBuf};

use super::{SessionActor, WireDiskDone};
const POOL_HEADROOM_BYTES: usize = 4 * 1024 * 1024;

impl SessionActor {
    /// Pool bytes the wire may hold: the configured cache plus headroom for in-flight blocks.
    pub(in crate::session) fn wire_pool_ceiling(&self) -> usize {
        let blocks = self.inbox.state.cache.max_blocks();
        blocks
            .saturating_mul(BLOCK_SIZE)
            .saturating_add(POOL_HEADROOM_BYTES)
            .min(POOL_CEILING_BYTES - POOL_HEADROOM_BYTES)
    }

    pub(in crate::session) fn finish_wire_disk(&mut self, done: WireDiskDone) {
        self.work.wire_disk_active = self.work.wire_disk_active.saturating_sub(1);
        if self.work.disk_workers.is_empty() {
            self.work.disk_workers.push(done.worker);
        }
        for item in done.results {
            let (id, writes) = (item.id, item.writes);
            self.work.torrent_jobs.remove(&id);
            let pieces = match item.pieces {
                Ok(pieces) => pieces,
                Err(error) => {
                    self.fail_wire_disk(id, writes, IoFault::Write, &error);
                    continue;
                }
            };
            for (_, d) in writes {
                self.inbox.state.blocks.reclaim(d);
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
                        for (f, stamp) in item.file_stamps {
                            record_file_stamp(entry, f, stamp);
                        }
                        move_fault = Some(err);
                    }
                    None => {
                        for (f, stamp) in item.file_stamps {
                            record_file_stamp(entry, f, stamp);
                        }
                    }
                }
            }
            self.commit_pieces(id, pieces, move_fault.is_none());
            if let Some(err) = move_fault {
                self.work.retry_moves.remove(&id);
                if let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id) {
                    record_io_fault(entry, IoFault::Write, &err.to_string(), now);
                    entry.flags.mark_dirty(&mut entry.torrent);
                }
                self.touch_view();
            } else if relocated {
                self.prepare_layout(id);
                self.touch_view();
            }
        }
        if !self.work.closing {
            let stalled = !self.work.pending_pieces.is_empty() && self.work.disk_flush.is_none();
            self.flush_wire_disk_if_needed(stalled);
            if self.work.pool_throttled
                && self.inbox.state.blocks.used_bytes() < self.wire_pool_ceiling()
            {
                self.work.pool_throttled = false;
                self.refill_idle_peers();
            }
        }
    }

    fn commit_pieces(&mut self, id: TorrentId, pieces: Vec<CheckedPiece>, hook: bool) {
        let before = self.inbox.state.torrents.torrents.get(&id);
        let before = before.map(verified_completeness);
        let any = !pieces.is_empty();
        pieces.into_iter().for_each(|p| self.commit_piece(p));
        let after = self.inbox.state.torrents.torrents.get(&id);
        let after = after.map(verified_completeness);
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
        let Some(map) = entry.torrent.file_pieces.as_ref() else {
            return Ok(None);
        };
        if !will_be_complete(entry, pieces) {
            return Ok(None);
        }
        let paths = (0..map.file_count())
            .filter_map(|i| file_subpath(entry, i).map(PathBuf::from))
            .collect();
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
        let dl = downloaded_override.or(r.downloaded).unwrap_or(0);
        let dir = r.incomplete_dir.as_deref().or(r.download_dir.as_deref());
        let dir = dir.unwrap_or_default().to_owned();
        let had_done = r.done_date.is_some();
        let check = CompletionCheck {
            previous,
            verify_when_complete: false,
            just_verified: true,
            downloaded_this_session: dl,
            current_dir: Path::new(&dir),
            now,
        };
        let (hash, mut move_to, mut run_hook) = (entry.torrent.info_hash, None, false);
        let ok = allow_done_hook && entry.flags.local_error.is_none();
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
                CompletionAction::AnnounceCompleted => self
                    .network
                    .discovery
                    .announcer
                    .queue_event(hash, AnnounceEvent::Completed, now),
                CompletionAction::RunDoneHook if ok && !had_done => run_hook = true,
                CompletionAction::MoveTo(dest) if ok => move_to = Some(dest),
                _ => {}
            }
        }
        if let Some(dest) = move_to {
            if !self.finish_completion_move(id, hash, dest, run_hook)
                && !had_done
                && let Some(e) = self.inbox.state.torrents.torrents.get_mut(&id)
            {
                e.resume.done_date = None;
            }
        } else if run_hook
            && let (Some(dns), Some(e)) = (
                self.work.dns.as_mut(),
                self.inbox.state.torrents.torrents.get(&id),
            )
        {
            let (cfg, seams) = (&self.inbox.config, &self.inbox.seams);
            let _ = run_done_hook(dns, cfg, seams, e, Path::new(&dir));
        }
        self.touch_view();
    }

    /// A failed flush drops its blocks, stops the torrent and keeps resume data truthful.
    pub(in crate::session) fn fail_wire_disk(
        &mut self,
        id: TorrentId,
        writes: Vec<(u32, bytes::Bytes)>,
        fault: IoFault,
        error: &EngineError,
    ) {
        let now = self.inbox.seams.clock.now_unix();
        self.work.pending_pieces.remove(&id);
        let state = &mut self.inbox.state;
        let mut lost: Vec<u32> = writes.iter().map(|(block, _)| *block).collect();
        for (_, data) in writes {
            state.blocks.reclaim(data);
        }
        for (block, data) in state.cache.take_torrent_blocks(id.0) {
            lost.push(block);
            state.blocks.reclaim(data);
        }
        if let Some(entry) = state.torrents.torrents.get_mut(&id) {
            for block in lost {
                entry.torrent.completed_blocks.set(block as usize, false);
            }
            record_io_fault(entry, fault, &error.to_string(), now);
            entry.flags.mark_dirty(&mut entry.torrent);
            entry.torrent.mark_changed(now);
        }
        self.work.close_torrent_files(id);
        self.touch_view();
    }

    fn refill_idle_peers(&mut self) {
        let low = (1024 / self.network.peers_by_id.len().max(1)).clamp(6, 16) / 2;
        let (opts, now, book) = (self.wire_options(), self.now_utp(), &self.network.book);
        let mut idle = Vec::new();
        for (&p, &t) in &self.network.peers_by_id {
            if book
                .get(p)
                .is_some_and(|a| !a.wire.remote_choking && a.pieces.pending() <= low)
            {
                idle.push((p, t));
            }
        }
        idle.into_iter()
            .for_each(|(p, t)| self.refill_peer(p, t, opts, now));
    }
}

pub(in crate::session) fn verified_completeness(entry: &TorrentEntry) -> Completeness {
    let t = &entry.torrent;
    let Some(map) = &t.file_pieces else {
        return Completeness::Leech;
    };
    if t.blocks.piece_count() == 0 || t.checked_pieces.has_all() {
        return Completeness::Seed;
    }
    for f in (0..map.file_count()).filter(|&f| file_wanted(entry, f)) {
        if map.byte_span_for_file(f).is_some_and(|s| s.begin < s.end)
            && let Some(s) = map.piece_span_for_file(f)
            && !(s.begin..s.end).all(|p| t.checked_pieces.test(p as usize))
        {
            return Completeness::Leech;
        }
    }
    Completeness::PartialSeed
}
fn will_be_complete(entry: &TorrentEntry, pieces: &[u32]) -> bool {
    let Some(map) = entry.torrent.file_pieces.as_ref() else {
        return false;
    };
    let (t, count) = (&entry.torrent, entry.torrent.blocks.piece_count() as usize);
    if entry.resume.dnd.is_empty() {
        if pieces.len() < count.saturating_sub(t.checked_pieces.count()) {
            return false;
        }
    } else if completeness(entry) == Completeness::Leech {
        return false;
    }
    (0..map.file_count())
        .filter(|&f| {
            file_wanted(entry, f) && map.byte_span_for_file(f).is_some_and(|s| s.begin < s.end)
        })
        .all(|f| {
            map.piece_span_for_file(f).is_none_or(|s| {
                (s.begin..s.end).all(|p| t.checked_pieces.test(p as usize) || pieces.contains(&p))
            })
        })
}
