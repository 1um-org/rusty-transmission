//! Upload read scheduling against cached torrent layouts.

use super::{Completion, SessionActor, WORK_CAPACITY};
use crate::disk::cache::{BlockStorage, TorrentDiskIo, TorrentFileLayout};
use crate::disk::open_files::{LayoutCache, OpenFiles};
use crate::disk::{ConfinedDir, DiskJobKind};
use crate::error::EngineError;
use crate::peer::wire::outbound::PEER_UPLOAD_CAP;
use crate::peer::{BlockRequest, PeerConnectionId};
use crate::seams::PrivacyProfile;
use crate::session::EngineHandleError;
use crate::session::actor::actor_work::{UploadBatchDone, UploadWorker};
use crate::session::io_faults::{IoFault, record_io_fault};
use crate::session::on_io::ReadyLayout;
use crate::session::timers::accepts_wire;
use crate::torrent::TorrentId;
use batch::reset_upload_worker;
use bytes::{Bytes, BytesMut};
use std::{collections::BTreeMap, io, path::PathBuf};
use tokio::sync::oneshot::{self, Receiver, error::TryRecvError};
use tr_codec::InfoHash;
use tr_codec::json::Value;

#[path = "actor_upload_batch.rs"]
mod batch;

const MAX_UPLOAD_WORKERS: usize = 2;
const UPLOAD_BATCH_SIZE: usize = 16;
type UploadItemResult = (PeerConnectionId, BlockRequest, Result<Bytes, EngineError>);
type UploadReadItem = (PeerConnectionId, TorrentId, BlockRequest, usize, u64, u64);

impl SessionActor {
    pub(in crate::session) fn pump_uploads(&mut self) {
        self.sync_closed_layout_gens();
        let mut deferred = Vec::new();
        let mut credit_capped = false;
        while !self.work.closing
            && self.work.upload_active < MAX_UPLOAD_WORKERS
            && self.work.pending + 8 < WORK_CAPACITY
            && !self.work.upload_queue.is_empty()
        {
            if self.work.reserve().is_err() || !self.work.disk.has_capacity() {
                break;
            }
            let fd_epoch = self.work.fd_epoch;
            let mut worker = self
                .work
                .upload_workers
                .pop()
                .unwrap_or_else(|| UploadWorker {
                    files: OpenFiles::new(),
                    layouts: LayoutCache::new(),
                    fd_epoch,
                });
            if worker.fd_epoch != fd_epoch {
                reset_upload_worker(&mut worker, fd_epoch);
            }
            let (batch, layouts) =
                self.drain_upload_batch(&worker, &mut deferred, &mut credit_capped);
            if batch.is_empty() {
                if self.work.upload_workers.len() < MAX_UPLOAD_WORKERS {
                    self.work.upload_workers.push(worker);
                }
                break;
            }
            let open_at_checkout = self.note_checkout(&mut worker.files);
            let rollback: Vec<_> = batch.iter().map(|i| (i.0, i.1, i.2, i.3)).collect();
            let meta: Vec<_> = batch.iter().map(|i| (i.0, i.2)).collect();
            let (epoch, profile) = (self.work.fd_epoch, self.inbox.config.profile);
            let submitted = self.work.disk(
                DiskJobKind::Read,
                move || run_upload_batch(batch, layouts, worker, profile),
                move |res| {
                    let (items, worker) = match res {
                        Ok((items, w)) => (items, Some(w)),
                        Err(err) => {
                            let msg = err.to_string();
                            let it = meta.into_iter().map(|(p, r)| (p, r, Err(io_other(&msg))));
                            (it.collect(), None)
                        }
                    };
                    let done = UploadBatchDone {
                        items,
                        worker,
                        epoch,
                        open_at_checkout,
                    };
                    Completion::Upload(Box::new(done))
                },
            );
            if submitted.is_err() {
                self.note_checkin(open_at_checkout, None);
                for (peer, torrent, req, frame_len) in rollback.into_iter().rev() {
                    self.work.sub_upload_inflight(peer, frame_len);
                    self.work.push_upload_front((peer, torrent, req));
                }
                break;
            }
            self.work.upload_active += 1;
            crate::session::actor::actor_stall_trace::upload_submitted();
            crate::session::actor::actor_stall_trace::UPQ_AT_SUBMIT.store(
                self.work.upload_queue.len() as u64,
                std::sync::atomic::Ordering::Relaxed,
            );
        }
        if credit_capped {
            self.network
                .manager
                .telemetry_mut()
                .note_upload_credit_capped();
        }
        for item in deferred {
            self.work.push_upload_back(item);
        }
    }

    fn drain_upload_batch(
        &mut self,
        worker: &UploadWorker,
        deferred: &mut Vec<(PeerConnectionId, TorrentId, BlockRequest)>,
        credit_capped: &mut bool,
    ) -> (Vec<UploadReadItem>, BTreeMap<TorrentId, (u64, ReadyLayout)>) {
        let mut batch = Vec::with_capacity(UPLOAD_BATCH_SIZE);
        let mut layouts = BTreeMap::new();
        let mut total: usize = self.work.upload_inflight.values().sum();
        let credit_avail = self.network.book.upload_credit_available();
        while batch.len() < UPLOAD_BATCH_SIZE {
            let avail = credit_avail.saturating_sub(total);
            if avail < 14 {
                if !self.work.upload_queue.is_empty() {
                    *credit_capped = true;
                }
                break;
            }
            let Some((peer, torrent, req)) = self.work.pop_upload() else {
                break;
            };
            let book = &self.network.book;
            let active = self.network.peers_by_id.get(&peer) == Some(&torrent)
                && book.get(peer).is_some_and(|a| a.uploads.contains(&req));
            if !active {
                continue;
            }
            let frame_len = 13 + req.length as usize;
            let inflight = self.work.upload_inflight.get(&peer).copied().unwrap_or(0);
            let peer_used = book.peer_upload_backlog(peer).saturating_add(inflight);
            if peer_used.saturating_add(frame_len) > PEER_UPLOAD_CAP || avail < frame_len {
                if avail < frame_len {
                    *credit_capped = true;
                }
                deferred.push((peer, torrent, req));
                continue;
            }
            let t = &self.inbox.state.torrents.torrents;
            let Some(entry) = t.get(&torrent).filter(|e| accepts_wire(e)) else {
                continue;
            };
            let offset =
                entry.torrent.blocks.byte_span_for_piece(req.piece).begin + u64::from(req.offset);
            let Some(layout_gen) = self.ensure_layout_gen(torrent) else {
                deferred.push((peer, torrent, req));
                continue;
            };
            let cached = worker.layouts.lookup(torrent.0, layout_gen).is_some();
            if !cached
                && !layouts.contains_key(&torrent)
                && let Some(layout) = self.network.layouts.get(&torrent).cloned()
            {
                layouts.insert(torrent, (layout_gen, layout));
            }
            *self.work.upload_inflight.entry(peer).or_default() += frame_len;
            total = total.saturating_add(frame_len);
            batch.push((peer, torrent, req, frame_len, offset, layout_gen));
        }
        (batch, layouts)
    }

    pub(in crate::session) fn invalidate_layout(&mut self, id: TorrentId) {
        self.network.layouts.remove(&id);
        self.network.layout_gen.remove(&id);
        self.prepare_layout(id);
    }

    pub(in crate::session) fn record_move_fault(&mut self, hash: InfoHash, detail: &str) {
        let now = self.inbox.seams.clock.now_unix();
        self.count_fault(IoFault::Write);
        if let Some(id) = self.inbox.state.torrents.id_by_hash(&hash)
            && let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id)
        {
            record_io_fault(entry, IoFault::Write, detail, now);
            entry.flags.mark_dirty(&mut entry.torrent);
        }
        self.touch_view();
    }

    /// Relocates a finished torrent out of the incomplete directory.
    pub(in crate::session) fn start_completion_move(
        &mut self,
        hash: InfoHash,
        source: Option<PathBuf>,
        dest: PathBuf,
    ) -> Result<Option<Receiver<Result<Value, EngineError>>>, bool> {
        let mut map = tr_codec::json::Map::new();
        let ids = Value::Array(vec![hash.to_hex().into()]);
        let loc = Value::String(dest.to_string_lossy().into_owned());
        map.insert("ids".into(), ids);
        map.insert("location".into(), loc);
        map.insert("move".into(), Value::Bool(true));
        let (reply, mut rx) = oneshot::channel();
        self.set_location_from(Value::Object(map), source, reply);
        let msg = match rx.try_recv() {
            Err(TryRecvError::Empty) => return Ok(Some(rx)),
            Ok(Ok(_)) => return Ok(None),
            Ok(Err(err))
                if EngineHandleError::from_engine_error(&err) == Some(EngineHandleError::Busy) =>
            {
                return Err(true);
            }
            Ok(Err(err)) => err.to_string(),
            Err(TryRecvError::Closed) => "completion move failed to start".into(),
        };
        self.record_move_fault(hash, &msg);
        Err(false)
    }
}

fn run_upload_batch(
    batch: Vec<UploadReadItem>,
    layouts: BTreeMap<TorrentId, (u64, ReadyLayout)>,
    mut worker: UploadWorker,
    profile: PrivacyProfile,
) -> (Vec<UploadItemResult>, UploadWorker) {
    for (tid, (lgen, layout)) in layouts {
        worker.layouts.insert(tid.0, lgen, layout);
    }
    let mut roots: BTreeMap<PathBuf, Result<ConfinedDir, EngineError>> = BTreeMap::new();
    let mut out = Vec::with_capacity(batch.len());
    let upq = crate::session::actor::actor_stall_trace::UPQ_AT_SUBMIT
        .load(std::sync::atomic::Ordering::Relaxed);
    let n = batch.len();
    for (i, item) in batch.into_iter().enumerate() {
        let t0 = std::time::Instant::now();
        let res = read_item(&item, &mut worker, &mut roots, profile);
        log::info!(
            "STALLTRACE upload_read torrent={} piece={} off={} len={} ms={} batch={}/{} upq_at_submit={} ok={}",
            item.1.0,
            item.2.piece,
            item.2.offset,
            item.2.length,
            t0.elapsed().as_millis(),
            i + 1,
            n,
            upq,
            res.is_ok()
        );
        if res.is_err() {
            worker.files.close_torrent(item.1.0);
            worker.layouts.invalidate(item.1.0);
        }
        out.push((item.0, item.2, res));
    }
    (out, worker)
}

fn read_item(
    item: &UploadReadItem,
    worker: &mut UploadWorker,
    roots: &mut BTreeMap<PathBuf, Result<ConfinedDir, EngineError>>,
    profile: PrivacyProfile,
) -> Result<Bytes, EngineError> {
    let layout = worker.layouts.lookup(item.1.0, item.5);
    let layout = layout.ok_or_else(|| io_other("missing upload layout"))?;
    if !roots.contains_key(&layout.root_path) {
        let opened = ConfinedDir::open_root(&layout.root_path, profile);
        roots.insert(layout.root_path.clone(), opened);
    }
    let root = match roots.get(&layout.root_path) {
        Some(Ok(root)) => root,
        Some(Err(err)) => return Err(clone_root_error(err)),
        None => return Err(io_other("missing upload root")),
    };
    let resolve = |_| {
        Some(TorrentFileLayout {
            root,
            file_pieces: &layout.file_pieces,
            paths: &layout.paths,
            preallocation: layout.preallocation,
            profile,
        })
    };
    let mut buf = BytesMut::zeroed(13 + item.2.length as usize);
    let [l0, l1, l2, l3] = 9_u32.saturating_add(item.2.length).to_be_bytes();
    let [p0, p1, p2, p3] = item.2.piece.to_be_bytes();
    let [o0, o1, o2, o3] = item.2.offset.to_be_bytes();
    let (hdr, body) = buf.split_at_mut(13);
    hdr.copy_from_slice(&[l0, l1, l2, l3, 7, p0, p1, p2, p3, o0, o1, o2, o3]);
    let files = &mut worker.files;
    TorrentDiskIo {
        open_files: files,
        resolve,
    }
    .read_torrent_bytes(item.1.0, item.4, body)?;
    Ok(buf.freeze())
}

fn io_other(msg: &str) -> EngineError {
    EngineError::Io(io::Error::other(msg))
}

fn clone_root_error(err: &EngineError) -> EngineError {
    match err {
        EngineError::PathEscape(p) => EngineError::PathEscape(p.clone()),
        EngineError::PrivacyBlocked(s) => EngineError::PrivacyBlocked(s.clone()),
        EngineError::Io(e) => EngineError::Io(io::Error::new(e.kind(), e.to_string())),
        other => io_other(&other.to_string()),
    }
}
