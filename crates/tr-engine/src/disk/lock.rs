#![allow(clippy::disallowed_methods)]

use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::OwnedFd;
use std::path::Path;
use std::time::{Duration, Instant};

use nix::errno::Errno;
use nix::fcntl::{OFlag, openat};
use nix::sys::stat::{Mode, SFlag, fchmod, fstat};
use tr_codec::json::state_files::parse_object;

use super::confined_fs::{ConfinedDir, FileIdentity, FileOpenOptions, io_error, single_component};
use crate::error::EngineError;
use crate::seams::PrivacyProfile;

const SETTINGS: &str = "settings.json";
const BACKUP: &str = "settings.json.bak";
const LOCK_FILE: &str = "lock";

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

pub fn acquire_config_lock(path: &Path) -> Result<ConfigLock, EngineError> {
    acquire_config_lock_with_timeout(path, Duration::from_secs(15), Duration::from_secs(1))
}

pub fn acquire_config_lock_with_timeout(
    path: &Path,
    timeout: Duration,
    retry_interval: Duration,
) -> Result<ConfigLock, EngineError> {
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
            Err(error)
                if error == Errno::EAGAIN
                    || error == Errno::EWOULDBLOCK
                    || error == Errno::EACCES => {}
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
    use nix::libc;

    let lock = libc::flock {
        l_type: libc::F_WRLCK as libc::c_short,
        l_whence: libc::SEEK_SET as libc::c_short,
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

    // Closing the owned fd releases flock without an explicit unlock in Drop.
    nix::fcntl::flock(fd.as_raw_fd(), nix::fcntl::FlockArg::LockExclusiveNonblock)
}

fn locked_dir(
    path: &Path,
    lock: &ConfigLock,
    profile: PrivacyProfile,
) -> Result<ConfinedDir, EngineError> {
    let dir = ConfinedDir::open_root(path, profile)?;
    let entry = dir.stat_entry(LOCK_FILE, false)?;
    let locked = fstat(&lock.0).map_err(io_error)?;
    if FileIdentity::from(&entry) != FileIdentity::from(&locked) {
        return Err(io_error(Errno::EINVAL));
    }
    Ok(dir)
}

fn is_errno(error: &EngineError, errno: Errno) -> bool {
    matches!(error, EngineError::Io(inner) if inner.raw_os_error() == Some(errno as i32))
}

fn valid(bytes: &[u8]) -> bool {
    !bytes.is_empty() && parse_object(bytes).is_ok()
}

fn optional<T>(result: Result<T, EngineError>) -> Result<Option<T>, EngineError> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error) if is_errno(&error, Errno::ENOENT) => Ok(None),
        Err(error) => Err(error),
    }
}

fn read_existing(
    dir: &ConfinedDir,
    name: &str,
    profile: PrivacyProfile,
    flags: OFlag,
) -> Result<Option<(File, Vec<u8>)>, EngineError> {
    let opts = FileOpenOptions::new(flags, 0);
    let Some((mut file, _)) = optional(dir.open_file(name, opts, profile))? else {
        return Ok(None);
    };
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok(Some((file, bytes)))
}

fn sweep(dir: &ConfinedDir) -> Result<(), EngineError> {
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

fn rewrite_pinned(
    dir: &ConfinedDir,
    profile: PrivacyProfile,
    payload: &[u8],
) -> Result<(), EngineError> {
    let flags = OFlag::O_WRONLY | OFlag::O_TRUNC | OFlag::O_NOFOLLOW;
    let (mut file, _) = dir.open_file(SETTINGS, FileOpenOptions::new(flags, 0), profile)?;
    match private_mode(&file) {
        Ok(()) | Err(Errno::EPERM | Errno::EROFS) => {}
        Err(error) => return Err(io_error(error)),
    }
    file.write_all(payload)?;
    file.sync_all()?;
    Ok(())
}

pub fn recover_settings_backup(
    path: &Path,
    lock: &ConfigLock,
    profile: PrivacyProfile,
) -> Result<SettingsRecovery, EngineError> {
    let dir = locked_dir(path, lock, profile)?;
    let settings = read_existing(&dir, SETTINGS, profile, OFlag::O_RDONLY)?;
    if settings.as_ref().is_some_and(|(_, bytes)| valid(bytes)) {
        sweep(&dir)?;
        return Ok(SettingsRecovery::Valid);
    }

    if let Some((backup, bytes)) = read_existing(&dir, BACKUP, profile, OFlag::O_NOFOLLOW)? {
        if !valid(&bytes) {
            return Err(EngineError::ConfigCorrupt);
        }
        if settings.is_some() {
            rewrite_pinned(&dir, profile, &bytes)?;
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

fn stage(
    dir: &ConfinedDir,
    name: &str,
    payload: &[u8],
    private: bool,
) -> Result<String, EngineError> {
    single_component(Path::new(name))?;
    let temp = format!("{name}.tmp");
    optional(dir.unlink(&temp))?;
    let flags = OFlag::O_WRONLY | OFlag::O_CREAT | OFlag::O_EXCL | OFlag::O_NOFOLLOW;
    let mode = if private { 0o600 } else { 0o666 };
    let opts = FileOpenOptions::new(flags, mode);
    let (mut file, _) = dir.open_file(&temp, opts, PrivacyProfile::VpnStrict)?;
    if private {
        private_mode(&file).map_err(io_error)?;
    }
    file.write_all(payload)?;
    file.sync_all()?;
    Ok(temp)
}

pub(crate) fn write_state_atomic(
    dir: &ConfinedDir,
    name: &str,
    payload: &[u8],
    mode_0600: bool,
) -> Result<(), EngineError> {
    let temp = stage(dir, name, payload, mode_0600)?;
    dir.rename_within(temp, name)?;
    dir.sync_dir()
}

pub fn write_settings_atomic(
    path: &Path,
    lock: &ConfigLock,
    profile: PrivacyProfile,
    payload: &[u8],
    secret_mode: bool,
) -> Result<(), EngineError> {
    write_settings(path, lock, profile, payload, secret_mode, |dir, temp| {
        dir.rename_within(temp, SETTINGS)
    })
}

#[doc(hidden)]
pub fn write_settings_atomic_with_ebusy_sim(
    path: &Path,
    lock: &ConfigLock,
    profile: PrivacyProfile,
    payload: &[u8],
    secret_mode: bool,
) -> Result<(), EngineError> {
    write_settings(path, lock, profile, payload, secret_mode, |_, _| {
        Err(io_error(Errno::EBUSY))
    })
}

fn write_settings(
    path: &Path,
    lock: &ConfigLock,
    profile: PrivacyProfile,
    payload: &[u8],
    secret_mode: bool,
    publish: impl FnOnce(&ConfinedDir, &str) -> Result<(), EngineError>,
) -> Result<(), EngineError> {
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
    let temp = stage(&dir, SETTINGS, payload, secret_mode)?;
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
        Err(error) => Err(error),
    }
}
