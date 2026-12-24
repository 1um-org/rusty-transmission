use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, Read as _};
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::path::{Component, Path, PathBuf};

use nix::errno::Errno;
use nix::fcntl::{AT_FDCWD, AtFlags, OFlag, openat, renameat};
use nix::sys::stat::{FileStat, Mode, SFlag, fstat, fstatat, mkdirat};
use nix::unistd::{UnlinkatFlags, ftruncate, unlinkat};
use tr_codec::metainfo::is_subpath_sanitized;

use crate::error::EngineError;
use crate::seams::PrivacyProfile;

type Res<T> = Result<T, EngineError>;

mod stat;
#[cfg(test)]
mod tests;

/// A directory fd that anchors operations independently of later path changes.
#[derive(Debug)]
pub struct ConfinedDir(OwnedFd);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FileIdentity {
    pub dev: nix::libc::dev_t,
    pub ino: nix::libc::ino_t,
}

impl From<&FileStat> for FileIdentity {
    fn from(stat: &FileStat) -> Self {
        Self {
            dev: stat.st_dev,
            ino: stat.st_ino,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FileOpenOptions {
    pub flags: OFlag,
    pub mode: Mode,
}

impl FileOpenOptions {
    pub fn new(flags: OFlag, mode: nix::libc::mode_t) -> Self {
        Self {
            flags,
            mode: Mode::from_bits_truncate(mode),
        }
    }
}

impl AsFd for ConfinedDir {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}

pub(super) fn single_component(path: &Path) -> Result<&OsStr, EngineError> {
    let name = path.as_os_str();
    let bytes = name.as_encoded_bytes();
    if bytes.is_empty()
        || bytes.contains(&b'/')
        || bytes.contains(&0)
        || name == "."
        || name == ".."
        || name
            .to_str()
            .is_some_and(|s| !is_subpath_sanitized(s, true))
    {
        return Err(EngineError::PathEscape(path.to_path_buf()));
    }
    Ok(name)
}

fn path_segments(path: &Path) -> Result<Vec<&OsStr>, EngineError> {
    let mut segments = Vec::new();
    for part in path.components() {
        let Component::Normal(segment) = part else {
            return Err(EngineError::PathEscape(path.to_path_buf()));
        };
        segments.push(single_component(Path::new(segment))?);
    }
    if segments.is_empty() || path.as_os_str().as_encoded_bytes().ends_with(b"/") {
        return Err(EngineError::PathEscape(path.to_path_buf()));
    }
    Ok(segments)
}

pub(super) fn io_error(error: Errno) -> EngineError {
    io::Error::from(error).into()
}

fn dir_flags(profile: PrivacyProfile) -> OFlag {
    OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_CLOEXEC | no_follow(profile)
}

fn no_follow(profile: PrivacyProfile) -> OFlag {
    if profile.is_strict() {
        OFlag::O_NOFOLLOW
    } else {
        OFlag::empty()
    }
}

fn path_error(path: impl Into<PathBuf>, error: Errno, directory: bool) -> EngineError {
    if error == Errno::ELOOP || (directory && error == Errno::ENOTDIR) {
        EngineError::PathEscape(path.into())
    } else {
        io_error(error)
    }
}

fn check_regular(stat: &FileStat, profile: PrivacyProfile, path: &Path) -> Result<(), EngineError> {
    check_regular_ro(stat, profile.is_strict(), path)
}

fn check_regular_ro(stat: &FileStat, links: bool, path: &Path) -> Result<(), EngineError> {
    if SFlag::from_bits_truncate(stat.st_mode) != SFlag::S_IFREG || (links && stat.st_nlink > 1) {
        return Err(EngineError::PathEscape(path.into()));
    }
    Ok(())
}

impl ConfinedDir {
    pub fn open_root(path: impl AsRef<Path>, profile: PrivacyProfile) -> Result<Self, EngineError> {
        Self::open_root_path(path.as_ref(), profile)
    }
    fn open_root_path(path: &Path, profile: PrivacyProfile) -> Result<Self, EngineError> {
        if path.as_os_str().as_encoded_bytes().contains(&0) {
            return Err(EngineError::PathEscape(path.to_path_buf()));
        }
        let flags = dir_flags(profile);
        let open_base = |base: &Path| {
            openat(AT_FDCWD, base, flags, Mode::empty())
                .map(Self)
                .map_err(|err| path_error(path, err, profile.is_strict()))
        };
        if !profile.is_strict() || path.as_os_str().is_empty() {
            return open_base(path);
        }
        let base = if path.is_absolute() { "/" } else { "." };
        let mut dir = open_base(Path::new(base))?;
        for component in path.components() {
            match component {
                Component::RootDir | Component::CurDir => {}
                Component::Normal(name) => dir = dir.open_subdir_path(Path::new(name), profile)?,
                _ => return Err(EngineError::PathEscape(path.into())),
            }
        }
        Ok(dir)
    }

    pub fn open_subdir(&self, seg: impl AsRef<Path>, profile: PrivacyProfile) -> Res<Self> {
        self.open_subdir_path(seg.as_ref(), profile)
    }
    fn open_subdir_path(&self, seg: &Path, profile: PrivacyProfile) -> Res<Self> {
        let name = single_component(seg)?;
        openat(self, name, dir_flags(profile), Mode::empty())
            .map(Self)
            .map_err(|err| path_error(seg, err, profile.is_strict()))
    }

    pub fn create_subdir_all(&self, rel: impl AsRef<Path>, profile: PrivacyProfile) -> Res<Self> {
        self.create_subdir_all_path(rel.as_ref(), profile)
    }
    fn create_subdir_all_path(&self, rel: &Path, profile: PrivacyProfile) -> Res<Self> {
        let mut dir = self.try_clone()?;
        for segment in path_segments(rel)? {
            match mkdirat(&dir, segment, Mode::from_bits_truncate(0o777)) {
                Ok(()) | Err(Errno::EEXIST) => {}
                Err(err) => return Err(io_error(err)),
            }
            dir = dir.open_subdir_path(Path::new(segment), profile)?;
        }
        Ok(dir)
    }

    pub fn open_file(
        &self,
        rel: impl AsRef<Path>,
        opts: FileOpenOptions,
        profile: PrivacyProfile,
    ) -> Result<(File, FileIdentity), EngineError> {
        self.open_file_path(rel.as_ref(), opts, profile)
    }
    fn open_file_path(
        &self,
        rel: &Path,
        opts: FileOpenOptions,
        profile: PrivacyProfile,
    ) -> Result<(File, FileIdentity), EngineError> {
        let segments = path_segments(rel)?;
        let esc = || EngineError::PathEscape(rel.into());
        let (name, parents) = segments.split_last().ok_or_else(esc)?;
        let mut dir = self.try_clone()?;
        for parent in parents {
            dir = dir.open_subdir_path(Path::new(parent), profile)?;
        }
        let truncate = opts.flags.contains(OFlag::O_TRUNC);
        let wr = OFlag::O_WRONLY | OFlag::O_RDWR | OFlag::O_CREAT | OFlag::O_TRUNC;
        let links = profile.is_strict() && opts.flags.intersects(wr);
        let base = opts.flags - OFlag::O_TRUNC;
        let flags = base | OFlag::O_CLOEXEC | OFlag::O_NONBLOCK | no_follow(profile);
        let fd = match openat(&dir, *name, flags, opts.mode) {
            Ok(fd) => fd,
            Err(error) => {
                let follow = !flags.contains(OFlag::O_NOFOLLOW);
                if let Ok(stat) = dir.stat_entry(name, follow) {
                    check_regular_ro(&stat, links, rel)?;
                }
                return Err(path_error(rel, error, false));
            }
        };
        let stat = fstat(&fd).map_err(io_error)?;
        check_regular_ro(&stat, links, rel)?;
        if truncate {
            ftruncate(&fd, 0).map_err(io_error)?;
        }
        Ok((File::from(fd), FileIdentity::from(&stat)))
    }

    /// Renames single-component entries relative to this open directory.
    pub fn rename_within(&self, from: impl AsRef<Path>, to: impl AsRef<Path>) -> Res<()> {
        self.rename_to(from, self, to)
    }

    pub fn rename_to(
        &self,
        from: impl AsRef<Path>,
        dst_dir: &Self,
        to: impl AsRef<Path>,
    ) -> Res<()> {
        let from = single_component(from.as_ref())?;
        let to = single_component(to.as_ref())?;
        renameat(self, from, dst_dir, to).map_err(io_error)
    }

    pub fn unlink(&self, name: impl AsRef<Path>) -> Result<(), EngineError> {
        let name = single_component(name.as_ref())?;
        unlinkat(self, name, UnlinkatFlags::NoRemoveDir).map_err(io_error)
    }

    pub fn stat_entry(&self, name: impl AsRef<Path>, follow: bool) -> Res<FileStat> {
        let path = name.as_ref();
        let name = single_component(path)?;
        let flags = if follow {
            AtFlags::empty()
        } else {
            AtFlags::AT_SYMLINK_NOFOLLOW
        };
        fstatat(self, name, flags).map_err(|err| path_error(path, err, false))
    }

    pub fn dev(&self) -> Result<nix::libc::dev_t, EngineError> {
        Ok(FileIdentity::from(&fstat(self).map_err(io_error)?).dev)
    }

    pub fn try_clone(&self) -> Result<Self, EngineError> {
        Ok(Self(self.0.try_clone()?))
    }
}

pub(super) fn is_errno(error: &EngineError, errno: Errno) -> bool {
    matches!(error, EngineError::Io(inner) if inner.raw_os_error() == Some(errno as i32))
}

pub(super) fn optional<T>(result: Result<T, EngineError>) -> Result<Option<T>, EngineError> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error) if is_errno(&error, Errno::ENOENT) => Ok(None),
        Err(error) => Err(error),
    }
}

pub(super) fn read_existing(
    dir: &ConfinedDir,
    name: &str,
    profile: PrivacyProfile,
    flags: OFlag,
) -> Result<Option<(File, Vec<u8>)>, EngineError> {
    let opened = optional(dir.open_file(name, FileOpenOptions::new(flags, 0), profile))?;
    let Some((mut file, _)) = opened else {
        return Ok(None);
    };
    check_regular(&fstat(&file).map_err(io_error)?, profile, Path::new(name))?;
    if file.metadata()?.len() > 33554432 {
        return Err(EngineError::PathEscape(Path::new(name).into()));
    }
    let mut bytes = Vec::new();
    file.by_ref().take(33554433).read_to_end(&mut bytes)?;
    if bytes.len() > 33554432 {
        return Err(EngineError::PathEscape(Path::new(name).into()));
    }
    Ok(Some((file, bytes)))
}
