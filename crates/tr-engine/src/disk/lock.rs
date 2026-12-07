#![allow(clippy::disallowed_methods)]

use std::collections::hash_map::RandomState;
use std::fs::File;
use std::hash::BuildHasher;
use std::io::Write;
use std::os::fd::OwnedFd;
use std::path::Path;
use std::time::{Duration, Instant};

use nix::errno::Errno;
use nix::fcntl::{OFlag, openat};
use nix::sys::stat::{Mode, SFlag, fstat};

use super::confined_fs::{
    ConfinedDir, FileOpenOptions, io_error, is_errno, optional, read_existing, single_component,
};
pub(crate) use super::lock_recover::sweep_stale_temps;
use super::lock_recover::{
    BACKUP, LOCK_FILE, SETTINGS, locked_dir, private_mode, sweep_legacy, try_lock, valid,
};
use crate::error::EngineError;
use crate::seams::PrivacyProfile;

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

    pub(super) fn fd(&self) -> &OwnedFd {
        &self.0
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

pub(super) fn sync_file(file: &File) -> Res {
    file.sync_all()?;
    Ok(())
}

pub(super) fn rewrite_pinned(dir: &ConfinedDir, profile: PrivacyProfile, payload: &[u8]) -> Res {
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
    super::lock_recover::recover_settings_backup(path, lock, p)
}

fn unique_temp_name(name: &str, attempt: u32) -> String {
    let pid = std::process::id();
    let nonce = RandomState::new().hash_one((pid, attempt));
    let suffix = format!(".{pid}.{nonce:016x}.tmp");
    let cap = 255usize.saturating_sub(suffix.len());
    let mut end = cap.min(name.len());
    while end > 0 && !name.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}{suffix}", name.get(..end).unwrap_or_default())
}

pub(super) fn stage(
    dir: &ConfinedDir,
    name: &str,
    data: &[u8],
    priv_: bool,
    sync: bool,
) -> Res<String> {
    single_component(Path::new(name))?;
    let flags = OFlag::O_WRONLY | OFlag::O_CREAT | OFlag::O_EXCL | OFlag::O_NOFOLLOW;
    let opts = FileOpenOptions::new(flags, if priv_ { 0o600 } else { 0o666 });
    let mut opened = None;
    for attempt in 0..64u32 {
        let temp = unique_temp_name(name, attempt);
        match dir.open_file(&temp, opts, PrivacyProfile::VpnStrict) {
            Ok((file, _)) => {
                opened = Some((temp, file));
                break;
            }
            Err(err) if is_errno(&err, Errno::EEXIST) => continue,
            Err(err) => return Err(err),
        }
    }
    let (temp, mut file) = opened.ok_or_else(|| io_error(Errno::EEXIST))?;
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

/// Atomically writes a state file (e.g. `.resume`) syncing its file data before rename without
/// fsyncing the parent directory per file so batch writers can sync the directory once.
pub fn write_state_sync_file(dir: &ConfinedDir, name: &str, payload: &[u8]) -> Res {
    let temp = stage(dir, name, payload, false, true)?;
    dir.rename_within(&temp, name)
        .inspect_err(|_| drop(dir.unlink(&temp)))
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
            drop(dir.unlink(&temp));
            let prior = read_existing(&dir, SETTINGS, profile, OFlag::O_NOFOLLOW)?
                .ok_or_else(|| io_error(Errno::ENOENT))?;
            let snapshot = if valid(&prior.1) { &prior.1 } else { payload };
            write_state_atomic(&dir, BACKUP, snapshot, true)?;
            rewrite_pinned(&dir, profile, payload)?;
            sweep_legacy(&dir)
        }
        Err(error) => {
            drop(dir.unlink(&temp));
            Err(error)
        }
    }
}
