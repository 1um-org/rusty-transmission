//! Upload read scheduling against cached torrent layouts.

use super::{Completion, SessionActor, WORK_CAPACITY};
use crate::disk::{
    ConfinedDir, DiskJobKind,
    cache::{BlockStorage, TorrentDiskIo, TorrentFileLayout},
    open_files::{LayoutCache, OpenFiles, WORKER_LAYOUT_CACHE},
};
use crate::error::EngineError;
use crate::peer::{BlockRequest, PeerConnectionId};
use crate::seams::PrivacyProfile;
use crate::session::{
    EngineHandleError,
    actor::actor_work::{UploadBatchDone, UploadWorker},
    io_faults::{IoFault, record_io_fault},
    on_io::ReadyLayout,
};
use crate::torrent::TorrentId;
use batch::reset_upload_worker;
use bytes::{Bytes, BytesMut};
use drain::MAX_CACHE_HITS_PER_PUMP;
use std::{collections::BTreeMap, io, path::PathBuf};
use tokio::sync::oneshot::{self, Receiver, error::TryRecvError};
use tr_codec::{InfoHash, json::Value};

#[path = "actor_upload_batch.rs"]
mod batch;
#[path = "actor_upload_drain.rs"]
mod drain;

const MAX_UPLOAD_WORKERS: usize = 8;
const UPLOAD_BATCH_SIZE: usize = 16;
type UploadItemResult = (PeerConnectionId, BlockRequest, Result<Bytes, EngineError>);
type UploadReadItem = (PeerConnectionId, TorrentId, BlockRequest, usize, u64, u64);

impl SessionActor {
    pub(in crate::session) fn pump_uploads(&mut self) {
        self.sync_closed_layout_gens();
        let mut deferred = Vec::new();
        let mut credit_capped = false;
        let mut hits_left = MAX_CACHE_HITS_PER_PUMP;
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
                    layouts: LayoutCache::with_capacity(WORKER_LAYOUT_CACHE),
                    fd_epoch,
                });
            if worker.fd_epoch != fd_epoch {
                reset_upload_worker(&mut worker, fd_epoch);
            }
            let (batch, layouts) =
                self.drain_upload_batch(&worker, &mut deferred, &mut credit_capped, &mut hits_left);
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
            let read_tx = self.work.upload_read_tx.clone();
            let submitted = self.work.disk(
                DiskJobKind::Upload,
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
                    let bytes = items
                        .iter()
                        .filter(|i| i.2.is_ok())
                        .fold(0u64, |a, i| a.saturating_add(u64::from(i.1.length)));
                    if read_tx.try_send((1, bytes)).is_err() {
                        log::trace!("upload read telemetry channel full");
                    }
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
        }
        if credit_capped {
            let mgr = &mut self.network.manager;
            mgr.telemetry_mut().note_upload_credit_capped();
        }
        for item in deferred {
            self.work.push_upload_back(item);
        }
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
    }
    /// Relocates a finished torrent out of the incomplete directory.
    pub(in crate::session) fn start_completion_move(
        &mut self,
        hash: InfoHash,
        source: Option<PathBuf>,
        dest: PathBuf,
    ) -> Result<Option<Receiver<Result<Value, EngineError>>>, bool> {
        let mut map = tr_codec::json::Map::new();
        map.insert("ids".into(), Value::Array(vec![hash.to_hex().into()]));
        let loc = Value::String(dest.to_string_lossy().into_owned());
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
    for item in batch {
        let res = read_item(&item, &mut worker, &mut roots, profile);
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
    let layout = layout.ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
    let entry = roots
        .entry(layout.root_path.clone())
        .or_insert_with(|| ConfinedDir::open_root(&layout.root_path, profile));
    let root = match &*entry {
        Ok(root) => root,
        Err(err) => return Err(clone_root_error(err)),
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
    let mut io = TorrentDiskIo {
        open_files: &mut worker.files,
        resolve,
    };
    io.read_torrent_bytes(item.1.0, item.4, body)?;
    Ok(buf.freeze())
}
fn io_other(msg: &str) -> EngineError {
    EngineError::Io(io::Error::other(msg))
}
fn clone_root_error(err: &EngineError) -> EngineError {
    use EngineError::{
        Codec, ConfigCorrupt, ConfigLockContended, InvalidUrl, Io, PathEscape, PrivacyBlocked,
        ProxyRejected, TlsCpuFloor,
    };
    match err {
        PathEscape(p) => PathEscape(p.clone()),
        PrivacyBlocked(s) => PrivacyBlocked(s.clone()),
        Io(e) => Io(io::Error::new(e.kind(), e.to_string())),
        ConfigLockContended | ConfigCorrupt | TlsCpuFloor | InvalidUrl(_) | ProxyRejected(_)
        | Codec(_) => io_other(&err.to_string()),
    }
}
