//! Watch-directory ingestion with descriptor-relative acquisition and finalization.

use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::io;
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};

use nix::sys::stat::{FileStat, SFlag};
use serde_json::Value;
use tr_engine::{EngineConfig, EngineError, EngineHandle, EngineHandleError, TorrentError};

use crate::rpc::BoundRpcServer;

#[path = "watchdir_backend.rs"]
mod watchdir_backend;
#[path = "watchdir_input.rs"]
mod watchdir_input;

#[cfg(test)]
mod cache_tests;

use watchdir_backend::Backend;
use watchdir_input::{Input, Prepared, finalize, open_directory, prepare, scan_dir};

pub struct Watchdir {
    dir: OwnedFd,
    path: PathBuf,
    strict: bool,
    force_generic: bool,
    trash: bool,
    backend: Backend,
    initial: bool,
    retry: bool,
    failed: HashMap<OsString, FailKey>,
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
            backend,
            initial: true,
            retry: false,
            failed: HashMap::new(),
        }))
    }

    /// Wait for one scan and process available inputs. Dropping this future leaves inputs eligible for retry.
    pub async fn next(&mut self, engine: &EngineHandle) -> Result<(), EngineError> {
        if !std::mem::take(&mut self.initial) {
            self.backend.wait(self.retry).await;
        }
        self.retry = true;
        self.retry = self.scan(engine).await?;
        Ok(())
    }

    pub(crate) fn set_trash(&mut self, trash: bool) {
        self.trash = trash;
    }

    #[cfg(test)]
    pub(super) fn trash(&self) -> bool {
        self.trash
    }

    #[cfg(test)]
    pub(super) fn is_generic(&self) -> bool {
        matches!(self.backend, Backend::Poll(_))
    }

    async fn scan(&mut self, engine: &EngineHandle) -> Result<bool, EngineError> {
        let dir = match self.dir.try_clone() {
            Ok(dir) => dir,
            Err(error) => {
                log::warn!("Watchdir scan failed, will retry: {error}");
                return Ok(true);
            }
        };
        let path = self.path.clone();
        let strict = self.strict;
        let scanned = match BoundRpcServer::run_blocking(move || scan_dir(&dir, &path, strict))
            .await
            .map_err(EngineError::from)
            .and_then(|res| res)
        {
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
        let mut retry = false;
        let mut seen = HashSet::with_capacity(scanned.entries.len());
        for (name, kind) in scanned.entries {
            seen.insert(name.clone());
            if let Err(boxed) = self.ingest(&name, kind, engine).await {
                let (error, stat) = *boxed;
                if EngineHandleError::from_engine_error(&error) == Some(EngineHandleError::Closed) {
                    return Err(error);
                }
                if is_transient(&error) {
                    retry = true;
                    continue;
                }
                if stat.is_none_or(|stat| self.failed.insert(name, fail_key(&stat)).is_none()) {
                    retry = true;
                }
            }
        }
        self.failed.retain(|name, _| seen.contains(name));
        Ok(retry)
    }

    async fn ingest(
        &self,
        name: &OsStr,
        kind: Input,
        engine: &EngineHandle,
    ) -> Result<(), Box<(EngineError, Option<FileStat>)>> {
        let dir = self
            .dir
            .try_clone()
            .map_err(|e| Box::new((EngineError::from(e), None)))?;
        let entry_name = name.to_owned();
        let strict = self.strict;
        let cached_fail = self.failed.get(name).copied();
        let Some(Prepared { before, arguments }) = BoundRpcServer::run_blocking(move || {
            prepare(&dir, &entry_name, kind, strict, cached_fail)
        })
        .await
        .map_err(|e| Box::new((EngineError::from(e), None)))??
        else {
            return Ok(());
        };
        let result = engine
            .torrent_add_synced(arguments)
            .await
            .map_err(|e| Box::new((e, Some(before))))?;
        if result.get("torrent_added").is_none() && result.get("torrent_duplicate").is_none() {
            return Err(Box::new((
                io::Error::other("missing watchdir add result").into(),
                Some(before),
            )));
        }
        let dir = self
            .dir
            .try_clone()
            .map_err(|e| Box::new((EngineError::from(e), Some(before))))?;
        let entry_name = name.to_owned();
        let trash = self.trash;
        BoundRpcServer::run_blocking(move || finalize(&dir, &entry_name, &before, strict, trash))
            .await
            .map_err(|e| Box::new((EngineError::from(e), Some(before))))?
            .map_err(|e| Box::new((e, Some(before))))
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
    match error {
        EngineError::Io(io) => io
            .get_ref()
            .and_then(|source| source.downcast_ref::<TorrentError>())
            .is_none(),
        EngineError::Codec(_)
        | EngineError::PathEscape(_)
        | EngineError::InvalidUrl(_)
        | EngineError::PrivacyBlocked(_)
        | EngineError::ConfigCorrupt
        | EngineError::ConfigLockContended
        | EngineError::TlsCpuFloor
        | EngineError::ProxyRejected(_) => false,
    }
}
