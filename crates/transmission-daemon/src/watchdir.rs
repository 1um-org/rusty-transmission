//! Watch-directory ingestion with descriptor-relative acquisition and finalization.

use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io;
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path};

use nix::dir::Dir;
use nix::fcntl::{AT_FDCWD, AtFlags, OFlag, openat, renameat};
use nix::sys::stat::{FileStat, Mode, SFlag, fstat, fstatat};
use nix::unistd::{UnlinkatFlags, unlinkat};
use serde_json::Value;
use tr_codec::CodecError;
use tr_codec::wire::MAX_METADATA_SIZE;
use tr_engine::{EngineConfig, EngineError, EngineHandle, EngineHandleError};

#[path = "watchdir_backend.rs"]
mod watchdir_backend;
#[path = "watchdir_input.rs"]
mod watchdir_input;

#[cfg(test)]
mod cache_tests;

use watchdir_backend::Backend;
use watchdir_input::{Input, read_input};

pub struct Watchdir {
    dir: OwnedFd,
    strict: bool,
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
        let dir = open_directory(path, strict)?;
        let backend = Backend::new(&dir, flag("watch_dir_force_generic"));
        Ok(Some(Self {
            dir,
            strict,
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
        let entries = match Dir::openat(&self.dir, ".", directory_flags(), Mode::empty()) {
            Ok(entries) => entries,
            Err(error) => {
                log::warn!("Watchdir scan failed, will retry: {error}");
                return Ok(true);
            }
        };
        let mut retry = false;
        let mut seen = HashSet::new();
        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => {
                    log::warn!("Watchdir read failed, will retry: {error}");
                    return Ok(true);
                }
            };
            let name = OsStr::from_bytes(entry.file_name().to_bytes());
            let Some(kind) = Input::from_name(name) else {
                continue;
            };
            seen.insert(name.to_owned());
            if let Err(error) = self.ingest(name, kind, engine).await {
                if EngineHandleError::from_engine_error(&error) == Some(EngineHandleError::Closed) {
                    return Err(error);
                }
                if is_transient(&error) {
                    retry = true;
                    continue;
                }
                match self.stat(name) {
                    Ok(stat) => {
                        if self
                            .failed
                            .insert(name.to_owned(), fail_key(&stat))
                            .is_none()
                        {
                            retry = true;
                        }
                    }
                    Err(_) => retry = true,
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
    ) -> Result<(), EngineError> {
        let before = self.stat(name)?;
        if !regular(&before, self.strict) {
            return Ok(());
        }
        if self.failed.get(name) == Some(&fail_key(&before)) {
            return Ok(());
        }
        if u64::try_from(before.st_size).map_or(true, |len| len > MAX_METADATA_SIZE as u64) {
            return Err(CodecError::TooLarge {
                max: MAX_METADATA_SIZE,
            }
            .into());
        }
        let mut flags = OFlag::O_RDONLY | OFlag::O_CLOEXEC | OFlag::O_NONBLOCK;
        if self.strict {
            flags |= OFlag::O_NOFOLLOW;
        }
        let fd = openat(&self.dir, name, flags, Mode::empty()).map_err(io::Error::from)?;
        let actual = fstat(&fd).map_err(io::Error::from)?;
        if !regular(&actual, self.strict) || !unchanged(&before, &actual) {
            return Err(changed());
        }
        let mut file = File::from(fd);
        let arguments = crate::rpc::BoundRpcServer::run_blocking(move || {
            let bytes = read_input(&mut file)?;
            let after = fstat(&file).map_err(io::Error::from)?;
            if !unchanged(&actual, &after) {
                return Err(changed());
            }
            kind.arguments(&bytes)
        })
        .await
        .map_err(io::Error::other)??;
        let result = engine.torrent_add(arguments).await?;
        if result.get("torrent_added").is_none() && result.get("torrent_duplicate").is_none() {
            return Err(io::Error::other("missing watchdir add result").into());
        }
        if !unchanged(&before, &self.stat(name)?) {
            return Err(changed());
        }
        if self.trash {
            unlinkat(&self.dir, name, UnlinkatFlags::NoRemoveDir).map_err(io::Error::from)?;
        } else {
            let mut added = name.to_owned();
            added.push(".added");
            renameat(&self.dir, name, &self.dir, added.as_os_str()).map_err(io::Error::from)?;
        }
        Ok(())
    }

    fn stat(&self, name: &OsStr) -> io::Result<FileStat> {
        let flags = if self.strict {
            AtFlags::AT_SYMLINK_NOFOLLOW
        } else {
            AtFlags::empty()
        };
        fstatat(&self.dir, name, flags).map_err(io::Error::from)
    }
}

fn directory_flags() -> OFlag {
    OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_CLOEXEC
}

fn open_directory(path: &Path, strict: bool) -> Result<OwnedFd, EngineError> {
    if !strict {
        return openat(AT_FDCWD, path, directory_flags(), Mode::empty())
            .map_err(io::Error::from)
            .map_err(EngineError::from);
    }
    let flags = directory_flags() | OFlag::O_NOFOLLOW;
    let mut dir = openat(AT_FDCWD, "/", flags, Mode::empty()).map_err(io::Error::from)?;
    for part in path.components() {
        match part {
            Component::RootDir => {}
            Component::Normal(name) => {
                dir = openat(&dir, name, flags, Mode::empty()).map_err(io::Error::from)?;
            }
            _ => return Err(EngineError::PathEscape(path.into())),
        }
    }
    Ok(dir)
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
}

fn changed() -> EngineError {
    io::Error::other("watch input changed while being processed").into()
}

type FailKey = (i128, i128, i128);

fn fail_key(stat: &FileStat) -> FailKey {
    (
        i128::from(stat.st_mtime),
        i128::from(stat.st_mtime_nsec),
        i128::from(stat.st_size),
    )
}

/// Engine back-pressure (`Busy`/`WouldBlock`) is retried without marking the entry failed.
fn is_transient(error: &EngineError) -> bool {
    EngineHandleError::from_engine_error(error) == Some(EngineHandleError::Busy)
        || matches!(error, EngineError::Io(io) if io.kind() == io::ErrorKind::WouldBlock)
}
