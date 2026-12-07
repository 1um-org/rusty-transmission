//! Settings backup recovery, lock ownership checks, and staging cleanup for `disk::lock`.

use std::fs::File;
use std::os::fd::OwnedFd;
use std::path::Path;

use nix::dir::Dir;
use nix::errno::Errno;
use nix::fcntl::OFlag;
use nix::sys::stat::{Mode, SFlag, fchmod, fstat};
use tr_codec::json::state_files::parse_object;

use super::confined_fs::{ConfinedDir, FileIdentity, io_error, optional, read_existing};
use super::lock::{ConfigLock, SettingsRecovery, rewrite_pinned, sync_file};
use crate::error::EngineError;
use crate::seams::PrivacyProfile;

pub(super) const SETTINGS: &str = "settings.json";
pub(super) const BACKUP: &str = "settings.json.bak";
pub(super) const LOCK_FILE: &str = "lock";

type Res<T = ()> = Result<T, EngineError>;

pub(super) fn locked_dir(
    path: &Path,
    lock: &ConfigLock,
    profile: PrivacyProfile,
) -> Res<ConfinedDir> {
    let dir = ConfinedDir::open_root(path, profile)?;
    let entry = dir.stat_entry(LOCK_FILE, false)?;
    let locked = fstat(lock.fd()).map_err(io_error)?;
    if FileIdentity::from(&entry) != FileIdentity::from(&locked) {
        return Err(io_error(Errno::EINVAL));
    }
    Ok(dir)
}

pub(super) fn valid(bytes: &[u8]) -> bool {
    !bytes.is_empty() && parse_object(bytes).is_ok()
}

pub fn is_staged_temp(name: &str) -> bool {
    let Some((rest, hex)) = name.strip_suffix(".tmp").and_then(|s| s.rsplit_once('.')) else {
        return false;
    };
    let Some((base, pid)) = rest.rsplit_once('.') else {
        return false;
    };
    !base.is_empty()
        && !pid.is_empty()
        && pid.bytes().all(|b| b.is_ascii_digit())
        && hex.len() == 16
        && hex.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn sweep_stale_temps(dir: &ConfinedDir) -> Res {
    let flags = OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_CLOEXEC;
    let mut entries = Dir::openat(dir, ".", flags, Mode::empty()).map_err(io_error)?;
    let mut stale = Vec::new();
    for entry in entries.iter() {
        let entry = entry.map_err(io_error)?;
        if entry.file_name().to_str().is_ok_and(is_staged_temp) {
            stale.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    drop(entries);
    let mut changed = false;
    for name in stale {
        let is_reg = match optional(dir.stat_entry(&name, false)) {
            Ok(Some(st)) => SFlag::from_bits_truncate(st.st_mode) == SFlag::S_IFREG,
            Ok(None) | Err(EngineError::PathEscape(_)) => false,
            Err(err) => return Err(err),
        };
        if is_reg {
            changed |= optional(dir.unlink(&name))?.is_some();
        }
    }
    if changed {
        dir.sync_dir()?;
    }
    Ok(())
}

pub(super) fn sweep_legacy(dir: &ConfinedDir) -> Res {
    let mut changed = false;
    for name in [BACKUP, "settings.json.tmp", "settings.json.bak.tmp"] {
        changed |= optional(dir.unlink(name))?.is_some();
    }
    if changed {
        dir.sync_dir()?;
    }
    Ok(())
}

pub(super) fn sweep(dir: &ConfinedDir, profile: PrivacyProfile) -> Res {
    sweep_legacy(dir)?;
    sweep_stale_temps(dir)?;
    if let Some(resume) = optional(dir.open_subdir("resume", profile))? {
        sweep_stale_temps(&resume)?;
    }
    Ok(())
}

pub(super) fn private_mode(file: &File) -> nix::Result<()> {
    fchmod(file, Mode::from_bits_truncate(0o600))
}

#[cfg(target_os = "linux")]
pub(super) fn try_lock(fd: &OwnedFd) -> nix::Result<()> {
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
pub(super) fn try_lock(fd: &OwnedFd) -> nix::Result<()> {
    use std::os::fd::AsRawFd;
    nix::fcntl::flock(fd.as_raw_fd(), nix::fcntl::FlockArg::LockExclusiveNonblock)
}

pub(super) fn recover_settings_backup(
    path: &Path,
    lock: &ConfigLock,
    p: PrivacyProfile,
) -> Res<SettingsRecovery> {
    let dir = locked_dir(path, lock, p)?;
    let settings = read_existing(&dir, SETTINGS, p, OFlag::O_RDONLY)?;
    if settings.as_ref().is_some_and(|(_, bytes)| valid(bytes)) {
        sweep(&dir, p)?;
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
            sync_file(&backup)?;
            dir.rename_within(BACKUP, SETTINGS)?;
            dir.sync_dir()?;
        }
        sweep(&dir, p)?;
        return Ok(SettingsRecovery::RestoredFromBackup);
    }
    if settings.is_some_and(|(_, bytes)| !bytes.is_empty()) {
        return Err(EngineError::ConfigCorrupt);
    }
    sweep(&dir, p)?;
    Ok(SettingsRecovery::NeedsSeed)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::is_staged_temp;
    use crate::disk::ConfinedDir;
    use crate::disk::lock::{
        SettingsRecovery, acquire_config_lock, recover_settings_backup, stage,
        write_settings_atomic_with_ebusy_sim, write_state_sync_file,
    };
    use crate::error::EngineError;
    use crate::seams::PrivacyProfile;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    struct TempDir(PathBuf);
    impl TempDir {
        fn new(label: &str) -> std::io::Result<Self> {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos());
            let tid = std::thread::current().id();
            let path = std::env::temp_dir().canonicalize()?.join(format!(
                "tr-lock-{label}-{}-{tid:?}-{nanos}",
                std::process::id()
            ));
            fs::create_dir(&path)?;
            Ok(Self(path))
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn write_state_sync_file_uses_unique_temp_and_preserves_existing_tmp() -> TestResult {
        let tmp = TempDir::new("sync-unique")?;
        let dir = ConfinedDir::open_root(&tmp.0, PrivacyProfile::VpnStrict)?;
        // A pre-existing `{name}.tmp` from another writer must never be clobbered or unlinked.
        fs::write(tmp.0.join("state.resume.tmp"), b"CONCURRENT-WRITER")?;

        write_state_sync_file(&dir, "state.resume", b"DURABLE-V1")?;
        assert_eq!(fs::read(tmp.0.join("state.resume"))?, b"DURABLE-V1");
        assert_eq!(
            fs::read(tmp.0.join("state.resume.tmp"))?,
            b"CONCURRENT-WRITER"
        );
        assert_eq!(fs::read_dir(&tmp.0)?.count(), 2);

        write_state_sync_file(&dir, "state.resume", b"DURABLE-V2")?;
        assert_eq!(fs::read(tmp.0.join("state.resume"))?, b"DURABLE-V2");
        assert!(matches!(
            write_state_sync_file(&dir, "../escape", b"bad"),
            Err(EngineError::PathEscape(_))
        ));
        Ok(())
    }

    #[test]
    fn stage_generates_distinct_bounded_temp_names_for_long_files() -> TestResult {
        let tmp = TempDir::new("stage-255")?;
        let dir = ConfinedDir::open_root(&tmp.0, PrivacyProfile::VpnStrict)?;
        for name in ["a".repeat(255), "あ".repeat(85)] {
            assert_eq!(name.len(), 255);
            let t1 = stage(&dir, &name, b"first", false, true)?;
            let t2 = stage(&dir, &name, b"second", false, true)?;
            assert_ne!(t1, t2);
            assert!(t1.len() <= 255 && t2.len() <= 255);
            assert!(t1.ends_with(".tmp") && t2.ends_with(".tmp"));
            assert_eq!(fs::read(tmp.0.join(&t1))?, b"first");
            assert_eq!(fs::read(tmp.0.join(&t2))?, b"second");
            dir.unlink(&t1)?;
            dir.unlink(&t2)?;

            write_state_sync_file(&dir, &name, b"final")?;
            assert_eq!(fs::read(tmp.0.join(&name))?, b"final");
            dir.unlink(&name)?;
        }
        Ok(())
    }

    #[test]
    fn ebusy_sim_cleans_up_unique_staged_temp_file() -> TestResult {
        let tmp = TempDir::new("ebusy-clean")?;
        let lock = acquire_config_lock(&tmp.0)?;
        fs::write(tmp.0.join("settings.json"), br#"{"rpc_port":9091}"#)?;
        write_settings_atomic_with_ebusy_sim(
            &tmp.0,
            &lock,
            PrivacyProfile::VpnStrict,
            br#"{"rpc_port":9092}"#,
            true,
        )?;
        assert_eq!(
            fs::read(tmp.0.join("settings.json"))?,
            br#"{"rpc_port":9092}"#
        );
        // Only `lock` and `settings.json` remain — no leaked unique `.tmp`.
        assert_eq!(fs::read_dir(&tmp.0)?.count(), 2);
        Ok(())
    }

    #[test]
    fn boot_recovery_sweeps_unique_staged_temps_in_config_and_resume() -> TestResult {
        let bads = ".12345.0123456789abcdef.tmp|a.12x.0123456789abcdef.tmp|\
            a.123.0123456789abcde.tmp|unrelated.tmp";
        assert!(bads.split('|').all(|n| !is_staged_temp(n)));
        let tmp = TempDir::new("boot-sweep")?;
        let lock = acquire_config_lock(&tmp.0)?;
        let resume = tmp.0.join("resume");
        fs::create_dir(&resume)?;
        fs::write(tmp.0.join("settings.json"), br#"{"rpc_port":9091}"#)?;
        fs::write(tmp.0.join("settings.json.12345.0123456789abcdef.tmp"), b"x")?;
        fs::write(tmp.0.join("unrelated.tmp"), b"keep")?;
        fs::write(resume.join("abcd.resume"), b"real")?;
        fs::write(resume.join("abcd.resume.12345.fedcba9876543210.tmp"), b"y")?;
        fs::write(resume.join("state.resume.tmp"), b"keep-r")?;
        assert_eq!(
            recover_settings_backup(&tmp.0, &lock, PrivacyProfile::VpnStrict)?,
            SettingsRecovery::Valid
        );
        let cfg_tmp = tmp.0.join("settings.json.12345.0123456789abcdef.tmp");
        let res_tmp = resume.join("abcd.resume.12345.fedcba9876543210.tmp");
        assert!(!cfg_tmp.exists() && !res_tmp.exists());
        assert_eq!(fs::read(tmp.0.join("unrelated.tmp"))?, b"keep");
        assert_eq!(fs::read(resume.join("abcd.resume"))?, b"real");
        assert_eq!(fs::read(resume.join("state.resume.tmp"))?, b"keep-r");
        Ok(())
    }
}
