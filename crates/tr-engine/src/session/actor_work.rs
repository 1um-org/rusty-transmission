//! Completion events and the bounded work pools they come from.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::future::Future;
use std::io;

use tokio::sync::mpsc;
use tr_codec::json::Value;

use crate::disk::DiskJobKind;
use crate::disk::open_files::{LayoutCache, OpenFiles};
use crate::error::EngineError;
use crate::peer::{BlockRequest, PeerConnectionId};
use crate::session::Reply;
use crate::session::cmd_torrent::{AddRequest, DiskWorker, MoveResult, MoveTicket, PreparedAdd};
use crate::session::on_io::ReadyLayout;
use crate::spawner::{DiskPool, DnsProcPool, ReactorTasks};
use crate::torrent::TorrentId;
use crate::torrent::verify::{VerifyCursor, VerifyStep, VerifyTarget};

use super::actor_fetch::HttpWork;
use super::actor_persist::SaveCompletion;
use super::{WORK_CAPACITY, busy};

pub(super) enum Completion {
    Settings(Box<super::actor_settings::SettingsDone>),
    Dial(Box<super::actor_dial::DialDone>),
    Metadata(Box<super::actor_metadata::MetadataDiskDone>),
    WireDisk(Box<super::actor_transfer::WireDiskDone>),
    Local(Box<super::actor_local::LocalCompletion>),
    AddRequest(Reply<Value>, Result<Box<AddRequest>, EngineError>),
    TorrentDisk(Box<super::actor_mutation::DiskDone>),
    Add(tr_codec::InfoHash, Reply<Value>, Result<Box<PreparedAdd>, EngineError>),
    Blocklist(super::actor_reload::BlocklistReply, Result<crate::discovery::blocklist::Blocklist, EngineError>),
    Http(Box<super::actor_fetch::HttpDone>),
    Metainfo(Box<AddRequest>, Reply<Value>, Result<Vec<u8>, EngineError>),
    Move(Vec<MoveTicket>, Reply<Value>, Result<Vec<MoveResult>, EngineError>),
    Save(SaveCompletion),
    Space(Reply<Value>, Result<Value, EngineError>),
    Upload(Box<UploadBatchDone>),
    Verify(VerifyCompletion),
    ResolvedTracker(Box<super::actor_discovery::ResolvedTracker>),
    Layout(TorrentId, u64, Result<ReadyLayout, EngineError>),
    VerifiedPaths(Box<VerifiedPathsDone>),
    FreeSpaceRefresh(i64),
}

pub(in crate::session) struct UploadWorker {
    pub(in crate::session) files: OpenFiles,
    pub(in crate::session) layouts: LayoutCache<ReadyLayout>,
    pub(in crate::session) fd_epoch: u64,
}

impl UploadWorker {
    pub(in crate::session) fn new(fd_epoch: u64) -> Self { Self { files: OpenFiles::new(), layouts: LayoutCache::new(), fd_epoch } }
    pub(in crate::session) fn close_torrent(&mut self, id: u64, epoch: u64) { self.files.close_torrent(id); self.layouts.invalidate(id); self.fd_epoch = epoch; }
    pub(in crate::session) fn reset_epoch(&mut self, epoch: u64) { self.files.close_all(); self.layouts.clear(); self.fd_epoch = epoch; }
}

pub(in crate::session) struct UploadBatchDone {
    pub(in crate::session) items: Vec<(PeerConnectionId, BlockRequest, Result<bytes::Bytes, EngineError>)>,
    pub(in crate::session) worker: Option<UploadWorker>,
    pub(in crate::session) epoch: u64,
}

pub(super) struct VerifiedPathsDone {
    pub(super) id: TorrentId,
    pub(super) now: i64,
    pub(super) finished: bool,
    pub(super) pending_move: Option<crate::torrent::completion::Completeness>,
    pub(super) file_count: usize,
    pub(super) mtimes: Result<Vec<(usize, bool, crate::torrent::state::FileStamp)>, EngineError>,
}

pub(super) struct Work {
    pub(super) disk: DiskPool,
    pub(super) disk_workers: Vec<DiskWorker>,
    pub(super) upload_workers: Vec<UploadWorker>,
    pub(super) upload_active: usize,
    pub(super) fd_epoch: u64,
    pub(super) dns: Option<DnsProcPool>,
    pub(super) http_queue: VecDeque<HttpWork>,
    pub(super) webseeds: crate::session::timers::WebseedState,
    pub(super) upload_queue: VecDeque<(PeerConnectionId, TorrentId, BlockRequest)>,
    pub(super) upload_inflight: BTreeMap<PeerConnectionId, usize>,
    pub(super) piece_blame: BTreeMap<(TorrentId, u32), Option<PeerConnectionId>>,
    pub(super) pending_pieces: BTreeMap<TorrentId, Vec<u32>>,
    pub(super) dnd_synced: BTreeMap<TorrentId, (u64, usize)>,
    pub(super) closing: bool,
    pub(super) tasks: ReactorTasks<()>,
    pub(super) completion: mpsc::Sender<Completion>,
    pub(super) completed: mpsc::Receiver<Completion>,
    pub(super) pending: usize,
    pub(super) wire_disk_active: usize,
    pub(super) pending_moves: usize,
    pub(super) reloading_blocklist: bool,
    pub(super) blocklist_updates: usize,
    pub(super) torrent_jobs: BTreeSet<TorrentId>,
    pub(super) pending_move_torrents: BTreeSet<TorrentId>,
    pub(super) pending_verify_moves: BTreeMap<TorrentId, crate::torrent::completion::Completeness>,
    pub(super) layout_invalidated: BTreeSet<TorrentId>,
    pub(super) pending_adds: BTreeSet<tr_codec::InfoHash>,
    pub(super) verifying: VerifySlot,
    pub(super) saving: bool,
    pub(super) pool_throttled: bool,
    pub(super) disk_flush: Option<tokio::time::Instant>,
    pub(super) free_space: i64,
}

impl Work {
    pub(super) fn new() -> Self {
        let (completion, completed) = mpsc::channel(WORK_CAPACITY);
        Self {
            disk: DiskPool::new(WORK_CAPACITY),
            disk_workers: Vec::new(),
            upload_workers: Vec::new(),
            upload_active: 0,
            fd_epoch: 0,
            dns: Some(DnsProcPool::new(WORK_CAPACITY)),
            http_queue: VecDeque::new(),
            webseeds: crate::session::timers::WebseedState::default(),
            upload_queue: VecDeque::new(),
            upload_inflight: BTreeMap::new(),
            piece_blame: BTreeMap::new(),
            pending_pieces: BTreeMap::new(),
            dnd_synced: BTreeMap::new(),
            closing: false,
            tasks: ReactorTasks::default(),
            completion,
            completed,
            pending: 0,
            wire_disk_active: 0,
            pending_moves: 0,
            reloading_blocklist: false,
            blocklist_updates: 0,
            torrent_jobs: BTreeSet::new(),
            pending_move_torrents: BTreeSet::new(),
            pending_verify_moves: BTreeMap::new(),
            layout_invalidated: BTreeSet::new(),
            pending_adds: BTreeSet::new(),
            verifying: Default::default(),
            saving: false,
            pool_throttled: false,
            disk_flush: None,
            free_space: -1,
        }
    }

    pub(super) fn add_upload_inflight(&mut self, peer: PeerConnectionId, bytes: usize) { *self.upload_inflight.entry(peer).or_default() += bytes; }

    pub(super) fn sub_upload_inflight(&mut self, peer: PeerConnectionId, bytes: usize) {
        if let Some(v) = self.upload_inflight.get_mut(&peer) {
            *v = v.saturating_sub(bytes);
            if *v == 0 { self.upload_inflight.remove(&peer); }
        }
    }

    pub(super) fn clear_peer_uploads(&mut self, peer: PeerConnectionId) {
        self.upload_inflight.remove(&peer);
        self.upload_queue.retain(|(p, ..)| *p != peer);
        self.clear_peer_blame(peer);
    }

    pub(super) fn clear_peer_blame(&mut self, peer: PeerConnectionId) { self.piece_blame.retain(|_, p| *p != Some(peer)); }

    pub(super) fn record_piece_peer(&mut self, id: TorrentId, piece: u32, peer: PeerConnectionId) {
        let slot = self.piece_blame.entry((id, piece)).or_insert(Some(peer));
        if *slot != Some(peer) { *slot = None; }
    }

    /// Returns the sole contributor of a piece, if exactly one peer supplied it.
    pub(super) fn take_piece_blame(&mut self, id: TorrentId, piece: u32) -> Option<PeerConnectionId> { self.piece_blame.remove(&(id, piece)).flatten() }

    pub(super) fn clear_torrent_blame(&mut self, id: TorrentId) { self.piece_blame.retain(|(t, _), _| *t != id); }

    pub(super) fn release_torrent(&mut self, id: TorrentId) {
        self.close_torrent_files(id);
        self.clear_torrent_blame(id);
    }

    pub(super) fn upload_inflight_for(&self, peer: PeerConnectionId) -> usize { self.upload_inflight.get(&peer).copied().unwrap_or(0) }

    pub(super) fn upload_inflight_total(&self) -> usize { self.upload_inflight.values().sum() }

    pub(super) fn close_torrent_files(&mut self, id: TorrentId) {
        self.fd_epoch = self.fd_epoch.wrapping_add(1);
        self.layout_invalidated.insert(id);
        for worker in &mut self.disk_workers { worker.close_torrent(id.0); worker.set_fd_epoch(self.fd_epoch); }
        for worker in &mut self.upload_workers { worker.close_torrent(id.0, self.fd_epoch); }
    }

    pub(super) fn pop_upload_worker(&mut self) -> UploadWorker {
        let mut w = self.upload_workers.pop().unwrap_or_else(|| UploadWorker::new(self.fd_epoch));
        if w.fd_epoch != self.fd_epoch { w.reset_epoch(self.fd_epoch); }
        w
    }

    pub(super) fn cancel_verify(&mut self, id: TorrentId) {
        self.verifying = VerifySlot::Idle;
        self.torrent_jobs.remove(&id);
        self.pending_verify_moves.remove(&id);
    }

    pub(super) fn prune_idle(&mut self, open_files: &mut OpenFiles) {
        open_files.prune();
        for worker in &mut self.upload_workers { worker.files.prune(); }
        if self.wire_disk_active == 0 && self.pending_pieces.is_empty() { self.disk_workers.clear(); }
    }

    pub(super) fn refresh_free_space(&mut self, config: &crate::session::EngineConfig) {
        let cfg = config.clone();
        let _ = self.disk(DiskJobKind::Read, move || download_free_space(&cfg), |r| Completion::FreeSpaceRefresh(r.unwrap_or(-1)));
    }

    pub(super) fn spawn(&mut self, job: impl Future<Output = Completion> + Send + 'static) -> Result<(), EngineError> {
        self.reserve()?;
        let tx = self.completion.clone();
        self.tasks.spawn(async move { let _ = tx.try_send(job.await); }).map_err(io::Error::other)?;
        self.pending += 1;
        Ok(())
    }

    pub(super) fn disk<T: Send + 'static>(
        &mut self,
        kind: DiskJobKind,
        job: impl FnOnce() -> T + Send + 'static,
        reply: impl FnOnce(Result<T, EngineError>) -> Completion + Send + 'static,
    ) -> Result<(), EngineError> {
        self.reserve()?;
        let rx = self.disk.try_submit(kind, job).map_err(busy)?;
        self.spawn(async move { reply(rx.await.map_err(|e| EngineError::from(io::Error::other(e)))) })
    }

    /// Reserve a work slot and require free disk-pool capacity before a reply is moved.
    pub(super) fn admit(&mut self) -> Result<(), EngineError> { self.reserve()?; self.disk.has_capacity().then_some(()).ok_or_else(|| busy("disk pool is full")) }

    pub(super) fn reserve(&self) -> Result<(), EngineError> { (self.pending < WORK_CAPACITY).then_some(()).ok_or_else(|| busy("session work queue is full")) }
}

#[derive(Default)]
pub(super) enum VerifySlot {
    #[default]
    Idle,
    Running(TorrentId, f64),
    Paused(TorrentId, u64, Box<VerifyWork>),
}

pub(super) struct VerifyCompletion {
    pub(super) id: TorrentId,
    pub(super) generation: u64,
    pub(super) result: Result<(Option<Box<VerifyWork>>, VerifyStep), EngineError>,
}

pub(super) struct VerifyWork {
    pub(super) target: VerifyTarget,
    pub(super) cursor: VerifyCursor,
    pub(super) files: OpenFiles,
    pub(super) buf: Vec<u8>,
}

impl VerifyWork {
    pub(super) fn progress(&self) -> f64 { self.cursor.progress(&self.target) }
}

pub(super) fn download_free_space(config: &crate::session::EngineConfig) -> i64 {
    let Some(dir) = config.raw_settings.get("download_dir").and_then(Value::as_str).filter(|p| !p.is_empty()) else { return -1; };
    crate::session::cmd_torrent::free_space(config, std::path::Path::new(dir))
        .ok().and_then(|v| v.get("size_bytes").and_then(Value::as_u64)).map_or(-1, |n| i64::try_from(n).unwrap_or(i64::MAX))
}

impl VerifySlot {
    pub(super) fn progress(&self, id: TorrentId) -> f64 {
        match self {
            Self::Running(rid, p) if *rid == id => p.clamp(0.0, 1.0),
            Self::Paused(pid, _, w) if *pid == id => w.cursor.progress(&w.target).clamp(0.0, 1.0),
            _ => 0.0,
        }
    }
}

impl super::SessionActor {
    /// Verify pre-existing files for freshly installed metadata, keeping the start intent.
    pub(super) fn verify_installed(&mut self, id: TorrentId, now: i64) {
        let torrents = &mut self.inbox.state.torrents;
        let auto = torrents.torrents.get(&id).map(|e| e.flags.start_when_stable);
        if torrents.request_verify(id, now).is_ok() {
            if let (Some(auto), Some(e)) = (auto, torrents.torrents.get_mut(&id)) { e.flags.start_when_stable = auto; }
            let _ = self.start_verify();
        }
    }
}
