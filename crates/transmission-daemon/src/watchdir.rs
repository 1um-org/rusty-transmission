//! Watch-directory ingestion with descriptor-relative acquisition and finalization.

use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, Read};
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path};

use nix::dir::Dir;
use nix::fcntl::{AT_FDCWD, AtFlags, OFlag, openat, renameat};
use nix::sys::stat::{FileStat, Mode, SFlag, fstat, fstatat};
use nix::unistd::{UnlinkatFlags, unlinkat};
use serde_json::{Value, json};
use tr_codec::CodecError;
use tr_codec::metainfo::parse_magnet;
use tr_codec::wire::MAX_METADATA_SIZE;
use tr_engine::{EngineConfig, EngineError, EngineHandle, EngineHandleError};

#[path = "watchdir_backend.rs"]
mod watchdir_backend;

use watchdir_backend::Backend;

pub struct Watchdir {
    dir: OwnedFd,
    strict: bool,
    trash: bool,
    backend: Backend,
    initial: bool,
    retry: bool,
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

    #[cfg(test)]
    pub(super) fn is_generic(&self) -> bool {
        matches!(self.backend, Backend::Poll(_))
    }

    async fn scan(&self, engine: &EngineHandle) -> Result<bool, EngineError> {
        let entries = Dir::openat(&self.dir, ".", directory_flags(), Mode::empty())
            .map_err(io::Error::from)?;
        let mut retry = false;
        for entry in entries {
            let entry = entry.map_err(io::Error::from)?;
            let name = OsStr::from_bytes(entry.file_name().to_bytes());
            let Some(kind) = Input::from_name(name) else {
                continue;
            };
            if let Err(error) = self.ingest(name, kind, engine).await {
                if EngineHandleError::from_engine_error(&error) == Some(EngineHandleError::Closed) {
                    return Err(error);
                }
                retry = true;
            }
        }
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
        let bytes = read_input(&mut file).await?;
        if !unchanged(&before, &fstat(&file).map_err(io::Error::from)?) {
            return Err(changed());
        }
        let result = engine.torrent_add(kind.arguments(&bytes)?).await?;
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

async fn read_input(file: &mut File) -> Result<Vec<u8>, EngineError> {
    let mut file = file.take(MAX_METADATA_SIZE as u64 + 1);
    let mut buffer = vec![0; 64 * 1024];
    let mut bytes = Vec::new();
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        if bytes.len() + count > MAX_METADATA_SIZE {
            return Err(CodecError::TooLarge {
                max: MAX_METADATA_SIZE,
            }
            .into());
        }
        let read = buffer
            .get(..count)
            .ok_or_else(|| io::Error::other("invalid watch read"))?;
        bytes.extend_from_slice(read);
        tokio::task::yield_now().await;
    }
    Ok(bytes)
}

enum Input {
    Torrent,
    Magnet,
}

impl Input {
    fn from_name(name: &OsStr) -> Option<Self> {
        if name.as_encoded_bytes().starts_with(b".") {
            return None;
        }
        let extension = Path::new(name).extension()?.to_str()?;
        if extension.eq_ignore_ascii_case("torrent") {
            Some(Self::Torrent)
        } else if extension.eq_ignore_ascii_case("magnet") {
            Some(Self::Magnet)
        } else {
            None
        }
    }

    fn arguments(self, bytes: &[u8]) -> Result<Value, EngineError> {
        match self {
            Self::Torrent => Ok(json!({"metainfo": base64(bytes)})),
            Self::Magnet => {
                let link = std::str::from_utf8(bytes).map_err(io::Error::other)?.trim();
                parse_magnet(link)?;
                Ok(json!({"filename": link}))
            }
        }
    }
}

fn base64(bytes: &[u8]) -> String {
    const DIGITS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut encoded = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let [first, rest @ ..] = chunk else {
            continue;
        };
        let second = rest.first().copied();
        let third = rest.get(1).copied();
        let values = [
            Some(first >> 2),
            Some(((first & 3) << 4) | (second.unwrap_or_default() >> 4)),
            second.map(|second| ((second & 15) << 2) | (third.unwrap_or_default() >> 6)),
            third.map(|third| third & 63),
        ];
        for value in values {
            let digit = value
                .and_then(|index| DIGITS.get(usize::from(index)))
                .copied();
            encoded.push(digit.map_or('=', char::from));
        }
    }
    encoded
}
