//! Session command and reactor ownership contracts.

pub mod init;
pub mod listeners;
pub mod mediators;
pub mod on_io;
pub mod on_peer;
pub mod scripts;
pub mod settings;
pub mod shutdown;
pub mod timers;

#[cfg(test)]
mod session_core_tests;

use std::io;
use std::path::PathBuf;
use std::time::Duration;

use tokio::sync::{broadcast, mpsc, oneshot, watch};
use tokio::time::Instant;
use tr_codec::json::Value;

use crate::disk::lock::ConfigLock;
use crate::error::EngineError;
use crate::log::{LogEntry, LogRing};
use crate::seams::{EngineSeams, PrivacyProfile, StorageRoots, load_local_zone};
use crate::view::{
    TorrentGetIds, TorrentGetMode, TorrentGetPage, TorrentGetReq, TorrentGetResult, ViewCursor,
};

pub const ENGINE_COMMAND_CAPACITY: usize = 64;
pub const ENGINE_EVENT_CAPACITY: usize = 64;
pub const MAX_CLOSE_TIME: Duration = Duration::from_secs(8);

/// Validated configuration. Raw settings retain daemon keys, including secrets.
#[derive(Clone)]
pub struct EngineConfig {
    pub raw_settings: Value,
    pub config_dir: PathBuf,
    pub profile: PrivacyProfile,
    pub roots: StorageRoots,
    pub allow_scripts: bool,
    pub hook_root: Option<PathBuf>,
    pub allow_private_fetch: bool,
    pub allow_any_fetch_target: bool,
    pub allowed_redirect_origins: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorrentAction {
    Start,
    StartNow,
    Stop,
    Verify,
    Reannounce,
    MoveTop,
    MoveUp,
    MoveDown,
    MoveBottom,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineEvent {
    TorrentAdded(u32),
    TorrentChanged(u32),
    TorrentRemoved(u32),
    SessionChanged,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum EngineHandleError {
    #[error("engine command queue is full")]
    Busy,
    #[error("engine command channel is closed")]
    Closed,
}

impl EngineHandleError {
    pub fn from_engine_error(error: &EngineError) -> Option<Self> {
        let EngineError::Io(error) = error else {
            return None;
        };
        error.get_ref()?.downcast_ref::<Self>().copied()
    }
}

impl From<EngineHandleError> for EngineError {
    fn from(error: EngineHandleError) -> Self {
        let kind = match error {
            EngineHandleError::Busy => io::ErrorKind::WouldBlock,
            EngineHandleError::Closed => io::ErrorKind::BrokenPipe,
        };
        io::Error::new(kind, error).into()
    }
}

pub type Reply<T> = oneshot::Sender<Result<T, EngineError>>;

pub enum EngineCommand {
    LoadTorrents(bool, Reply<usize>),
    TorrentAdd(Value, Reply<Value>),
    TorrentGet(TorrentGetReq, TorrentGetMode, Reply<TorrentGetPage>),
    TorrentSet(Value, Reply<Value>),
    TorrentAction(TorrentGetIds, TorrentAction, Reply<Value>),
    TorrentRemove(Value, Reply<Value>),
    TorrentSetLocation(Value, Reply<Value>),
    TorrentRenamePath(Value, Reply<Value>),
    SessionGet(Option<Vec<String>>, Reply<Value>),
    SessionSet(Value, Reply<Value>),
    SessionStats(Reply<Value>),
    GroupGet(Option<Vec<String>>, Reply<Value>),
    GroupSet(Value, Reply<Value>),
    BlocklistUpdate(Reply<Value>),
    PortTest(Value, Reply<Value>),
    FreeSpace(PathBuf, Reply<Value>),
    Reload(EngineConfig, Reply<()>),
    Settings(Reply<Value>),
    SaveState(Reply<()>),
    DrainLog(Reply<Vec<LogEntry>>),
}

#[derive(Clone)]
pub struct EngineHandle(mpsc::Sender<EngineCommand>);

macro_rules! forward_commands {
    ($($method:ident($($arg:ident: $arg_type:ty),*) -> $output:ty => $variant:ident;)*) => {
        $(pub async fn $method(&self, $($arg: $arg_type),*) -> Result<$output, EngineError> {
            self.call(|reply| EngineCommand::$variant($($arg,)* reply)).await
        })*
    };
}

impl EngineHandle {
    pub fn channel() -> (Self, mpsc::Receiver<EngineCommand>) {
        let (tx, rx) = mpsc::channel(ENGINE_COMMAND_CAPACITY);
        (Self(tx), rx)
    }

    async fn call<T>(
        &self,
        command: impl FnOnce(Reply<T>) -> EngineCommand,
    ) -> Result<T, EngineError> {
        let (tx, rx) = oneshot::channel();
        self.0.try_send(command(tx)).map_err(|error| match error {
            mpsc::error::TrySendError::Full(_) => EngineHandleError::Busy,
            mpsc::error::TrySendError::Closed(_) => EngineHandleError::Closed,
        })?;
        rx.await.map_err(|_| EngineHandleError::Closed)?
    }

    pub async fn torrent_get(&self, req: TorrentGetReq) -> Result<TorrentGetResult, EngineError> {
        let mut cursor = ViewCursor::new(&req);
        loop {
            let page = self
                .call(|reply| EngineCommand::TorrentGet(req.clone(), cursor.mode(), reply))
                .await?;
            if let Some(result) = cursor.accept(page)? {
                return Ok(result);
            }
        }
    }

    forward_commands! {
        load_torrents(paused: bool) -> usize => LoadTorrents;
        torrent_add(args: Value) -> Value => TorrentAdd;
        torrent_set(args: Value) -> Value => TorrentSet;
        torrent_action(ids: TorrentGetIds, action: TorrentAction) -> Value => TorrentAction;
        torrent_remove(args: Value) -> Value => TorrentRemove;
        torrent_set_location(args: Value) -> Value => TorrentSetLocation;
        torrent_rename_path(args: Value) -> Value => TorrentRenamePath;
        session_get(fields: Option<Vec<String>>) -> Value => SessionGet;
        session_set(args: Value) -> Value => SessionSet;
        session_stats() -> Value => SessionStats;
        group_get(names: Option<Vec<String>>) -> Value => GroupGet;
        group_set(args: Value) -> Value => GroupSet;
        blocklist_update() -> Value => BlocklistUpdate;
        port_test(args: Value) -> Value => PortTest;
        free_space(path: PathBuf) -> Value => FreeSpace;
        reload(config: EngineConfig) -> () => Reload;
        settings() -> Value => Settings;
        save_state() -> () => SaveState;
        drain_log() -> Vec<LogEntry> => DrainLog;
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CloseReport {
    pub elapsed: Duration,
    pub timed_out: bool,
    pub torrents_saved: usize,
    pub dht_saved: bool,
    pub stats_saved: bool,
    pub portmap_unmapped: bool,
    pub disk_pool_drained: bool,
    pub dns_proc_dropped_queued: usize,
    pub dns_proc_stalled_active: usize,
}

pub struct EngineInbox {
    pub config: EngineConfig,
    pub state: init::StartupState,
    pub seams: EngineSeams,
    pub commands: mpsc::Receiver<EngineCommand>,
    pub events: broadcast::Sender<EngineEvent>,
    pub failure: watch::Sender<Option<String>>,
    pub close: oneshot::Receiver<Instant>,
}

pub struct Engine {
    handle: EngineHandle,
    log: LogRing,
    events: broadcast::Sender<EngineEvent>,
    died: watch::Receiver<Option<String>>,
    close: oneshot::Sender<Instant>,
    inbox: Option<EngineInbox>,
    lock: ConfigLock,
}

impl Engine {
    pub async fn start(
        mut cfg: EngineConfig,
        seams: EngineSeams,
        lock: ConfigLock,
    ) -> Result<Self, EngineError> {
        settings::normalize(&mut cfg.raw_settings)?;
        let state = init::StartupState::load(&cfg, &seams)?;
        let log = LogRing::new(load_local_zone(&seams.env), None);
        let (handle, commands) = EngineHandle::channel();
        let (events, _) = broadcast::channel(ENGINE_EVENT_CAPACITY);
        let (failure, died) = watch::channel(None);
        let (close, shutdown) = oneshot::channel();
        let inbox = EngineInbox {
            config: cfg,
            state,
            seams,
            commands,
            events: events.clone(),
            failure,
            close: shutdown,
        };
        Ok(Self {
            handle,
            log,
            events,
            died,
            close,
            inbox: Some(inbox),
            lock,
        })
    }

    /// Transfer the receiving ends and startup configuration to the reactor once.
    pub fn take_inbox(&mut self) -> Option<EngineInbox> {
        self.inbox.take()
    }

    pub fn handle(&self) -> EngineHandle {
        self.handle.clone()
    }

    pub fn log_ring(&self) -> LogRing {
        self.log.clone()
    }

    pub fn events(&self) -> broadcast::Receiver<EngineEvent> {
        self.events.subscribe()
    }

    pub fn died(&self) -> watch::Receiver<Option<String>> {
        self.died.clone()
    }

    pub async fn close(self, deadline: Duration) -> (CloseReport, ConfigLock) {
        let deadline = Instant::now() + deadline.min(MAX_CLOSE_TIME);
        let _ = self.close.send(deadline);
        let report = if let Some(inbox) = self.inbox {
            drop(inbox.commands);
            shutdown::close_session(
                inbox.state,
                &inbox.config,
                &inbox.seams,
                &self.lock,
                shutdown::ShutdownIo::default(),
                deadline,
                |_| std::future::ready(()),
            )
            .await
        } else {
            CloseReport::default()
        };
        (report, self.lock)
    }
}
