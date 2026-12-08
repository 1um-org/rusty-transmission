//! Watch-directory ingestion with descriptor-relative acquisition and finalization.

use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::future::Future;
use std::io;
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};
use std::pin::Pin;

use nix::sys::stat::FileStat;
use serde_json::Value;
use tokio::sync::watch;
use tr_engine::{EngineConfig, EngineError, EngineHandle, EngineHandleError};

use crate::rpc::BoundRpcServer;

#[path = "watchdir_backend.rs"]
mod watchdir_backend;
#[path = "watchdir_err.rs"]
mod watchdir_err;
#[path = "watchdir_input.rs"]
mod watchdir_input;

#[cfg(test)]
mod cache_tests;
#[cfg(test)]
mod dup_tests;

use watchdir_backend::Backend;
use watchdir_err::{IngestError, is_transient};
#[cfg(test)]
use watchdir_err::{MAX_FAILED_ENTRIES, record_failed_key};
use watchdir_input::{
    FailKey, Input, Prepared, ScannedDir, fail_key, finalize, open_directory, prepare, scan_dir,
};
#[cfg(test)]
use watchdir_input::{regular, unchanged};

const MIN_FAILED_CAPACITY: usize = 64;

type BlockingScan =
    Pin<Box<dyn Future<Output = io::Result<Result<ScannedDir, EngineError>>> + Send>>;

pub struct Watchdir {
    dir: OwnedFd,
    path: PathBuf,
    strict: bool,
    force_generic: bool,
    trash: bool,
    trash_rx: Option<watch::Receiver<bool>>,
    backend: Backend,
    initial: bool,
    retry: bool,
    failed: HashMap<OsString, FailKey>,
    inflight_scan: Option<BlockingScan>,
    scan_spawns: usize,
    added_delta: u64,
    errors_delta: u64,
}

impl Watchdir {
    pub fn from_config(config: &EngineConfig) -> Result<Option<Self>, EngineError> {
        let settings = &config.raw_settings;
        let flag = |key| settings.get(key).and_then(Value::as_bool).unwrap_or(false);
        if !flag("watch_dir_enabled") {
            return Ok(None);
        }
        let Some(path) = settings
            .get("watch_dir")
            .and_then(Value::as_str)
            .filter(|path| !path.is_empty())
        else {
            return Ok(None);
        };
        let path = Path::new(path);
        let strict = config.profile.is_strict();
        if strict {
            config.roots.validate(path)?;
        }
        let force_generic = flag("watch_dir_force_generic");
        let dir = open_directory(path, strict)?;
        let backend = Backend::new(&dir, force_generic);
        Ok(Some(Self {
            dir,
            path: path.to_path_buf(),
            strict,
            force_generic,
            trash: flag("trash_original_torrent_files"),
            trash_rx: None,
            backend,
            initial: true,
            retry: false,
            failed: HashMap::new(),
            inflight_scan: None,
            scan_spawns: 0,
            added_delta: 0,
            errors_delta: 0,
        }))
    }

    /// Wait for one scan and process available inputs.
    pub async fn next(&mut self, engine: &EngineHandle) -> Result<(), EngineError> {
        if self.inflight_scan.is_none() && !std::mem::take(&mut self.initial) {
            self.backend.wait(self.retry).await;
        }
        self.retry = true;
        self.retry = self.scan(engine).await?;
        Ok(())
    }

    pub(crate) fn take_telemetry(&mut self) -> (u64, u64) {
        (
            std::mem::take(&mut self.added_delta),
            std::mem::take(&mut self.errors_delta),
        )
    }

    pub(crate) fn bind_trash(&mut self) -> watch::Sender<bool> {
        let (tx, rx) = watch::channel(self.trash);
        self.trash_rx = Some(rx);
        tx
    }

    fn effective_trash(&self) -> bool {
        self.trash_rx.as_ref().map_or(self.trash, |rx| *rx.borrow())
    }

    #[doc(hidden)]
    pub fn failed_stats(&self) -> (usize, usize) {
        (self.failed.len(), self.failed.capacity())
    }
    #[doc(hidden)]
    pub fn scan_spawns(&self) -> usize {
        self.scan_spawns
    }
    #[doc(hidden)]
    pub fn retry_pending(&self) -> bool {
        self.retry
    }

    #[cfg(test)]
    pub(super) fn trash(&self) -> bool {
        self.effective_trash()
    }

    #[cfg(test)]
    pub(super) fn is_generic(&self) -> bool {
        matches!(self.backend, Backend::Poll(_))
    }

    async fn poll_dir(&mut self) -> Result<ScannedDir, EngineError> {
        if self.inflight_scan.is_none() {
            let dir = self.dir.try_clone()?;
            let (path, strict) = (self.path.clone(), self.strict);
            self.scan_spawns = self.scan_spawns.saturating_add(1);
            self.inflight_scan = Some(Box::pin(BoundRpcServer::run_blocking(move || {
                scan_dir(&dir, &path, strict)
            })));
        }
        let Some(scan_fut) = self.inflight_scan.as_mut() else {
            return Err(io::Error::other("missing watchdir scan").into());
        };
        let raw = scan_fut.await;
        self.inflight_scan = None;
        raw.map_err(EngineError::from)?
    }

    async fn scan(&mut self, engine: &EngineHandle) -> Result<bool, EngineError> {
        let scanned = match self.poll_dir().await {
            Ok(scanned) => scanned,
            Err(error) => {
                log::warn!("Watchdir scan failed, will retry: {error}");
                self.errors_delta = self.errors_delta.saturating_add(1);
                return Ok(true);
            }
        };
        if let Some(new_dir) = scanned.reopened {
            self.dir = new_dir;
            self.backend = Backend::new(&self.dir, self.force_generic);
            self.failed.clear();
        }
        if !self.failed.is_empty() {
            let present: HashSet<&OsStr> = scanned
                .entries
                .iter()
                .map(|(name, _)| name.as_os_str())
                .collect();
            self.failed
                .retain(|name, _| present.contains(name.as_os_str()));
        }
        self.shrink_failed();
        let mut retry = false;
        for (name, kind) in scanned.entries {
            match self.ingest(&name, kind, engine).await {
                Ok(Some(added)) => {
                    if added {
                        self.added_delta = self.added_delta.saturating_add(1);
                    }
                    self.failed.remove(&name);
                }
                Ok(None) => {}
                Err(boxed) => {
                    let IngestError {
                        error,
                        stat,
                        permanent_finalize,
                    } = *boxed;
                    if EngineHandleError::from_engine_error(&error)
                        == Some(EngineHandleError::Closed)
                    {
                        self.shrink_failed();
                        return Err(error);
                    }
                    self.errors_delta = self.errors_delta.saturating_add(1);
                    if permanent_finalize {
                        log::warn!(
                            "Watchdir could not finalize {}: {error}; skipping until file changes",
                            name.to_string_lossy()
                        );
                        let _ = self.record_failure(name, stat);
                    } else if is_transient(&error) || self.record_failure(name, stat) {
                        retry = true;
                    }
                }
            }
        }
        self.shrink_failed();
        Ok(retry)
    }

    fn record_failure(&mut self, name: OsString, stat: Option<FileStat>) -> bool {
        let Some(stat) = stat else {
            return true;
        };
        watchdir_err::record_failed_key(&mut self.failed, name, fail_key(&stat))
    }

    fn shrink_failed(&mut self) {
        if self.failed.is_empty() {
            if self.failed.capacity() > 0 {
                self.failed.shrink_to(0);
            }
        } else {
            let floor = self.failed.len().max(MIN_FAILED_CAPACITY);
            if self.failed.capacity() > floor.saturating_mul(4) {
                self.failed.shrink_to(floor);
            }
        }
    }

    /// `Some(true)` = newly added, `Some(false)` = duplicate, `None` = skipped.
    async fn ingest(
        &self,
        name: &OsStr,
        kind: Input,
        engine: &EngineHandle,
    ) -> Result<Option<bool>, Box<IngestError>> {
        let box_io = |e: io::Error, s| IngestError::new(EngineError::from(e), s);
        let dir = self.dir.try_clone().map_err(|e| box_io(e, None))?;
        let (entry_name, strict, cached) =
            (name.to_owned(), self.strict, self.failed.get(name).copied());
        let Some(Prepared { before, arguments }) =
            BoundRpcServer::run_blocking(move || prepare(&dir, &entry_name, kind, strict, cached))
                .await
                .map_err(|e| box_io(e, None))?
                .map_err(|boxed| {
                    let (error, stat) = *boxed;
                    IngestError::new(error, stat)
                })?
        else {
            return Ok(None);
        };
        let result = engine
            .torrent_add_synced(arguments)
            .await
            .map_err(|e| IngestError::new(e, Some(before)))?;
        let added = if result.get("torrent_added").is_some() {
            true
        } else if result.get("torrent_duplicate").is_some() {
            false
        } else {
            return Err(box_io(
                io::Error::other("missing watchdir add result"),
                Some(before),
            ));
        };
        let dir = self.dir.try_clone().map_err(|e| box_io(e, Some(before)))?;
        let (entry_name, trash) = (name.to_owned(), self.effective_trash());
        BoundRpcServer::run_blocking(move || finalize(&dir, &entry_name, &before, strict, trash))
            .await
            .map_err(|e| box_io(e, Some(before)))?
            .map_err(|e| IngestError::from_finalize(e, before))
            .map(|()| Some(added))
    }
}
