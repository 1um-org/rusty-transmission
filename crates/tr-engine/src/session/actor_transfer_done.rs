//! Completion of batched peer-wire disk jobs.

use crate::disk::cache::{BLOCK_SIZE, POOL_CEILING_BYTES};
use crate::error::EngineError;
use crate::session::io_faults::{IoFault, record_io_fault};
use crate::session::scripts::CheckedPiece;
use crate::torrent::TorrentId;
use crate::torrent::completion::{
    CompletionAction, CompletionCheck, completeness, recheck_completeness,
};

use super::{SessionActor, WireDiskDone};

const POOL_HEADROOM_BYTES: usize = 4 * 1024 * 1024;

impl SessionActor {
    /// Pool bytes the wire may hold: the configured cache plus headroom for in-flight blocks.
    pub(in crate::session) fn wire_pool_ceiling(&self) -> usize {
        let cache = &self.inbox.state.cache;
        cache
            .max_blocks()
            .saturating_mul(BLOCK_SIZE)
            .saturating_add(POOL_HEADROOM_BYTES)
            .min(POOL_CEILING_BYTES)
    }

    pub(in crate::session) fn finish_wire_disk(&mut self, done: WireDiskDone) {
        self.work.wire_disk_active = self.work.wire_disk_active.saturating_sub(1);
        if self.work.disk_workers.is_empty() {
            self.work.disk_workers.push(done.worker);
        }
        for (id, writes, result) in done.results {
            self.work.torrent_jobs.remove(&id);
            match result {
                Ok(pieces) => {
                    for (_, d) in writes {
                        self.inbox.state.blocks.reclaim(d);
                    }
                    self.commit_pieces(id, pieces);
                }
                Err(error) => self.fail_wire_disk(id, writes, IoFault::Write, &error),
            }
        }
        if !self.work.closing {
            self.flush_wire_disk_if_needed(false);
            if self.work.pool_throttled
                && self.inbox.state.blocks.used_bytes() < self.wire_pool_ceiling()
            {
                self.work.pool_throttled = false;
                self.refill_idle_peers();
            }
        }
    }

    fn commit_pieces(&mut self, id: TorrentId, pieces: Vec<CheckedPiece>) {
        let torrents = &self.inbox.state.torrents.torrents;
        let before = torrents.get(&id).map(completeness);
        let any = !pieces.is_empty();
        pieces.into_iter().for_each(|p| self.commit_piece(p));
        if any && let Some(previous) = before {
            self.recheck_after_commit(id, previous);
        }
    }

    fn recheck_after_commit(
        &mut self,
        id: TorrentId,
        previous: crate::torrent::completion::Completeness,
    ) {
        let now = self.inbox.seams.clock.now_unix();
        let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id) else {
            return;
        };
        let dir = entry.resume.download_dir.clone().unwrap_or_default();
        let check = CompletionCheck {
            previous,
            verify_when_complete: false,
            just_verified: true,
            downloaded_this_session: entry.resume.downloaded.unwrap_or_default(),
            current_dir: std::path::Path::new(&dir),
            now,
        };
        let hash = entry.torrent.info_hash;
        let actions = recheck_completeness(entry, check);
        for action in actions {
            match action {
                CompletionAction::CloseFiles => self.work.close_torrent_files(id),
                CompletionAction::AnnounceCompleted => {
                    let event = crate::discovery::announcer::AnnounceEvent::Completed;
                    self.network
                        .discovery
                        .announcer
                        .queue_event(hash, event, now);
                }
                _ => {}
            }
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
        let opts = self.wire_options();
        let now = self.inbox.seams.clock.now_millis().max(0) as u64;
        let book = &self.network.book;
        let idle: Vec<_> = self
            .network
            .peers_by_id
            .iter()
            .filter(|&(&p, _)| {
                book.get(p)
                    .is_some_and(|a| !a.wire.remote_choking && a.pieces.pending() <= low)
            })
            .map(|(&p, &t)| (p, t))
            .collect();
        for (p, t) in idle {
            self.refill_peer(p, t, opts, now);
        }
    }
}
