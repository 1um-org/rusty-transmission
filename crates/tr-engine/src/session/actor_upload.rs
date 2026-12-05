//! Upload read scheduling against cached torrent layouts.

use std::collections::BTreeMap;
use std::path::PathBuf;

use bytes::{Bytes, BytesMut};
use tr_codec::json::Value;

use crate::disk::cache::{BlockStorage, TorrentDiskIo, TorrentFileLayout};
use crate::disk::open_files::{LayoutCache, OpenFiles};
use crate::disk::{ConfinedDir, DiskJobKind};
use crate::error::EngineError;
use crate::peer::wire::outbound::PEER_UPLOAD_CAP;
use crate::peer::{BlockRequest, PeerConnectionId};
use crate::seams::PrivacyProfile;
use crate::session::actor::actor_work::{UploadBatchDone, UploadWorker};
use crate::session::io_faults::{IoFault, record_io_fault};
use crate::session::on_io::ReadyLayout;
use crate::session::timers::accepts_wire;
use crate::torrent::TorrentId;

use super::{Completion, SessionActor, WORK_CAPACITY};

const MAX_UPLOAD_WORKERS: usize = 2;
const UPLOAD_BATCH_SIZE: usize = 16;

type UploadItemResult = (PeerConnectionId, BlockRequest, Result<Bytes, EngineError>);

struct UploadReadItem {
    peer: PeerConnectionId,
    torrent: TorrentId,
    req: BlockRequest,
    frame_len: usize,
    offset: u64,
    layout_gen: u64,
}

impl SessionActor {
    pub(in crate::session) fn pump_uploads(&mut self) {
        self.sync_closed_layout_gens();
        let mut deferred = Vec::new();
        while !self.work.closing
            && self.work.upload_active < MAX_UPLOAD_WORKERS
            && self.work.pending + 8 < WORK_CAPACITY
            && !self.work.upload_queue.is_empty()
        {
            if self.work.reserve().is_err() || !self.work.disk.has_capacity() {
                break;
            }
            let worker = self.work.pop_upload_worker();
            let (batch, layouts) = self.drain_upload_batch(&worker, &mut deferred);
            if batch.is_empty() {
                if self.work.upload_workers.len() < MAX_UPLOAD_WORKERS {
                    self.work.upload_workers.push(worker);
                }
                break;
            }
            let rollback: Vec<_> = batch.iter().map(|i| (i.peer, i.torrent, i.req, i.frame_len)).collect();
            let meta: Vec<_> = batch.iter().map(|i| (i.peer, i.req)).collect();
            let (epoch, profile) = (self.work.fd_epoch, self.inbox.config.profile);
            let submitted = self.work.disk(
                DiskJobKind::Read,
                move || run_upload_batch(batch, layouts, worker, profile),
                move |res| match res {
                    Ok((items, worker)) => Completion::Upload(Box::new(UploadBatchDone { items, worker: Some(worker), epoch })),
                    Err(err) => {
                        let items = meta
                            .into_iter()
                            .map(|(p, r)| (p, r, Err(EngineError::Io(std::io::Error::other(err.to_string())))))
                            .collect();
                        Completion::Upload(Box::new(UploadBatchDone { items, worker: None, epoch }))
                    }
                },
            );
            if submitted.is_err() {
                for (peer, torrent, req, frame_len) in rollback.into_iter().rev() {
                    self.work.sub_upload_inflight(peer, frame_len);
                    self.work.upload_queue.push_front((peer, torrent, req));
                }
                break;
            }
            self.work.upload_active += 1;
        }
        self.work.upload_queue.extend(deferred);
    }

    fn drain_upload_batch(
        &mut self,
        worker: &UploadWorker,
        deferred: &mut Vec<(PeerConnectionId, TorrentId, BlockRequest)>,
    ) -> (Vec<UploadReadItem>, BTreeMap<TorrentId, (u64, ReadyLayout)>) {
        let mut batch = Vec::with_capacity(UPLOAD_BATCH_SIZE);
        let mut layouts = BTreeMap::new();
        while batch.len() < UPLOAD_BATCH_SIZE {
            let Some((peer, torrent, req)) = self.work.upload_queue.pop_front() else {
                break;
            };
            let ok = self.network.peers_by_id.get(&peer) == Some(&torrent)
                && self.network.book.get(peer).is_some_and(|a| a.uploads.contains(&req));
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
            let Some(entry) = self.inbox.state.torrents.torrents.get(&torrent).filter(|e| accepts_wire(e)) else {
                continue;
            };
            let layout_gen = self.network.layout_gen.get(&torrent).copied().unwrap_or(0);
            let cached = layout_gen != 0 && worker.layouts.lookup(torrent.0, layout_gen).is_some();
            if !cached && !layouts.contains_key(&torrent) {
                let Some(layout) = self.network.layouts.get(&torrent).cloned() else {
                    deferred.push((peer, torrent, req));
                    continue;
                };
                layouts.insert(torrent, (layout_gen, layout));
            }
            let offset =
                entry.torrent.blocks.byte_span_for_piece(req.piece).begin + u64::from(req.offset);
            self.work.add_upload_inflight(peer, frame_len);
            batch.push(UploadReadItem { peer, torrent, req, frame_len, offset, layout_gen });
        }
        (batch, layouts)
    }

    pub(in crate::session) fn finish_upload_batch(&mut self, done: UploadBatchDone) {
        self.work.upload_active = self.work.upload_active.saturating_sub(1);
        let UploadBatchDone { items, worker, epoch } = done;
        for (peer, req, res) in items {
            self.finish_upload(peer, req, res);
        }
        if let Some(mut worker) = worker && !self.work.closing {
            if epoch != self.work.fd_epoch {
                worker.reset_epoch(self.work.fd_epoch);
            }
            if self.work.upload_workers.len() < MAX_UPLOAD_WORKERS {
                self.work.upload_workers.push(worker);
            }
        }
        if !self.work.closing {
            self.pump_uploads();
        }
    }

    pub(in crate::session) fn invalidate_layout(&mut self, id: TorrentId) {
        self.network.layouts.remove(&id);
        self.network.layout_gen.remove(&id);
        self.prepare_layout(id);
    }

    /// Relocates a finished torrent out of the incomplete directory.
    pub(in crate::session) fn start_completion_move(
        &mut self,
        hash: tr_codec::InfoHash,
        dest: PathBuf,
    ) {
        let mut args = Value::Object(Default::default());
        if let Value::Object(map) = &mut args {
            let ids = Value::Array(vec![Value::String(hash.to_hex())]);
            map.insert("ids".into(), ids);
            let loc = Value::String(dest.to_string_lossy().into_owned());
            map.insert("location".into(), loc);
            map.insert("move".into(), Value::Bool(true));
        }
        let (reply, mut rx) = tokio::sync::oneshot::channel();
        self.set_location(args, reply);
        let detail = match rx.try_recv() {
            Ok(Err(error)) => Some(error.to_string()),
            Err(tokio::sync::oneshot::error::TryRecvError::Closed) => {
                Some("completion move failed to start".into())
            }
            _ => None,
        };
        if let Some(detail) = detail {
            let now = self.inbox.seams.clock.now_unix();
            if let Some(id) = self.inbox.state.torrents.id_by_hash(&hash)
                && let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id)
            {
                record_io_fault(entry, IoFault::Write, &detail, now);
                entry.flags.mark_dirty(&mut entry.torrent);
            }
            self.touch_view();
        }
    }
}

fn run_upload_batch(
    batch: Vec<UploadReadItem>,
    layouts: BTreeMap<TorrentId, (u64, ReadyLayout)>,
    mut worker: UploadWorker,
    profile: PrivacyProfile,
) -> (Vec<UploadItemResult>, UploadWorker) {
    let mut uncached = BTreeMap::new();
    for (tid, (gen, layout)) in layouts {
        if gen != 0 {
            worker.layouts.insert(tid.0, gen, layout);
        } else {
            uncached.insert(tid, layout);
        }
    }
    let mut roots: BTreeMap<PathBuf, Result<ConfinedDir, EngineError>> = BTreeMap::new();
    let mut out = Vec::with_capacity(batch.len());
    for item in batch {
        let res = read_upload_item(&item, &worker.layouts, &uncached, &mut roots, &mut worker.files, profile);
        if res.is_err() {
            worker.close_torrent(item.torrent.0, worker.fd_epoch);
        }
        out.push((item.peer, item.req, res));
    }
    (out, worker)
}

fn read_upload_item(
    item: &UploadReadItem,
    cached: &LayoutCache<ReadyLayout>,
    uncached: &BTreeMap<TorrentId, ReadyLayout>,
    roots: &mut BTreeMap<PathBuf, Result<ConfinedDir, EngineError>>,
    open_files: &mut OpenFiles,
    profile: PrivacyProfile,
) -> Result<Bytes, EngineError> {
    let layout = if item.layout_gen != 0 {
        cached.lookup(item.torrent.0, item.layout_gen)
    } else {
        uncached.get(&item.torrent)
    }
    .ok_or_else(|| EngineError::Io(std::io::Error::other("missing upload layout")))?;
    if !roots.contains_key(&layout.root_path) {
        let opened = ConfinedDir::open_root(&layout.root_path, profile);
        roots.insert(layout.root_path.clone(), opened);
    }
    let root = match roots.get(&layout.root_path) {
        Some(Ok(root)) => root,
        Some(Err(err)) => return Err(clone_root_error(err)),
        None => return Err(EngineError::Io(std::io::Error::other("missing upload root"))),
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
    let len = item.req.length as usize;
    let mut buf = BytesMut::zeroed(13 + len);
    let [l0, l1, l2, l3] = 9_u32.saturating_add(item.req.length).to_be_bytes();
    let [p0, p1, p2, p3] = item.req.piece.to_be_bytes();
    let [o0, o1, o2, o3] = item.req.offset.to_be_bytes();
    let hdr = buf.get_mut(..13).ok_or_else(|| EngineError::Io(std::io::Error::other("short upload header")))?;
    hdr.copy_from_slice(&[l0, l1, l2, l3, 7, p0, p1, p2, p3, o0, o1, o2, o3]);
    let body = buf.get_mut(13..).ok_or_else(|| EngineError::Io(std::io::Error::other("short upload payload")))?;
    TorrentDiskIo { open_files, resolve }.read_torrent_bytes(item.torrent.0, item.offset, body)?;
    Ok(buf.freeze())
}

fn clone_root_error(err: &EngineError) -> EngineError {
    match err {
        EngineError::PathEscape(p) => EngineError::PathEscape(p.clone()),
        EngineError::PrivacyBlocked(s) => EngineError::PrivacyBlocked(s.clone()),
        EngineError::Io(e) => EngineError::Io(std::io::Error::new(e.kind(), e.to_string())),
        other => EngineError::Io(std::io::Error::other(other.to_string())),
    }
}
