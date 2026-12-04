//! Disk payload preparation and upload completion.

use std::time::Duration;

use crate::peer::wire::outbound::PEER_UPLOAD_CAP;
use bytes::Bytes;
use tokio::time::Instant;

use crate::disk::DiskJobKind;
use crate::disk::cache::{BlockStorage, TorrentDiskIo, TorrentFileLayout};
use crate::disk::open_files::OpenFiles;
use crate::error::EngineError;
use crate::session::cmd_torrent::{DiskWorker, WireDiskItem, WireDiskJob};
use crate::session::scripts::PieceCheck;
use crate::session::{mediators::WebseedTask, settings};
use crate::torrent::TorrentId;

use super::actor_verify::{layout_spec, open_layout};
use super::{Completion, SessionActor, accepts_wire};
use crate::session::io_faults::IoFault;

#[path = "actor_transfer_done.rs"]
mod done;

const MAX_WIRE_DISK_JOBS: usize = 1;
const WIRE_BATCH_PIECES: usize = 16;

impl SessionActor {
    pub(super) fn pump_uploads(&mut self) {
        let mut deferred = Vec::new();
        while !self.work.closing && self.work.pending + 8 < super::WORK_CAPACITY {
            let Some((peer, torrent, req)) = self.work.upload_queue.pop_front() else {
                break;
            };
            let ok = self.network.peers_by_id.get(&peer) == Some(&torrent)
                && self
                    .network
                    .book
                    .get(peer)
                    .is_some_and(|a| a.uploads.contains(&req));
            if !ok {
                continue;
            }
            let frame_len = 13 + req.length as usize;
            let peer_used = (self.network.book.peer_upload_backlog(peer))
                .saturating_add(self.work.upload_inflight_for(peer));
            let global_avail = (self.network.book.upload_credit_available())
                .saturating_sub(self.work.upload_inflight_total());
            if peer_used.saturating_add(frame_len) > PEER_UPLOAD_CAP || global_avail < frame_len {
                deferred.push((peer, torrent, req));
                continue;
            }
            let Some(entry) = self.inbox.state.torrents.torrents.get(&torrent) else {
                continue;
            };
            let Ok(spec) = layout_spec(entry) else {
                continue;
            };
            let profile = self.inbox.config.profile;
            let offset =
                entry.torrent.blocks.byte_span_for_piece(req.piece).begin + u64::from(req.offset);
            let submitted = self.work.disk(
                DiskJobKind::Read,
                move || -> Result<Bytes, EngineError> {
                    let l = open_layout(spec, profile)?;
                    let mut files = OpenFiles::new();
                    let resolve = |_| {
                        Some(TorrentFileLayout {
                            root: &l.root,
                            file_pieces: &l.file_pieces,
                            paths: &l.paths,
                            preallocation: l.preallocation,
                            profile,
                        })
                    };
                    let mut buf = vec![0; req.length as usize];
                    TorrentDiskIo {
                        open_files: &mut files,
                        resolve,
                    }
                    .read_torrent_bytes(torrent.0, offset, &mut buf)?;
                    Ok(Bytes::from(buf))
                },
                move |r| Completion::Upload(peer, req, r.and_then(std::convert::identity)),
            );
            if submitted.is_err() {
                self.work.upload_queue.push_front((peer, torrent, req));
                break;
            }
            self.work.add_upload_inflight(peer, frame_len);
        }
        self.work.upload_queue.extend(deferred);
    }
}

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

    pub(super) fn flush_wire_disk_if_needed(&mut self, force: bool) {
        if self.work.closing || self.work.wire_disk_active >= MAX_WIRE_DISK_JOBS {
            return;
        }
        let cache_full = self.inbox.state.cache.needs_trim(&self.inbox.state.blocks);
        let pending_n: usize = self.work.pending_pieces.values().map(Vec::len).sum();
        if !(cache_full || pending_n >= WIRE_BATCH_PIECES || (force && pending_n > 0)) {
            return;
        }
        if self.work.reserve().is_err() || !self.work.disk.has_capacity() {
            return;
        }
        let rename = settings::flag(
            &self.inbox.config.raw_settings,
            "rename_partial_files",
            true,
        );
        let profile = self.inbox.config.profile;
        let mut items = Vec::new();
        let ready: Vec<_> = self
            .work
            .pending_pieces
            .keys()
            .copied()
            .filter(|id| !self.work.torrent_jobs.contains(id))
            .collect();
        for id in ready {
            let Some(pieces) = self.work.pending_pieces.remove(&id) else {
                continue;
            };
            let torrents = &self.inbox.state.torrents.torrents;
            let Some(entry) = torrents.get(&id).filter(|e| accepts_wire(e)) else {
                continue;
            };
            let layout = self.network.layouts.get(&id).cloned();
            let spec = layout.is_none().then(|| layout_spec(entry)).transpose();
            let complete_move = if !pieces.is_empty() {
                self.prepare_complete_move(entry, &pieces)
            } else {
                Ok(None)
            };
            let check = (!pieces.is_empty())
                .then(|| PieceCheck::new(entry, pieces, rename))
                .transpose();
            if let (Ok(spec), Ok(check), Ok(complete_move)) = (spec, check, complete_move) {
                let writes = self.inbox.state.cache.take_torrent_blocks(id.0);
                if !writes.is_empty() || check.is_some() {
                    self.work.torrent_jobs.insert(id);
                    items.push(WireDiskJob {
                        id,
                        layout,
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
            let layout = self.network.layouts.get(&id).cloned();
            let entry = self.inbox.state.torrents.torrents.get(&id);
            let blocks = entry.map(|e| e.torrent.blocks);
            let spec = match (&layout, entry) {
                (Some(_), _) => Ok(None),
                (None, Some(entry)) => layout_spec(entry).map(Some),
                (None, None) => Err(super::busy("torrent missing")),
            };
            match spec {
                Ok(spec) => {
                    self.work.torrent_jobs.insert(id);
                    items.push(WireDiskJob {
                        id,
                        layout,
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
        self.work.disk_flush = (!self.work.pending_pieces.is_empty())
            .then(|| Instant::now() + Duration::from_millis(25));
        if items.is_empty() {
            return;
        }
        let worker = self.work.disk_workers.pop().unwrap_or_else(DiskWorker::new);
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
        let t = (self.wire_options(), self.inbox.seams.clock.now_millis());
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
