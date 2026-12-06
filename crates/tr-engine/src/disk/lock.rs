#![allow(clippy::disallowed_methods)]

use std::time::{Duration, Instant};
use std::{fs::File, io::Write, os::fd::OwnedFd, path::Path};

use nix::errno::Errno;
use nix::fcntl::{OFlag, openat};
use nix::sys::stat::{Mode, SFlag, fchmod, fstat};
use tr_codec::json::state_files::parse_object;

use super::confined_fs::{
    ConfinedDir, FileIdentity, FileOpenOptions, io_error, is_errno, optional, read_existing,
    single_component,
};
use crate::error::EngineError;
use crate::seams::PrivacyProfile;

const SETTINGS: &str = "settings.json";
const BACKUP: &str = "settings.json.bak";
const LOCK_FILE: &str = "lock";

type Res<T = ()> = Result<T, EngineError>;

/// Result of syncing a batch of stored torrent files and their parent directory.
pub(crate) struct SyncBatchReport {
    pub failed: Vec<String>,
    pub dir_failed: bool,
    pub error: Option<EngineError>,
}

/// Exclusive lock held by the open file description for the config directory.
#[derive(Debug)]
pub struct ConfigLock(OwnedFd);

impl ConfigLock {
    pub(crate) fn try_clone(&self) -> std::io::Result<Self> {
        self.0.try_clone().map(Self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsRecovery {
    NeedsSeed,
    RestoredFromBackup,
    Valid,
}

pub fn acquire_config_lock(path: &Path) -> Res<ConfigLock> {
    acquire_config_lock_with_timeout(path, Duration::from_secs(15), Duration::from_secs(1))
}

pub fn acquire_config_lock_with_timeout(
    path: &Path,
    timeout: Duration,
    retry_interval: Duration,
) -> Res<ConfigLock> {
    let dir = ConfinedDir::open_root(path, PrivacyProfile::UpstreamCompat)?;
    let flags =
        OFlag::O_RDWR | OFlag::O_CREAT | OFlag::O_CLOEXEC | OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK;
    let fd = openat(&dir, LOCK_FILE, flags, Mode::from_bits_truncate(0o600)).map_err(io_error)?;
    let stat = fstat(&fd).map_err(io_error)?;
    if SFlag::from_bits_truncate(stat.st_mode) != SFlag::S_IFREG {
        return Err(io_error(Errno::EINVAL));
    }
    let start = Instant::now();
    loop {
        match try_lock(&fd) {
            Ok(()) => return Ok(ConfigLock(fd)),
            Err(Errno::EINTR) => continue,
            Err(Errno::EAGAIN | Errno::EACCES) => {}
            Err(error) => return Err(io_error(error)),
        }
        let remaining = timeout.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            return Err(EngineError::ConfigLockContended);
        }
        std::thread::sleep(retry_interval.min(remaining));
    }
}

#[cfg(target_os = "linux")]
fn try_lock(fd: &OwnedFd) -> nix::Result<()> {
    use nix::fcntl::{FcntlArg, fcntl};
    let lock = nix::libc::flock {
        l_type: nix::libc::F_WRLCK as nix::libc::c_short,
        l_whence: nix::libc::SEEK_SET as nix::libc::c_short,
        l_start: 0,
        l_len: 0,
        l_pid: 0,
    };
    fcntl(fd, FcntlArg::F_OFD_SETLK(&lock)).map(drop)
}

#[cfg(not(target_os = "linux"))]
#[allow(deprecated)]
fn try_lock(fd: &OwnedFd) -> nix::Result<()> {
    use std::os::fd::AsRawFd;
    nix::fcntl::flock(fd.as_raw_fd(), nix::fcntl::FlockArg::LockExclusiveNonblock)
}

fn locked_dir(path: &Path, lock: &ConfigLock, profile: PrivacyProfile) -> Res<ConfinedDir> {
    let dir = ConfinedDir::open_root(path, profile)?;
    let entry = dir.stat_entry(LOCK_FILE, false)?;
    let locked = fstat(&lock.0).map_err(io_error)?;
    if FileIdentity::from(&entry) != FileIdentity::from(&locked) {
        return Err(io_error(Errno::EINVAL));
    }
    Ok(dir)
}

fn valid(bytes: &[u8]) -> bool {
    !bytes.is_empty() && parse_object(bytes).is_ok()
}

fn sweep(dir: &ConfinedDir) -> Res {
    let mut changed = false;
    for name in [BACKUP, "settings.json.tmp", "settings.json.bak.tmp"] {
        changed |= optional(dir.unlink(name))?.is_some();
    }
    if changed {
        dir.sync_dir()?;
    }
    Ok(())
}

fn private_mode(file: &File) -> nix::Result<()> {
    fchmod(file, Mode::from_bits_truncate(0o600))
}

fn rewrite_pinned(dir: &ConfinedDir, profile: PrivacyProfile, payload: &[u8]) -> Res {
    let flags = OFlag::O_WRONLY | OFlag::O_TRUNC | OFlag::O_NOFOLLOW;
    let (mut file, _) = dir.open_file(SETTINGS, FileOpenOptions::new(flags, 0), profile)?;
    if let Err(e) = private_mode(&file)
        && !matches!(e, Errno::EPERM | Errno::EROFS)
    {
        return Err(io_error(e));
    }
    file.write_all(payload)?;
    file.sync_all()?;
    Ok(())
}

pub fn recover_settings_backup(
    path: &Path,
    lock: &ConfigLock,
    p: PrivacyProfile,
) -> Res<SettingsRecovery> {
    let dir = locked_dir(path, lock, p)?;
    let settings = read_existing(&dir, SETTINGS, p, OFlag::O_RDONLY)?;
    if settings.as_ref().is_some_and(|(_, bytes)| valid(bytes)) {
        sweep(&dir)?;
        return Ok(SettingsRecovery::Valid);
    }
    if let Some((backup, bytes)) = read_existing(&dir, BACKUP, p, OFlag::O_NOFOLLOW)? {
        if !valid(&bytes) {
            return Err(EngineError::ConfigCorrupt);
        }
        if settings.is_some() {
            rewrite_pinned(&dir, p, &bytes)?;
        } else {
            private_mode(&backup).map_err(io_error)?;
            backup.sync_all()?;
            dir.rename_within(BACKUP, SETTINGS)?;
            dir.sync_dir()?;
        }
        sweep(&dir)?;
        return Ok(SettingsRecovery::RestoredFromBackup);
    }
    if settings.is_some_and(|(_, bytes)| !bytes.is_empty()) {
        return Err(EngineError::ConfigCorrupt);
    }
    sweep(&dir)?;
    Ok(SettingsRecovery::NeedsSeed)
}

fn stage(dir: &ConfinedDir, name: &str, data: &[u8], priv_: bool, sync: bool) -> Res<String> {
    single_component(Path::new(name))?;
    let temp = format!("{name}.tmp");
    optional(dir.unlink(&temp))?;
    let flags = OFlag::O_WRONLY | OFlag::O_CREAT | OFlag::O_EXCL | OFlag::O_NOFOLLOW;
    let opts = FileOpenOptions::new(flags, if priv_ { 0o600 } else { 0o666 });
    let (mut file, _) = dir.open_file(&temp, opts, PrivacyProfile::VpnStrict)?;
    let write = (move || -> Res {
        if priv_ {
            private_mode(&file).map_err(io_error)?;
        }
        file.write_all(data)?;
        if sync {
            file.sync_all()?;
        }
        Ok(())
    })();
    if let Err(err) = write {
        let _ = dir.unlink(&temp);
        return Err(err);
    }
    Ok(temp)
}

pub(crate) fn write_state_atomic(dir: &ConfinedDir, name: &str, data: &[u8], m0600: bool) -> Res {
    let temp = stage(dir, name, data, m0600, true)?;
    dir.rename_within(&temp, name)
        .inspect_err(|_| drop(dir.unlink(&temp)))?;
    dir.sync_dir()
}

pub(crate) fn write_state_nosync(dir: &ConfinedDir, name: &str, payload: &[u8]) -> Res {
    let temp = stage(dir, name, payload, false, false)?;
    dir.rename_within(&temp, name)
        .inspect_err(|_| drop(dir.unlink(&temp)))
}

/// Opens `name` without following symlinks, fsyncs its data, and fsyncs `dir`.
pub(crate) fn sync_file_and_dir(dir: &ConfinedDir, name: &str) -> Res {
    let opts = FileOpenOptions::new(OFlag::O_RDONLY | OFlag::O_NOFOLLOW, 0);
    let (file, _) = dir.open_file(name, opts, PrivacyProfile::VpnStrict)?;
    file.sync_all()?;
    dir.sync_dir()
}

/// Flushes every present file and always syncs `dir`, collecting failures without aborting early.
pub(crate) fn sync_files_and_dir(dir: &ConfinedDir, names: &[String]) -> SyncBatchReport {
    let opts = FileOpenOptions::new(OFlag::O_RDONLY | OFlag::O_NOFOLLOW, 0);
    let (mut failed, mut error) = (Vec::new(), None);
    for name in names {
        let r = optional(dir.open_file(name, opts, PrivacyProfile::VpnStrict))
            .and_then(|f| f.map_or(Ok(()), |(file, _)| file.sync_all().map_err(Into::into)));
        if let Err(err) = r {
            failed.push(name.clone());
            error.get_or_insert(err);
        }
    }
    let dir_failed = dir.sync_dir().map_err(|e| error.get_or_insert(e)).is_err();
    SyncBatchReport {
        failed,
        dir_failed,
        error,
    }
}

pub fn write_settings_atomic(
    path: &Path,
    lock: &ConfigLock,
    profile: PrivacyProfile,
    payload: &[u8],
    secret: bool,
) -> Res {
    write_settings((path, lock, profile), payload, secret, |d, t| {
        d.rename_within(t, SETTINGS)
    })
}

#[doc(hidden)]
pub fn write_settings_atomic_with_ebusy_sim(
    path: &Path,
    lock: &ConfigLock,
    profile: PrivacyProfile,
    payload: &[u8],
    secret: bool,
) -> Res {
    write_settings((path, lock, profile), payload, secret, |_, _| {
        Err(io_error(Errno::EBUSY))
    })
}

fn write_settings(
    (path, lock, profile): (&Path, &ConfigLock, PrivacyProfile),
    payload: &[u8],
    secret_mode: bool,
    publish: impl FnOnce(&ConfinedDir, &str) -> Res,
) -> Res {
    if !valid(payload) {
        return Err(EngineError::ConfigCorrupt);
    }
    let dir = locked_dir(path, lock, profile)?;
    if let Some(stat) = optional(dir.stat_entry(SETTINGS, false))? {
        let kind = SFlag::from_bits_truncate(stat.st_mode);
        let acceptable = kind == SFlag::S_IFREG && (!profile.is_strict() || stat.st_nlink <= 1)
            || kind == SFlag::S_IFLNK && !profile.is_strict();
        if !acceptable {
            return Err(EngineError::PathEscape(path.join(SETTINGS)));
        }
    }
    let temp = stage(&dir, SETTINGS, payload, secret_mode, true)?;
    match publish(&dir, &temp) {
        Ok(()) => dir.sync_dir(),
        Err(error) if is_errno(&error, Errno::EBUSY) => {
            let prior = read_existing(&dir, SETTINGS, profile, OFlag::O_NOFOLLOW)?
                .ok_or_else(|| io_error(Errno::ENOENT))?;
            let snapshot = if valid(&prior.1) { &prior.1 } else { payload };
            write_state_atomic(&dir, BACKUP, snapshot, true)?;
            rewrite_pinned(&dir, profile, payload)?;
            sweep(&dir)
        }
        Err(error) => {
            drop(dir.unlink(&temp));
            Err(error)
        }
    }
}
