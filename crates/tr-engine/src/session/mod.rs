//! Session command and reactor ownership contracts.

mod actor;
mod cmd_torrent;
pub mod init;
mod io_faults;
mod layout_queue;
pub mod listeners;
pub mod mediators;
pub mod on_io;
pub mod on_peer;
mod peer_sockets;
mod peer_strikes;
pub mod scripts;
pub mod settings;
pub mod shutdown;
pub mod timers;

#[cfg(test)]
mod session_core_tests;
#[cfg(test)]
mod session_tests;

use std::{io, path::PathBuf, time::Duration};

use tokio::sync::{broadcast, mpsc, oneshot, watch};
use tokio::time::Instant;
use tr_codec::json::Value;

use crate::disk::lock::ConfigLock;
use crate::error::EngineError;
use crate::log::{LogEntry, LogRing};
use crate::seams::{EngineSeams, PrivacyProfile, StorageRoots};
use crate::spawner::ReactorTasks;
use crate::stats::telemetry::RpcTelemetrySnapshot;
use crate::view::{
    TorrentGetChunk, TorrentGetIds, TorrentGetMode, TorrentGetPage, TorrentGetReq,
    TorrentGetResult, ViewSelection,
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

#[derive(Clone)]
pub struct EngineHandle(mpsc::Sender<QueuedCommand>);

/// A command with the time it entered the mailbox.
pub type QueuedCommand = (std::time::Instant, EngineCommand);

macro_rules! define_commands {
    ($($method:ident($($arg:ident: $arg_type:ty),*) -> $output:ty => $variant:ident;)*) => {
        pub enum EngineCommand {
            TorrentGet(TorrentGetReq, TorrentGetMode, Reply<TorrentGetPage>),
            TelemetryJson(Box<RpcTelemetrySnapshot>, Reply<String>),
            $($variant($($arg_type,)* Reply<$output>),)*
        }

        impl EngineHandle {
            $(pub async fn $method(&self, $($arg: $arg_type),*) -> Result<$output, EngineError> {
                self.call(|reply| EngineCommand::$variant($($arg,)* reply)).await
            })*
        }
    };
}

define_commands! {
    load_torrents(paused: bool) -> usize => LoadTorrents;
    torrent_add(args: Value) -> Value => TorrentAdd;
    torrent_add_synced(args: Value) -> Value => TorrentAddSynced;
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
    note_previous_exit(code: u64) -> () => NotePreviousExit;
}

impl EngineHandle {
    pub fn channel() -> (Self, mpsc::Receiver<QueuedCommand>) {
        let (tx, rx) = mpsc::channel(ENGINE_COMMAND_CAPACITY);
        (Self(tx), rx)
    }
    async fn call<T>(&self, cmd: impl FnOnce(Reply<T>) -> EngineCommand) -> Result<T, EngineError> {
        let (tx, rx) = oneshot::channel();
        self.0
            .try_send((std::time::Instant::now(), cmd(tx)))
            .map_err(|error| match error {
                mpsc::error::TrySendError::Full(_) => EngineHandleError::Busy,
                mpsc::error::TrySendError::Closed(_) => EngineHandleError::Closed,
            })?;
        rx.await.map_err(|_| EngineHandleError::Closed)?
    }
    pub async fn torrent_get(&self, req: TorrentGetReq) -> Result<TorrentGetResult, EngineError> {
        let mut result = TorrentGetChunk::default();
        self.torrent_get_chunks(req, |chunk| {
            result.append(chunk);
            Ok::<(), EngineError>(())
        })
        .await?;
        Ok(result.finish())
    }

    /// Visits each projected chunk before requesting the next one. A visitor error stops paging.
    pub async fn torrent_get_chunks<E: From<EngineError>>(
        &self,
        req: TorrentGetReq,
        mut visit: impl FnMut(TorrentGetChunk) -> Result<(), E>,
    ) -> Result<(), E> {
        let mut selection = ViewSelection::new(&req);
        // Only the first page reads the IDs: move them there instead of copying them per page.
        let later = TorrentGetReq {
            ids: TorrentGetIds::default(),
            fields: req.fields.clone(),
            format: req.format,
        };
        let mut first = Some(req);
        loop {
            let req = first.take().unwrap_or_else(|| later.clone());
            let page = self
                .call(|reply| EngineCommand::TorrentGet(req, selection.mode(), reply))
                .await?;
            let (chunk, done) = selection.accept(page).map_err(EngineError::from)?;
            visit(chunk)?;
            if done {
                return Ok(());
            }
        }
    }
    pub async fn telemetry_json(&self, rpc: RpcTelemetrySnapshot) -> Result<String, EngineError> {
        self.call(|r| EngineCommand::TelemetryJson(Box::new(rpc), r))
            .await
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CloseReport {
    pub elapsed: Duration,
    pub timed_out: bool,
    pub torrents_saved: usize,
    pub stats_saved: bool,
    pub dht_saved: bool,
    pub portmap_unmapped: bool,
    pub disk_pool_drained: bool,
    pub dns_proc_dropped_queued: usize,
    pub dns_proc_stalled_active: usize,
}

pub struct EngineInbox {
    pub config: EngineConfig,
    pub state: init::StartupState,
    restored: std::collections::BTreeSet<crate::torrent::TorrentId>,
    pub seams: EngineSeams,
    pub commands: mpsc::Receiver<QueuedCommand>,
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
    task: ReactorTasks<actor::SessionActor>,
    lock: ConfigLock,
}

impl Engine {
    pub async fn start(
        cfg: EngineConfig,
        seams: EngineSeams,
        lock: ConfigLock,
    ) -> Result<Self, EngineError> {
        actor::spawn_actor(cfg, seams, lock)
    }
    pub fn config_lock(&self) -> &ConfigLock {
        &self.lock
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
        actor::close_actor(self, deadline, true).await
    }
    pub async fn close_without_saving(self, deadline: Duration) -> (CloseReport, ConfigLock) {
        actor::close_actor(self, deadline, false).await
    }
}
