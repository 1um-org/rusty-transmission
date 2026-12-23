//! Completion events and the bounded work pools they come from.

use super::actor_telemetry::sync::fold_files;
use super::{WORK_CAPACITY, actor_fetch::HttpWork, actor_persist::SaveCompletion, busy};
use crate::disk::open_files::{LayoutCache, OpenFiles, OpenFilesDeltas};
use crate::peer::{BlockRequest, PeerConnectionId};
use crate::session::cmd_torrent::{AddRequest, DiskWorker, MoveResult, MoveTicket, PreparedAdd};
use crate::session::{EngineConfig, Reply, on_io::ReadyLayout, timers::WebseedState};
use crate::spawner::{DiskPool, DnsProcPool, ReactorTasks};
use crate::stats::telemetry::ProcessTelemetry;
use crate::torrent::{TorrentId, completion::Completeness, state::FileStamp};
use crate::{discovery::blocklist::Blocklist, disk::DiskJobKind, error::EngineError};
use bytes::Bytes;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};
use std::{future::Future, io};
use tokio::{runtime::Handle, sync::mpsc, time::Instant};
use tr_codec::{InfoHash, json::Value};
#[path = "actor_work_verify.rs"]
mod verify;
pub(super) use verify::{VerifyCompletion, VerifyOut, VerifySlot, VerifyWork};
type Res<T> = Result<T, EngineError>;
pub(super) enum Completion {
    #[cfg(test)]
    TestHandler(std::pin::Pin<Box<dyn Future<Output = ()> + Send>>),
    Settings(Box<super::actor_settings::SettingsDone>),
    Dial(Box<super::actor_dial::DialDone>),
    Metadata(Box<super::actor_metadata::MetadataDiskDone>),
    WireDisk(Box<super::actor_transfer::WireDiskDone>),
    Local(Box<super::actor_local::LocalCompletion>),
    AddRequest(Reply<Value>, Res<Box<AddRequest>>),
    TorrentDisk(Box<super::actor_mutation::DiskDone>),
    Add(InfoHash, Reply<Value>, Res<Box<PreparedAdd>>),
    Blocklist(super::actor_reload::BlocklistReply, Res<Blocklist>),
    Http(Box<super::actor_fetch::HttpDone>),
    Move(Box<MoveDone>),
    Save(SaveCompletion),
    TorrentSync(crate::disk::lock::SyncBatchReport),
    DuplicateSync(Box<super::actor_stop_announce::DuplicateSyncDone>),
    Space(Reply<Value>, Res<Value>),
    Upload(Box<UploadBatchDone>),
    Verify(VerifyCompletion),
    ResolvedTracker(Box<super::actor_discovery::ResolvedTracker>),
    Layout(TorrentId, u64, Res<ReadyLayout>),
    VerifiedPaths(Box<VerifiedPathsDone>),
    FreeSpaceRefresh(i64),
    Hook(crate::seams::HookOutcome),
    ProcSample(Option<crate::stats::proc::ProcSample>),
}
pub(super) struct MoveDone {
    pub(super) tickets: Vec<MoveTicket>,
    pub(super) reply: Reply<Value>,
    pub(super) results: Res<Vec<MoveResult>>,
    pub(super) deltas: OpenFilesDeltas,
}
pub(in crate::session) struct UploadWorker {
    pub(in crate::session) files: OpenFiles,
    pub(in crate::session) layouts: LayoutCache<ReadyLayout>,
    pub(in crate::session) fd_epoch: u64,
}
pub(in crate::session) struct UploadBatchDone {
    pub(in crate::session) items: Vec<(PeerConnectionId, BlockRequest, Res<Bytes>)>,
    pub(in crate::session) worker: Option<UploadWorker>,
    pub(in crate::session) epoch: u64,
    pub(in crate::session) open_at_checkout: u64,
}
pub(in crate::session) struct VerifiedPathsDone {
    pub(super) id: TorrentId,
    pub(super) now: i64,
    pub(super) finished: bool,
    pub(super) pending_move: Option<Completeness>,
    pub(super) verified_root: Option<PathBuf>,
    pub(super) file_count: usize,
    pub(super) mtimes: Res<Vec<(usize, bool, FileStamp)>>,
}
pub(super) struct Work {
    pub(super) disk: DiskPool,
    pub(super) disk_workers: Vec<DiskWorker>,
    pub(super) upload_workers: Vec<UploadWorker>,
    pub(super) upload_active: usize,
    pub(super) fd_epoch: u64,
    pub(super) dns: Option<DnsProcPool>,
    pub(super) http_queue: VecDeque<HttpWork>,
    pub(super) webseeds: WebseedState,
    pub(super) upload_queue: VecDeque<(PeerConnectionId, TorrentId, BlockRequest)>,
    pub(super) upload_queue_peak: u64,
    pub(super) upload_queued: BTreeMap<PeerConnectionId, usize>,
    pub(super) upload_inflight: BTreeMap<PeerConnectionId, usize>,
    pub(super) upload_read_tx: mpsc::Sender<(u64, u64)>,
    pub(super) upload_read_rx: mpsc::Receiver<(u64, u64)>,
    pub(super) piece_blame: BTreeMap<(TorrentId, u32), Option<PeerConnectionId>>,
    pub(super) pending_pieces: BTreeMap<TorrentId, Vec<u32>>,
    pub(super) dnd_synced: BTreeMap<TorrentId, (u64, usize)>,
    pub(super) closing: bool,
    pub(super) tasks: ReactorTasks<()>,
    pub(super) portmap_unmaps: ReactorTasks<()>,
    pub(super) completion: mpsc::Sender<Completion>,
    pub(super) completed: mpsc::Receiver<Completion>,
    pub(super) pending: usize,
    pub(super) wire_disk_active: usize,
    pub(super) pending_moves: usize,
    pub(super) reloading_blocklist: bool,
    pub(super) blocklist_updates: usize,
    pub(super) portmap_in_flight: usize,
    pub(super) torrent_jobs: BTreeSet<TorrentId>,
    /// Torrents selected by a queued `torrent_remove`: no new `torrent_jobs` slot is taken for them.
    pub(super) mutation_fence: BTreeSet<TorrentId>,
    pub(super) pending_move_torrents: BTreeSet<TorrentId>,
    pub(super) retry_moves: BTreeMap<TorrentId, (bool, u8)>,
    pub(super) pending_verify_moves: BTreeMap<TorrentId, Completeness>,
    pub(super) layout_invalidated: BTreeSet<TorrentId>,
    pub(super) pending_adds: BTreeSet<InfoHash>,
    pub(super) verifying: VerifySlot,
    pub(super) saving: bool,
    pub(super) syncing_torrents: usize,
    pub(super) pending_sync_dir: bool,
    pub(super) sync_failures: u32,
    pub(super) sync_retry_at: Option<Instant>,
    pub(super) pool_throttled: bool,
    pub(super) disk_flush: Option<Instant>,
    pub(super) last_download_write: Option<Instant>,
    pub(super) free_space: i64,
}
impl Work {
    pub(super) fn new() -> Self {
        let (completion, completed) = mpsc::channel(WORK_CAPACITY);
        let (upload_read_tx, upload_read_rx) = mpsc::channel(WORK_CAPACITY);
        Self {
            disk: DiskPool::new(WORK_CAPACITY),
            disk_workers: Vec::new(),
            upload_workers: Vec::new(),
            upload_active: 0,
            fd_epoch: 0,
            dns: Some(DnsProcPool::new(WORK_CAPACITY)),
            http_queue: VecDeque::new(),
            webseeds: WebseedState::default(),
            upload_queue: VecDeque::new(),
            upload_queue_peak: 0,
            upload_queued: BTreeMap::new(),
            upload_inflight: BTreeMap::new(),
            upload_read_tx,
            upload_read_rx,
            piece_blame: BTreeMap::new(),
            pending_pieces: BTreeMap::new(),
            dnd_synced: BTreeMap::new(),
            closing: false,
            tasks: ReactorTasks::default(),
            portmap_unmaps: ReactorTasks::default(),
            completion,
            completed,
            pending: 0,
            wire_disk_active: 0,
            pending_moves: 0,
            reloading_blocklist: false,
            blocklist_updates: 0,
            portmap_in_flight: 0,
            torrent_jobs: BTreeSet::new(),
            mutation_fence: BTreeSet::new(),
            pending_move_torrents: BTreeSet::new(),
            retry_moves: BTreeMap::new(),
            pending_verify_moves: BTreeMap::new(),
            layout_invalidated: BTreeSet::new(),
            pending_adds: BTreeSet::new(),
            verifying: VerifySlot::Idle,
            saving: false,
            syncing_torrents: 0,
            pending_sync_dir: false,
            sync_failures: 0,
            sync_retry_at: None,
            pool_throttled: false,
            disk_flush: None,
            last_download_write: None,
            free_space: -1,
        }
    }
    pub(super) fn clear_peer_uploads(&mut self, peer: PeerConnectionId) {
        self.upload_inflight.remove(&peer);
        self.clear_peer_upload_queue(peer);
        self.piece_blame.retain(|_, p| *p != Some(peer));
    }
    pub(super) fn record_piece_peer(&mut self, id: TorrentId, piece: u32, peer: PeerConnectionId) {
        let slot = self.piece_blame.entry((id, piece)).or_insert(Some(peer));
        (*slot != Some(peer)).then(|| *slot = None);
    }
    pub(super) fn take_piece_blame(&mut self, id: TorrentId, p: u32) -> Option<PeerConnectionId> {
        self.piece_blame.remove(&(id, p)).flatten()
    }
    pub(super) fn clear_piece_blame(&mut self, id: TorrentId) {
        self.piece_blame.retain(|&(t, _), _| t != id);
    }
    pub(super) fn release_torrent(&mut self, id: TorrentId) {
        self.close_torrent_files(id);
        self.clear_piece_blame(id);
    }
    pub(super) fn close_torrent_files(&mut self, id: TorrentId) {
        let prev = self.fd_epoch;
        self.fd_epoch = self.fd_epoch.wrapping_add(1);
        self.layout_invalidated.insert(id);
        for w in &mut self.disk_workers {
            if w.fd_epoch() == prev {
                w.close_torrent(id.0);
                w.set_fd_epoch(self.fd_epoch);
            } else {
                w.sync_fd_epoch(self.fd_epoch);
            }
        }
        for w in &mut self.upload_workers {
            if w.fd_epoch == prev {
                w.files.close_torrent(id.0);
                w.layouts.invalidate(id.0);
                w.fd_epoch = self.fd_epoch;
            }
        }
    }
    /// A torrent job slot is held, or a queued `torrent_remove` fences new ones.
    pub(super) fn slot_taken(&self, id: &TorrentId) -> bool {
        self.torrent_jobs.contains(id) || self.mutation_fence.contains(id)
    }
    pub(super) fn cancel_verify(&mut self, id: TorrentId, p: &mut ProcessTelemetry) {
        if let VerifySlot::Paused(_, _, w) = &mut self.verifying {
            fold_files(p, &mut w.files);
        }
        self.verifying = VerifySlot::Idle;
        self.torrent_jobs.remove(&id);
        self.pending_verify_moves.remove(&id);
    }
    /// Prunes idle files; folds every counter delta before any worker is dropped.
    pub(super) fn prune_idle(&mut self, open_files: &mut OpenFiles, p: &mut ProcessTelemetry) {
        open_files.prune();
        fold_files(p, open_files);
        for w in &mut self.upload_workers {
            w.files.prune();
            fold_files(p, &mut w.files);
        }
        if self.wire_disk_active == 0 && self.pending_pieces.is_empty() {
            for w in &mut self.disk_workers {
                fold_files(p, w.files_mut());
            }
            self.disk_workers.clear();
        }
    }
    pub(super) fn refresh_free_space(&mut self, config: &EngineConfig) {
        let cfg = config.clone();
        let cb = |r: Res<i64>| Completion::FreeSpaceRefresh(r.unwrap_or(-1));
        let _ = self.disk(DiskJobKind::Read, move || download_free_space(&cfg), cb);
    }
    pub(super) fn spawn(
        &mut self,
        job: impl Future<Output = Completion> + Send + 'static,
    ) -> Res<()> {
        self.spawn_reserved(&self.reserve_handle()?, job);
        Ok(())
    }
    pub(super) fn reserve_handle(&self) -> Res<Handle> {
        self.reserve()?;
        Handle::try_current().map_err(|e| io::Error::other(e).into())
    }
    pub(super) fn spawn_reserved(
        &mut self,
        handle: &Handle,
        job: impl Future<Output = Completion> + Send + 'static,
    ) {
        let tx = self.completion.clone();
        self.tasks
            .spawn_on(handle, async move { drop(tx.try_send(job.await)) });
        self.pending += 1;
    }
    pub(super) fn disk<T: Send + 'static>(
        &mut self,
        kind: DiskJobKind,
        job: impl FnOnce() -> T + Send + 'static,
        reply: impl FnOnce(Res<T>) -> Completion + Send + 'static,
    ) -> Res<()> {
        let handle = self.reserve_handle()?;
        let rx = self.disk.try_submit(kind, job).map_err(busy)?;
        self.spawn_reserved(&handle, async move {
            reply(rx.await.map_err(|e| io::Error::other(e).into()))
        });
        Ok(())
    }
    pub(super) fn admit(&mut self) -> Res<()> {
        self.reserve()?;
        guard(self.disk.has_capacity(), "disk pool is full")
    }
    pub(super) fn reserve(&self) -> Res<()> {
        guard(self.pending < WORK_CAPACITY, "session work queue is full")
    }
}
fn guard(ok: bool, msg: &str) -> Res<()> {
    ok.then_some(()).ok_or_else(|| busy(msg))
}
pub(super) fn download_free_space(cfg: &EngineConfig) -> i64 {
    use crate::session::cmd_torrent::free_space;
    let dir = cfg.raw_settings.get("download_dir").and_then(Value::as_str);
    let val = dir
        .filter(|p| !p.is_empty())
        .and_then(|p| free_space(cfg, Path::new(p)).ok());
    let sz = val.as_ref().and_then(|v| v.get("size_bytes")?.as_u64());
    sz.map_or(-1, |n| i64::try_from(n).unwrap_or(i64::MAX))
}
