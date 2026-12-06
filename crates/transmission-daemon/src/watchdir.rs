//! Watch-directory ingestion with descriptor-relative acquisition and finalization.

use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::future::Future;
use std::io;
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};
use std::pin::Pin;

use nix::sys::stat::{FileStat, SFlag};
use serde_json::Value;
use tokio::sync::watch;
use tr_engine::{EngineConfig, EngineError, EngineHandle, EngineHandleError, TorrentError};

use crate::rpc::BoundRpcServer;

#[path = "watchdir_backend.rs"]
mod watchdir_backend;
#[path = "watchdir_input.rs"]
mod watchdir_input;

#[cfg(test)]
mod cache_tests;

use watchdir_backend::Backend;
use watchdir_input::{Input, Prepared, ScannedDir, finalize, open_directory, prepare, scan_dir};

const MAX_FAILED_ENTRIES: usize = 4_096;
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

    #[cfg(test)]
    pub(crate) fn set_trash(&mut self, trash: bool) {
        self.trash = trash;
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
                Ok(true) => {
                    self.failed.remove(&name);
                }
                Ok(false) => {}
                Err(boxed) => {
                    let (error, stat) = *boxed;
                    if EngineHandleError::from_engine_error(&error)
                        == Some(EngineHandleError::Closed)
                    {
                        self.shrink_failed();
                        return Err(error);
                    }
                    if is_transient(&error) || self.record_failure(name, stat) {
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
        let key = fail_key(&stat);
        if let Some(existing) = self.failed.get_mut(&name) {
            *existing = key;
            return false;
        }
        while self.failed.len() >= MAX_FAILED_ENTRIES {
            let Some(evict) = self.failed.keys().next().cloned() else {
                break;
            };
            self.failed.remove(&evict);
        }
        self.failed.insert(name, key);
        true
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

    async fn ingest(
        &self,
        name: &OsStr,
        kind: Input,
        engine: &EngineHandle,
    ) -> Result<bool, Box<(EngineError, Option<FileStat>)>> {
        let box_io = |e: io::Error, s| Box::new((EngineError::from(e), s));
        let dir = self.dir.try_clone().map_err(|e| box_io(e, None))?;
        let (entry_name, strict, cached) =
            (name.to_owned(), self.strict, self.failed.get(name).copied());
        let Some(Prepared { before, arguments }) =
            BoundRpcServer::run_blocking(move || prepare(&dir, &entry_name, kind, strict, cached))
                .await
                .map_err(|e| box_io(e, None))??
        else {
            return Ok(false);
        };
        let result = engine
            .torrent_add_synced(arguments)
            .await
            .map_err(|e| Box::new((e, Some(before))))?;
        if result.get("torrent_added").is_none() && result.get("torrent_duplicate").is_none() {
            return Err(box_io(
                io::Error::other("missing watchdir add result"),
                Some(before),
            ));
        }
        let dir = self.dir.try_clone().map_err(|e| box_io(e, Some(before)))?;
        let (entry_name, trash) = (name.to_owned(), self.effective_trash());
        BoundRpcServer::run_blocking(move || finalize(&dir, &entry_name, &before, strict, trash))
            .await
            .map_err(|e| box_io(e, Some(before)))?
            .map_err(|e| Box::new((e, Some(before))))
            .map(|()| true)
    }
}

fn regular(stat: &FileStat, strict: bool) -> bool {
    SFlag::from_bits_truncate(stat.st_mode) == SFlag::S_IFREG && (!strict || stat.st_nlink == 1)
}

fn unchanged(before: &FileStat, after: &FileStat) -> bool {
    before.st_dev == after.st_dev
        && before.st_ino == after.st_ino
        && before.st_nlink == after.st_nlink
        && before.st_size == after.st_size
        && before.st_mtime == after.st_mtime
        && before.st_mtime_nsec == after.st_mtime_nsec
        && before.st_ctime == after.st_ctime
        && before.st_ctime_nsec == after.st_ctime_nsec
}

type FailKey = (i128, i128, i128);

fn fail_key(stat: &FileStat) -> FailKey {
    (
        i128::from(stat.st_mtime),
        i128::from(stat.st_mtime_nsec),
        i128::from(stat.st_size),
    )
}

/// Transient I/O and back-pressure errors retry; only permanent codec/parse/path errors are cached.
fn is_transient(error: &EngineError) -> bool {
    matches!(
        error,
        EngineError::Io(io) if io.get_ref().and_then(|s| s.downcast_ref::<TorrentError>()).is_none()
    )
}
