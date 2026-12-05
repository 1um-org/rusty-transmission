//! Disk payload preparation and upload completion.

use std::time::Duration;

use tokio::time::Instant;

use crate::disk::DiskJobKind;
use crate::error::EngineError;
use crate::session::cmd_torrent::{DiskWorker, WireDiskItem, WireDiskJob};
use crate::session::scripts::PieceCheck;
use crate::session::{mediators::WebseedTask, settings};
use crate::torrent::{TorrentId, TorrentState};

use super::actor_verify::layout_spec;
use super::{Completion, SessionActor, WORK_CAPACITY};
use crate::session::io_faults::IoFault;

#[path = "actor_transfer_done.rs"]
mod done;
#[path = "actor_upload.rs"]
mod upload;

const MAX_WIRE_DISK_JOBS: usize = 1;
const WIRE_BATCH_PIECES: usize = 16;

pub(in crate::session) struct WireDiskDone {
    results: Vec<WireDiskItem>,
    worker: DiskWorker,
}

impl SessionActor {
    pub(super) fn stage_pieces(
        &mut self,
        id: TorrentId,
        pieces: Vec<u32>,
    ) -> Result<(), EngineError> {
        if !pieces.is_empty() {
            let q = self.work.pending_pieces.entry(id).or_default();
            for piece in pieces {
                if !q.contains(&piece) {
                    q.push(piece);
                }
            }
            if self.work.disk_flush.is_none() {
                self.work.disk_flush = Some(Instant::now() + Duration::from_millis(25));
            }
        }
        self.flush_wire_disk_if_needed(false);
        Ok(())
    }

    pub(super) fn rearm_disk_flush(&mut self) {
        let verify_cached = self
            .inbox
            .state
            .torrents
            .verify
            .active()
            .is_some_and(|(vid, _)| self.inbox.state.cache.has_torrent_blocks(vid.0));
        if (!self.work.pending_pieces.is_empty() || verify_cached)
            && self.work.disk_flush.is_none()
        {
            self.work.disk_flush = Some(Instant::now() + Duration::from_millis(25));
        }
    }

    pub(super) fn flush_wire_disk_if_needed(&mut self, force: bool) {
        if self.work.closing {
            return;
        }
        if self.work.wire_disk_active >= MAX_WIRE_DISK_JOBS {
            return self.rearm_disk_flush();
        }
        let cache_full = self.inbox.state.cache.needs_trim(&self.inbox.state.blocks);
        let pending_n: usize = self.work.pending_pieces.values().map(Vec::len).sum();
        let verify_flush = self
            .inbox
            .state
            .torrents
            .verify
            .active()
            .map(|(vid, _)| vid)
            .filter(|vid| {
                !self.work.torrent_jobs.contains(vid)
                    && self.inbox.state.cache.has_torrent_blocks(vid.0)
            });
        if !(cache_full
            || pending_n >= WIRE_BATCH_PIECES
            || (force && pending_n > 0)
            || verify_flush.is_some())
        {
            return;
        }
        if self.work.reserve().is_err() || !self.work.disk.has_capacity() {
            return self.rearm_disk_flush();
        }
        self.sync_closed_layout_gens();
        let mut worker = self.work.disk_workers.pop().unwrap_or_else(DiskWorker::new);
        worker.sync_fd_epoch(self.work.fd_epoch);
        let rename = settings::flag(
            &self.inbox.config.raw_settings,
            "rename_partial_files",
            true,
        );
        let profile = self.inbox.config.profile;
        let mut items = Vec::new();
        let mut ready: Vec<_> = self
            .work
            .pending_pieces
            .keys()
            .copied()
            .filter(|id| !self.work.torrent_jobs.contains(id))
            .collect();
        if let Some(vid) = verify_flush
            && !ready.contains(&vid)
        {
            ready.push(vid);
        }
        for id in ready {
            let pieces = self.work.pending_pieces.remove(&id).unwrap_or_default();
            let torrents = &self.inbox.state.torrents.torrents;
            let Some(entry) = torrents.get(&id).filter(|e| {
                !e.flags.is_deleting && !matches!(e.torrent.state, TorrentState::Relocating(_))
            }) else {
                continue;
            };
            let layout_gen = self.network.layout_gen.get(&id).copied().unwrap_or(0);
            let hit = worker.has_layout(id, layout_gen);
            let layout = if hit { None } else { self.network.layouts.get(&id).cloned() };
            let spec = (!hit && layout.is_none()).then(|| layout_spec(entry)).transpose();
            let complete_move = if !pieces.is_empty() {
                self.prepare_complete_move(entry, &pieces)
            } else {
                Ok(None)
            };
            let saved = pieces.clone();
            let check = (!pieces.is_empty())
                .then(|| PieceCheck::new(entry, pieces, rename))
                .transpose();
            let (Ok(spec), Ok(check), Ok(complete_move)) = (spec, check, complete_move) else {
                if !saved.is_empty() {
                    self.work.pending_pieces.insert(id, saved);
                }
                continue;
            };
            {
                let writes = self.inbox.state.cache.take_torrent_blocks(id.0);
                if !writes.is_empty() || check.is_some() {
                    self.work.torrent_jobs.insert(id);
                    items.push(WireDiskJob {
                        id,
                        layout,
                        layout_gen,
                        spec,
                        check,
                        blocks: Some(entry.torrent.blocks),
                        writes,
                        profile,
                        complete_move,
                    });
                }
            }
        }
        let full = self.inbox.state.cache.needs_trim(&self.inbox.state.blocks);
        while self.inbox.state.cache.needs_trim(&self.inbox.state.blocks)
            || (full
                && self.inbox.state.cache.cached_blocks() > self.inbox.state.cache.max_blocks() / 2)
        {
            let jobs = &self.work.torrent_jobs;
            let cache = &mut self.inbox.state.cache;
            let Some((tid, writes)) = cache.take_evictable(|t| jobs.contains(&TorrentId(t))) else {
                break;
            };
            let id = TorrentId(tid);
            let layout_gen = self.network.layout_gen.get(&id).copied().unwrap_or(0);
            let hit = worker.has_layout(id, layout_gen);
            let layout = if hit { None } else { self.network.layouts.get(&id).cloned() };
            let entry = self.inbox.state.torrents.torrents.get(&id);
            let blocks = entry.map(|e| e.torrent.blocks);
            let spec = match (hit || layout.is_some(), entry) {
                (true, _) => Ok(None),
                (false, Some(entry)) => layout_spec(entry).map(Some),
                (false, None) => Err(super::busy("torrent missing")),
            };
            match spec {
                Ok(spec) => {
                    self.work.torrent_jobs.insert(id);
                    items.push(WireDiskJob {
                        id,
                        layout,
                        layout_gen,
                        spec,
                        check: None,
                        blocks,
                        writes,
                        profile,
                        complete_move: None,
                    });
                }
                Err(error) => self.fail_wire_disk(id, writes, IoFault::Layout, &error),
            }
        }
        self.work.disk_flush = None;
        self.rearm_disk_flush();
        if items.is_empty() {
            if self.work.disk_workers.is_empty() {
                self.work.disk_workers.push(worker);
            }
            return;
        }
        let run = move || WireDiskJob::run_batch(items, worker);
        let Ok(tx) = self.work.disk.try_submit(DiskJobKind::DurableWrite, run) else {
            return;
        };
        self.work.wire_disk_active += 1;
        let _ = self.work.spawn(async move {
            let (results, worker) = tx.await.unwrap_or_else(|_| (Vec::new(), DiskWorker::new()));
            Completion::WireDisk(Box::new(WireDiskDone { results, worker }))
        });
    }

    pub(super) fn finish_webseed(&mut self, task: WebseedTask, res: Result<Vec<u8>, EngineError>) {
        let t = (
            self.wire_options(),
            i64::try_from(self.now_utp()).unwrap_or(i64::MAX),
        );
        let has = self.network.layouts.contains_key(&task.torrent);
        let net = (&mut self.network.manager, &mut self.inbox.state, has);
        let apply = crate::session::timers::apply_webseed_blocks;
        if let Some((id, p)) = apply(
            task,
            res,
            &mut self.work.webseeds,
            &mut self.network.book,
            net,
            t,
        ) {
            let _ = self.stage_pieces(id, p);
            self.touch_view();
        }
    }
}
