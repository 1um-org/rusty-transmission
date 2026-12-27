//! Disk payload preparation and upload completion.

use std::{path::PathBuf, time::Duration};

use tokio::time::Instant;
use tr_codec::InfoHash;

use crate::disk::DiskJobKind;
use crate::error::EngineError;
use crate::session::cmd_torrent::{DiskWorker, WireDiskItem, WireDiskJob};
use crate::session::io_faults::IoFault;
use crate::session::on_io::layout_spec_with;
use crate::session::scripts::PieceCheck;
use crate::session::timers::apply_webseed_blocks;
use crate::session::{mediators::WebseedTask, settings};
use crate::torrent::{TorrentId, TorrentState};

use super::{Completion, SessionActor, WORK_CAPACITY};

#[path = "actor_transfer_done.rs"]
pub(super) mod done;
#[path = "actor_upload.rs"]
mod upload;

const MAX_WIRE_DISK_JOBS: usize = 1;
const WIRE_BATCH_PIECES: usize = 16;

pub(in crate::session) struct WireDiskDone {
    results: Vec<(WireDiskItem, Vec<u32>)>,
    worker: DiskWorker,
    pub(super) open_at_checkout: u64,
}

#[path = "actor_transfer_reply.rs"]
mod reply;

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
                self.work.disk_flush = Some(Instant::now() + Duration::from_millis(50));
            }
        }
        self.flush_wire_disk_if_needed(false);
        Ok(())
    }
    pub(super) fn sync_closed_layout_gens(&mut self) {
        while let Some(id) = self.work.layout_invalidated.pop_first() {
            if self.network.layouts.contains_key(&id) {
                self.bump_layout_gen(id);
            } else {
                self.network.layout_gen.remove(&id);
            }
        }
    }
    pub(super) fn rearm_disk_flush(&mut self) {
        let active = self.inbox.state.torrents.verify.active();
        let verify_cached =
            active.is_some_and(|(v, _)| self.inbox.state.cache.has_torrent_blocks(v.0));
        let work = &self.work;
        let waiting = work
            .pending_pieces
            .keys()
            .any(|id| !work.pending_move_torrents.contains(id));
        if (waiting || verify_cached) && self.work.disk_flush.is_none() {
            self.work.disk_flush = Some(Instant::now() + Duration::from_millis(50));
        }
    }
    #[expect(
        clippy::too_many_lines,
        reason = "wire disk flushing coordinates one ordered persistence pass"
    )]
    pub(super) fn flush_wire_disk_if_needed(&mut self, force: bool) {
        if self.work.closing {
            return;
        }
        if self.work.wire_disk_active >= MAX_WIRE_DISK_JOBS {
            return self.rearm_disk_flush();
        }
        let cache_full = self.inbox.state.cache.needs_trim(&self.inbox.state.blocks);
        let (pending, moving) = (&self.work.pending_pieces, &self.work.pending_move_torrents);
        let pending = pending.iter().filter(|(id, _)| !moving.contains(id));
        let pending_n: usize = pending.map(|(_, pieces)| pieces.len()).sum();
        let active = self.inbox.state.torrents.verify.active().map(|(v, _)| v);
        let verify_flush = active
            .filter(|v| !self.work.slot_taken(v) && self.inbox.state.cache.has_torrent_blocks(v.0));
        if !(cache_full
            || pending_n >= WIRE_BATCH_PIECES
            || (force && pending_n > 0)
            || verify_flush.is_some())
        {
            return;
        }
        let Ok(handle) = self.work.reserve_handle() else {
            return self.rearm_disk_flush();
        };
        if !self.work.disk.has_capacity() {
            return self.rearm_disk_flush();
        }
        self.sync_closed_layout_gens();
        let mut worker = self.work.disk_workers.pop().unwrap_or_else(DiskWorker::new);
        worker.sync_fd_epoch(self.work.fd_epoch);
        let raw = &self.inbox.config.raw_settings;
        let rename = settings::flag(raw, "rename_partial_files", true);
        let profile = self.inbox.config.profile;
        let mut items = Vec::new();
        let mut pending = Vec::new();
        let work = &self.work;
        let keys = work.pending_pieces.keys().copied();
        let mut ready: Vec<_> = keys.filter(|id| !work.slot_taken(id)).collect();
        if let Some(vid) = verify_flush
            && !ready.contains(&vid)
        {
            ready.push(vid);
        }
        for id in ready {
            let entry = self.inbox.state.torrents.torrents.get(&id);
            if entry.is_some_and(|e| matches!(e.torrent.state, TorrentState::Relocating(_))) {
                continue;
            }
            let pieces = self.work.pending_pieces.remove(&id).unwrap_or_default();
            // A failed delete clears the progress, so there is nothing left to check.
            if entry.is_none_or(|e| e.flags.is_deleting || e.torrent.completed_blocks.has_none()) {
                continue;
            }
            let layout_gen = self.ensure_layout_gen(id).unwrap_or(0);
            let Some(entry) = self.inbox.state.torrents.torrents.get(&id) else {
                continue;
            };
            let layout = worker
                .take_layout(id, layout_gen)
                .or_else(|| self.network.layouts.get(&id).cloned());
            let spec = (layout.is_none())
                .then(|| layout_spec_with(entry, &self.inbox.config.raw_settings))
                .transpose();
            let complete_move = if !pieces.is_empty() {
                self.prepare_complete_move(entry, &pieces)
            } else {
                Ok(None)
            };
            let check = (!pieces.is_empty())
                .then(|| PieceCheck::new(entry, pieces.clone(), rename))
                .transpose();
            let (spec, check, complete_move) = match (spec, check, complete_move) {
                (Ok(s), Ok(c), Ok(m)) => (s, self.work.piece_blame.compare(id, c), m),
                (Err(err), _, _) | (_, Err(err), _) | (_, _, Err(err)) => {
                    worker.close_torrent(id.0);
                    self.fail_wire_disk(id, Vec::new(), pieces, IoFault::Layout, &err);
                    continue;
                }
            };
            let writes = self.inbox.state.cache.take_torrent_blocks(id.0);
            if !writes.is_empty() || check.is_some() {
                self.work.torrent_jobs.insert(id);
                pending.push((id, writes.clone(), pieces));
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
        let full = self.inbox.state.cache.needs_trim(&self.inbox.state.blocks);
        while self.inbox.state.cache.needs_trim(&self.inbox.state.blocks)
            || (full
                && self.inbox.state.cache.cached_blocks() > self.inbox.state.cache.max_blocks() / 2)
        {
            let work = &self.work;
            let cache = &mut self.inbox.state.cache;
            let Some((tid, writes)) = cache.take_evictable(|t| work.slot_taken(&TorrentId(t)))
            else {
                break;
            };
            let id = TorrentId(tid);
            let layout_gen = self.ensure_layout_gen(id).unwrap_or(0);
            let layout = worker
                .take_layout(id, layout_gen)
                .or_else(|| self.network.layouts.get(&id).cloned());
            let entry = self.inbox.state.torrents.torrents.get(&id);
            let blocks = entry.map(|e| e.torrent.blocks);
            let spec = match (layout.is_some(), entry) {
                (true, _) => Ok(None),
                (false, Some(entry)) => {
                    layout_spec_with(entry, &self.inbox.config.raw_settings).map(Some)
                }
                (false, None) => Err(super::busy("torrent missing")),
            };
            match spec {
                Ok(spec) => {
                    self.work.torrent_jobs.insert(id);
                    pending.push((id, writes.clone(), Vec::new()));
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
                Err(error) => {
                    worker.close_torrent(id.0);
                    self.fail_wire_disk(id, writes, Vec::new(), IoFault::Layout, &error);
                }
            }
        }
        worker.sync_fd_epoch(self.work.fd_epoch);
        self.work.disk_flush = None;
        self.rearm_disk_flush();
        if items.is_empty() {
            self.note_checkin(0, Some(worker.files_mut()));
            if self.work.disk_workers.is_empty() {
                self.work.disk_workers.push(worker);
            }
            return;
        }
        let open_at_checkout = self.note_checkout(worker.files_mut());
        // Keep shared block handles until the reply arrives. Release panics abort the process.
        let (tx, finished) = std::sync::mpsc::channel();
        let run = move || WireDiskJob::run_batch(items, worker, tx);
        self.work.wire_disk_active += 1;
        let reply = self.work.disk.try_submit(DiskJobKind::DurableWrite, run);
        self.work.spawn_reserved(&handle, async move {
            let done = WireDiskDone::receive(reply, finished, pending, open_at_checkout).await;
            Completion::WireDisk(Box::new(done))
        });
    }
    pub(super) fn finish_webseed(&mut self, task: WebseedTask, res: Result<Vec<u8>, EngineError>) {
        let now = i64::try_from(self.now_utp()).unwrap_or(i64::MAX);
        let t = (self.wire_options(), now);
        let has = self.network.layouts.contains_key(&task.torrent);
        let net = (&mut self.network.manager, &mut self.inbox.state, has);
        let (ws, book) = (&mut self.work.webseeds, &mut self.network.book);
        let out = apply_webseed_blocks(task, res, ws, &mut self.work.piece_blame, book, net, t);
        if let Some((id, p)) = out {
            self.network.dial.want_plans.remove(&id);
            let _ = self.stage_pieces(id, p);
            self.touch_view();
        }
    }
    pub(super) fn finish_completion_move(
        &mut self,
        id: TorrentId,
        hash: InfoHash,
        source: Option<PathBuf>,
        dest: PathBuf,
        run_hook: bool,
    ) -> bool {
        let (cfg, seams) = (&self.inbox.config, &self.inbox.seams);
        let entry = self.inbox.state.torrents.torrents.get(&id);
        let inc = entry.and_then(|e| e.resume.incomplete_dir.as_deref());
        let src = source.or_else(|| inc.filter(|s| !s.is_empty()).map(PathBuf::from));
        let hook = run_hook
            .then_some(entry)
            .flatten()
            .and_then(|e| super::actor_reload::prepare_done_hook(cfg, seams, e, &dest));
        if hook.is_some() && self.work.pending + 1 >= WORK_CAPACITY {
            self.finish_move_defer(id, run_hook, true);
            return false;
        }
        let Ok(rx) = self
            .start_completion_move(hash, src, dest)
            .map_err(|busy| self.finish_move_defer(id, run_hook, busy))
        else {
            return false;
        };
        self.work.retry_moves.remove(&id);
        if let Some(hook) = hook {
            let dns = self.network.dns.clone();
            let _ = self.work.spawn(async move {
                let ok = match rx {
                    Some(rx) => matches!(rx.await, Ok(Ok(_))),
                    None => true,
                };
                let out = if ok && let Ok(done) = crate::spawner::submit_dns(&dns, hook) {
                    done.await.unwrap_or_default()
                } else {
                    Default::default()
                };
                Completion::Hook(out)
            });
        }
        true
    }
}
