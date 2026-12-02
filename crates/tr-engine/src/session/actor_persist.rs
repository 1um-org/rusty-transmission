//! Send snapshots and verify chunks to the disk worker pool.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::future::Future;
use std::io;

use tokio::sync::{mpsc, oneshot};
use tokio::time::{Instant, timeout_at};
use tr_codec::resume::{encode, resume_filename};

use crate::disk::DiskJobKind;
use crate::disk::lock::{ConfigLock, write_state_atomic};
use crate::error::EngineError;
use crate::peer::{BlockRequest, PeerConnectionId};
use crate::session::shutdown::{CacheLayout, ShutdownIo, close_session_with_dns};
use crate::session::{CloseReport, Reply, settings};
use crate::torrent::TorrentId;
use crate::torrent::queue::QUEUE_FILENAME;

use super::actor_fetch::HttpWork;
use super::{SessionActor, WORK_CAPACITY, busy};
use crate::spawner::{DiskPool, DnsProcPool, ReactorTasks};

pub(super) struct SaveCompletion {
    returned: Option<Reply<()>>,
    result: Result<(), EngineError>,
}

impl SessionActor {
    pub(super) fn save_state(&mut self, reply: &mut Option<Reply<()>>) -> Result<(), EngineError> {
        if self.work.saving {
            return Err(busy("state save already pending"));
        }
        self.work.reserve()?;
        if self.inbox.state.settings_dirty {
            settings::save(&self.inbox.config, &self.lock, &self.inbox.seams.env)?;
            self.inbox.state.settings_dirty = false;
        }
        self.snapshot_state(reply)?;
        self.work.saving = true;
        Ok(())
    }

    fn snapshot_state(&mut self, returned: &mut Option<Reply<()>>) -> Result<(), EngineError> {
        let state = &self.inbox.state;
        let config = state.dirs.config.try_clone()?;
        let resumes = state.dirs.resume.try_clone()?;
        let style = settings::save_style(&self.inbox.seams.env);
        let names: BTreeMap<_, _> = state
            .torrents
            .torrents
            .iter()
            .map(|(&id, entry)| (id, entry.store_filename()))
            .collect();
        let queue = state
            .torrents
            .queue
            .to_json_string(|id| names.get(&id).map(String::as_str))?;
        let groups = state.bandwidth.encode_groups().map_err(io::Error::other)?;
        let stats = state.stats.snapshot(&self.inbox.seams.clock).encode()?;
        let resume: Vec<_> = state
            .torrents
            .torrents
            .values()
            .filter(|entry| entry.flags.dirty_resume || entry.torrent.dirty)
            .map(|entry| {
                (
                    resume_filename(&entry.torrent.info_hash),
                    encode(&entry.snapshot_resume(), style),
                )
            })
            .collect();
        let returned = returned.take();
        self.work.disk(
            DiskJobKind::DurableWrite,
            move || -> Result<(), EngineError> {
                write_state_atomic(&config, QUEUE_FILENAME, queue.as_bytes(), false)?;
                write_state_atomic(&config, "bandwidth-groups.json", groups.as_bytes(), false)?;
                write_state_atomic(&config, "stats.json", stats.as_bytes(), false)?;
                for (name, bytes) in resume {
                    write_state_atomic(&resumes, &name, &bytes, false)?;
                }
                Ok(())
            },
            |result| {
                super::Completion::Save(SaveCompletion {
                    returned,
                    result: result.and_then(std::convert::identity),
                })
            },
        )
    }

    pub(super) fn finish_save(&mut self, finished: SaveCompletion) {
        self.work.saving = false;
        if let Some(returned) = finished.returned {
            let _ = returned.send(finished.result);
        } else if let Err(error) = finished.result {
            log::warn!("Periodic session save failed: {error}");
        }
    }

    pub(super) async fn settle_jobs(&mut self, deadline: Instant) {
        self.work.closing = true;
        self.work.http_queue.clear();
        self.network.local.cancel_portmap();
        if let Some(abort) = self.work.http_abort.take() {
            let _ = abort.send(());
        }
        while self.work.dns.is_none()
            || self.work.pending_moves != 0
            || self.work.reloading_blocklist
            || !self.work.pending_adds.is_empty()
            || !self.work.torrent_jobs.is_empty()
            || self.work.saving
            || self.network.local.portmap_busy()
        {
            self.work.disk.pump();
            let Ok(Some(event)) = timeout_at(deadline, self.work.completed.recv()).await else {
                break;
            };
            self.work.pending = self.work.pending.saturating_sub(1);
            self.on_completion(event);
        }
    }
    pub(super) async fn shutdown(mut self, lock: &ConfigLock, deadline: Instant) -> CloseReport {
        self.settle_jobs(deadline).await;
        let stopped = self.prepare_stopped();
        let SessionActor {
            inbox,
            mut network,
            mut work,
            ..
        } = self;
        drop(inbox.commands);
        let peers = super::actor_local::shutdown_peers(&network);
        let _ = timeout_at(deadline, network.handshakes.shutdown()).await;
        let Some(dns) = work.dns.take() else {
            return CloseReport {
                timed_out: true,
                ..CloseReport::default()
            };
        };
        let io = ShutdownIo {
            disk: work.disk,
            dns,
            dht: network.discovery.dht.take(),
            portmap: network.discovery.portmap.take(),
            tasks: network.tasks,
            peers,
            layouts: network.layouts,
            may_write_config: true,
        };
        close_session_with_dns(
            inbox.state,
            &inbox.config,
            &inbox.seams,
            lock,
            io,
            deadline,
            async move |active, dns| stopped.run(active, dns, network.udp).await,
        )
        .await
    }
}

pub(super) enum Completion {
    Settings(Box<super::actor_settings::SettingsDone>),
    Dial(Box<super::actor_dial::DialDone>),
    Metadata(Box<super::actor_metadata::MetadataDiskDone>),
    WireDisk(Box<super::actor_transfer::WireDiskDone>),
    Local(Box<super::actor_local::LocalCompletion>),
    AddRequest(
        Reply<tr_codec::json::Value>,
        Result<Box<crate::session::cmd_torrent::AddRequest>, EngineError>,
    ),
    TorrentDisk(Box<super::actor_mutation::DiskDone>),
    Add(
        tr_codec::InfoHash,
        Reply<tr_codec::json::Value>,
        Result<Box<crate::session::cmd_torrent::PreparedAdd>, EngineError>,
    ),
    Blocklist(
        super::actor_reload::BlocklistReply,
        Result<crate::discovery::blocklist::Blocklist, EngineError>,
    ),
    Http(Box<super::actor_fetch::HttpDone>),
    Metainfo(
        Box<crate::session::cmd_torrent::AddRequest>,
        Reply<tr_codec::json::Value>,
        Result<Vec<u8>, EngineError>,
    ),
    Move(
        Vec<crate::session::cmd_torrent::MoveTicket>,
        Reply<tr_codec::json::Value>,
        Result<Vec<crate::session::cmd_torrent::MoveResult>, EngineError>,
    ),
    Save(SaveCompletion),
    Space(
        Reply<tr_codec::json::Value>,
        Result<tr_codec::json::Value, EngineError>,
    ),
    Upload(
        crate::peer::PeerConnectionId,
        crate::peer::BlockRequest,
        Result<bytes::Bytes, EngineError>,
    ),
    Verify(super::actor_verify::VerifyCompletion),
    ResolvedTracker(Box<super::actor_discovery::ResolvedTracker>),
    Layout(TorrentId, u64, Result<CacheLayout, EngineError>),
}

pub(super) struct Work {
    pub(super) disk: DiskPool,
    pub(super) dns: Option<DnsProcPool>,
    pub(super) http_queue: VecDeque<HttpWork>,
    pub(super) webseeds: crate::session::timers::WebseedState,
    pub(super) upload_queue: VecDeque<(PeerConnectionId, TorrentId, BlockRequest)>,
    pub(super) pending_pieces: BTreeMap<TorrentId, Vec<u32>>,
    pub(super) http_abort: Option<oneshot::Sender<()>>,
    pub(super) closing: bool,
    pub(super) tasks: ReactorTasks<()>,
    pub(super) completion: mpsc::Sender<Completion>,
    pub(super) completed: mpsc::Receiver<Completion>,
    pub(super) pending: usize,
    pub(super) pending_moves: usize,
    pub(super) reloading_blocklist: bool,
    pub(super) blocklist_updates: usize,
    pub(super) torrent_jobs: BTreeSet<TorrentId>,
    pub(super) pending_adds: BTreeSet<tr_codec::InfoHash>,
    pub(super) verifying: Option<(TorrentId, u64)>,
    pub(super) saving: bool,
    pub(super) free_space: i64,
}

impl Work {
    pub(super) fn new() -> Self {
        let (completion, completed) = mpsc::channel(WORK_CAPACITY);
        Self {
            disk: DiskPool::new(WORK_CAPACITY),
            dns: Some(DnsProcPool::new(WORK_CAPACITY)),
            http_queue: VecDeque::new(),
            webseeds: crate::session::timers::WebseedState::default(),
            upload_queue: VecDeque::new(),
            pending_pieces: BTreeMap::new(),
            http_abort: None,
            closing: false,
            tasks: ReactorTasks::default(),
            completion,
            completed,
            pending: 0,
            pending_moves: 0,
            reloading_blocklist: false,
            blocklist_updates: 0,
            torrent_jobs: BTreeSet::new(),
            pending_adds: BTreeSet::new(),
            verifying: None,
            saving: false,
            free_space: 0,
        }
    }

    pub(super) fn spawn(
        &mut self,
        job: impl Future<Output = Completion> + Send + 'static,
    ) -> Result<(), EngineError> {
        self.reserve()?;
        let tx = self.completion.clone();
        self.tasks
            .spawn(async move {
                let result = job.await;
                let _ = tx.try_send(result);
            })
            .map_err(io::Error::other)?;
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
        self.spawn(
            async move { reply(rx.await.map_err(|e| EngineError::from(io::Error::other(e)))) },
        )
    }

    pub(super) fn reserve(&self) -> Result<(), EngineError> {
        if self.pending < WORK_CAPACITY {
            Ok(())
        } else {
            Err(busy("session work queue is full"))
        }
    }
}
