//! Watch-directory input kinds, bounded reads, and blocking POSIX operations (run off-reactor).

use std::ffi::{OsStr, OsString};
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
use tr_codec::metainfo::parse_magnet;
use tr_codec::wire::MAX_METADATA_SIZE;
use tr_codec::{CodecError, base64_encode};
use tr_engine::EngineError;

pub(super) type FailKey = (i128, i128, i128);

pub(super) fn regular(stat: &FileStat, strict: bool) -> bool {
    SFlag::from_bits_truncate(stat.st_mode) == SFlag::S_IFREG && (!strict || stat.st_nlink == 1)
}

pub(super) fn unchanged(before: &FileStat, after: &FileStat) -> bool {
    before.st_dev == after.st_dev
        && before.st_ino == after.st_ino
        && before.st_nlink == after.st_nlink
        && before.st_size == after.st_size
        && before.st_mtime == after.st_mtime
        && before.st_mtime_nsec == after.st_mtime_nsec
        && before.st_ctime == after.st_ctime
        && before.st_ctime_nsec == after.st_ctime_nsec
}

pub(super) fn fail_key(stat: &FileStat) -> FailKey {
    (
        i128::from(stat.st_mtime),
        i128::from(stat.st_mtime_nsec),
        i128::from(stat.st_size),
    )
}

pub(super) struct ScannedDir {
    pub(super) reopened: Option<OwnedFd>,
    pub(super) entries: Vec<(OsString, Input)>,
}

pub(super) struct Prepared {
    pub(super) before: FileStat,
    pub(super) arguments: Value,
}

#[derive(Clone, Copy)]
pub(super) enum Input {
    Torrent,
    Magnet,
}

impl Input {
    pub(super) fn from_name(name: &OsStr) -> Option<Self> {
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

    pub(super) fn arguments(self, bytes: &[u8]) -> Result<Value, EngineError> {
        match self {
            Self::Torrent => Ok(json!({"metainfo": base64_encode(bytes)})),
            Self::Magnet => {
                let link = std::str::from_utf8(bytes)
                    .map_err(|e| CodecError::Invalid(e.to_string()))?
                    .trim();
                parse_magnet(link)?;
                Ok(json!({"filename": link}))
            }
        }
    }
}

fn read_input(file: &mut File) -> Result<Vec<u8>, EngineError> {
    let mut bytes = Vec::new();
    file.take(MAX_METADATA_SIZE as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_METADATA_SIZE {
        return Err(CodecError::TooLarge {
            max: MAX_METADATA_SIZE,
        }
        .into());
    }
    Ok(bytes)
}

pub(super) fn scan_dir(
    dir: &OwnedFd,
    path: &Path,
    strict: bool,
) -> Result<ScannedDir, EngineError> {
    let stat = fstat(dir).map_err(io::Error::from)?;
    let stale = if stat.st_nlink == 0 {
        true
    } else {
        let flags = if strict {
            AtFlags::AT_SYMLINK_NOFOLLOW
        } else {
            AtFlags::empty()
        };
        let cur = fstatat(AT_FDCWD, path, flags).map_err(io::Error::from)?;
        cur.st_dev != stat.st_dev || cur.st_ino != stat.st_ino
    };
    let reopened = stale.then(|| open_directory(path, strict)).transpose()?;
    let active = reopened.as_ref().unwrap_or(dir);
    let entries =
        Dir::openat(active, ".", directory_flags(), Mode::empty()).map_err(io::Error::from)?;
    let mut items = Vec::new();
    for entry in entries {
        let entry = entry.map_err(io::Error::from)?;
        let name = OsStr::from_bytes(entry.file_name().to_bytes());
        if let Some(kind) = Input::from_name(name) {
            items.push((name.to_owned(), kind));
        }
    }
    Ok(ScannedDir {
        reopened,
        entries: items,
    })
}

pub(super) fn prepare(
    dir: &OwnedFd,
    name: &OsStr,
    kind: Input,
    strict: bool,
    cached_fail: Option<FailKey>,
) -> Result<Option<Prepared>, Box<(EngineError, Option<FileStat>)>> {
    let before = stat_entry(dir, name, strict).map_err(|e| Box::new((e.into(), None)))?;
    if !regular(&before, strict) || cached_fail == Some(fail_key(&before)) {
        return Ok(None);
    }
    if u64::try_from(before.st_size).map_or(true, |len| len > MAX_METADATA_SIZE as u64) {
        return Err(Box::new((
            CodecError::TooLarge {
                max: MAX_METADATA_SIZE,
            }
            .into(),
            Some(before),
        )));
    }
    let mut flags = OFlag::O_RDONLY | OFlag::O_CLOEXEC | OFlag::O_NONBLOCK;
    if strict {
        flags |= OFlag::O_NOFOLLOW;
    }
    let fd = openat(dir, name, flags, Mode::empty())
        .map_err(|e| Box::new((EngineError::from(io::Error::from(e)), Some(before))))?;
    let actual =
        fstat(&fd).map_err(|e| Box::new((EngineError::from(io::Error::from(e)), Some(before))))?;
    if !regular(&actual, strict) || !unchanged(&before, &actual) {
        return Err(Box::new((changed(), Some(before))));
    }
    let mut file = File::from(fd);
    let bytes = read_input(&mut file).map_err(|e| Box::new((e, Some(before))))?;
    let after = fstat(&file)
        .map_err(|e| Box::new((EngineError::from(io::Error::from(e)), Some(before))))?;
    if !unchanged(&actual, &after) {
        return Err(Box::new((changed(), Some(before))));
    }
    let arguments = kind
        .arguments(&bytes)
        .map_err(|e| Box::new((e, Some(before))))?;
    Ok(Some(Prepared { before, arguments }))
}

pub(super) fn finalize(
    dir: &OwnedFd,
    name: &OsStr,
    before: &FileStat,
    strict: bool,
    trash: bool,
) -> Result<(), EngineError> {
    if !unchanged(before, &stat_entry(dir, name, strict)?) {
        return Err(changed());
    }
    if trash {
        unlinkat(dir, name, UnlinkatFlags::NoRemoveDir).map_err(io::Error::from)?;
    } else {
        let mut added = name.to_owned();
        added.push(".added");
        renameat(dir, name, dir, added.as_os_str()).map_err(io::Error::from)?;
    }
    Ok(())
}

pub(super) fn open_directory(path: &Path, strict: bool) -> Result<OwnedFd, EngineError> {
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

fn stat_entry(dir: &OwnedFd, name: &OsStr, strict: bool) -> io::Result<FileStat> {
    let flags = if strict {
        AtFlags::AT_SYMLINK_NOFOLLOW
    } else {
        AtFlags::empty()
    };
    fstatat(dir, name, flags).map_err(io::Error::from)
}

fn directory_flags() -> OFlag {
    OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_CLOEXEC
}

fn changed() -> EngineError {
    io::Error::other("watch input changed while being processed").into()
}
