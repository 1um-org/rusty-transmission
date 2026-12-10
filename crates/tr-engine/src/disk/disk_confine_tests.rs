use std::error::Error;
use std::fs;
use std::io::Result as IoResult;
use std::os::unix::fs::{MetadataExt, symlink};
use std::path::{Path, PathBuf};
use std::time::Duration;

use nix::fcntl::OFlag;

use super::inout::write_at_all;
use super::lock::write_settings_atomic_with_ebusy_sim;
use super::{ConfinedDir, FileOpenOptions};
use crate::{
    ConfigLock, EngineError, PrivacyProfile, SettingsRecovery, acquire_config_lock,
    acquire_config_lock_with_timeout, recover_settings_backup, write_settings_atomic,
};

#[path = "disk_confine_io_tests.rs"]
mod io;

type TestResult = Result<(), Box<dyn Error>>;

const STRICT: PrivacyProfile = PrivacyProfile::VpnStrict;
const COMPAT: PrivacyProfile = PrivacyProfile::UpstreamCompat;
const SETTINGS: &str = "settings.json";
const BACKUP: &str = "settings.json.bak";
const STALE: [&str; 3] = [BACKUP, "settings.json.tmp", "settings.json.bak.tmp"];
const AUTH: &[u8] = br#"{"rpc_authentication_required":true,"rpc_password":"old"}"#;
const NEW: &[u8] = br#"{"rpc_authentication_required":true,"rpc_password":"new"}"#;

struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> IoResult<Self> {
        Self::create(crate::seams::temp_root::unique_temp_root(&format!(
            "tr-engine-{label}"
        )))
    }

    #[cfg(target_os = "linux")]
    fn new_in(base: &Path, label: &str) -> IoResult<Self> {
        let unique = crate::seams::temp_root::unique_temp_root(&format!("tr-engine-{label}"));
        let leaf = unique
            .file_name()
            .ok_or_else(|| std::io::Error::other("temp name has no leaf"))?;
        Self::create(base.canonicalize()?.join(leaf))
    }

    fn create(path: PathBuf) -> IoResult<Self> {
        fs::create_dir(&path)?;
        Ok(Self(path))
    }

    fn path(&self) -> &Path {
        &self.0
    }

    fn lock(&self) -> Result<ConfigLock, EngineError> {
        acquire_config_lock(self.path())
    }

    fn write(&self, name: &str, bytes: &[u8]) -> IoResult<()> {
        fs::write(self.0.join(name), bytes)
    }

    fn assert_no_staging(&self) -> TestResult {
        for entry in STALE {
            assert!(!self.0.join(entry).try_exists()?, "{entry}");
        }
        Ok(())
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn strict_directory_walk_and_regular_file_links() -> TestResult {
    #[cfg(target_os = "linux")]
    let temp = TempDir::new_in(Path::new("/dev/shm"), "confined")?;
    #[cfg(not(target_os = "linux"))]
    let temp = TempDir::new("confined")?;
    let root = ConfinedDir::open_root(temp.path(), STRICT)?;
    let nested = root.create_subdir_all("top/child", STRICT)?;
    assert!(root.stat_entry("top", false)?.st_nlink >= 2);
    let rw = FileOpenOptions::new(OFlag::O_CREAT | OFlag::O_RDWR, 0o600);
    let (file, identity) = nested.open_file("data", rw, STRICT)?;
    write_at_all(&file, b"safe", 0)?;
    fs::hard_link(temp.0.join("top/child/data"), temp.0.join("hard"))?;
    let ro = FileOpenOptions::new(OFlag::O_RDONLY, 0);
    let truncate = FileOpenOptions::new(OFlag::O_WRONLY | OFlag::O_TRUNC, 0);
    for (path, options) in [
        ("hard", truncate),
        ("top/child", ro),
        ("../escape", ro),
        ("/absolute", ro),
        ("bad\0name", ro),
    ] {
        assert!(
            matches!(
                root.open_file(path, options, STRICT),
                Err(EngineError::PathEscape(_))
            ),
            "{path}"
        );
    }
    assert_eq!(root.open_file("hard", ro, COMPAT)?.1, identity);
    assert_eq!(fs::read(temp.0.join("hard"))?, b"safe");

    symlink("top", temp.0.join("linked"))?;
    symlink("top/child/data", temp.0.join("link-file"))?;
    assert!(matches!(
        ConfinedDir::open_root(temp.0.join("linked/child"), STRICT),
        Err(EngineError::PathEscape(_))
    ));
    assert!(matches!(
        root.open_file("linked/child/data", ro, STRICT),
        Err(EngineError::PathEscape(_))
    ));
    assert!(matches!(
        root.open_file("link-file", ro, STRICT),
        Err(EngineError::PathEscape(_))
    ));
    assert_eq!(root.open_file("link-file", ro, COMPAT)?.1, identity);
    Ok(())
}

#[test]
fn settings_cases_one_and_two_seed_fresh_or_empty() -> TestResult {
    for existing in [None, Some(b"".as_slice())] {
        let temp = TempDir::new("seed")?;
        let lock = temp.lock()?;
        if let Some(bytes) = existing {
            temp.write(SETTINGS, bytes)?;
        }
        temp.write("settings.json.tmp", b"stale")?;
        temp.write("settings.json.bak.tmp", b"stale")?;
        assert_eq!(
            recover_settings_backup(temp.path(), &lock, STRICT)?,
            SettingsRecovery::NeedsSeed
        );
        temp.assert_no_staging()?;
        write_settings_atomic(temp.path(), &lock, STRICT, AUTH, true)?;
        assert_eq!(fs::read(temp.0.join(SETTINGS))?, AUTH);
        assert_eq!(fs::metadata(temp.0.join(SETTINGS))?.mode() & 0o777, 0o600);
    }
    Ok(())
}

#[test]
fn settings_cases_three_and_four_restore_auth() -> TestResult {
    for existing in [
        None,
        Some(b"".as_slice()),
        Some(b"not an object".as_slice()),
    ] {
        let temp = TempDir::new("restore")?;
        let lock = temp.lock()?;
        let settings = temp.0.join(SETTINGS);
        let inode = if let Some(bytes) = existing {
            temp.write(SETTINGS, bytes)?;
            Some(fs::metadata(&settings)?.ino())
        } else {
            None
        };
        temp.write(BACKUP, AUTH)?;
        assert_eq!(
            recover_settings_backup(temp.path(), &lock, STRICT)?,
            SettingsRecovery::RestoredFromBackup
        );
        assert_eq!(fs::read(&settings)?, AUTH);
        let restored = fs::metadata(settings)?;
        assert_eq!(restored.mode() & 0o777, 0o600);
        if let Some(inode) = inode {
            assert_eq!(restored.ino(), inode);
        }
        temp.assert_no_staging()?;
    }
    Ok(())
}

#[test]
fn settings_cases_five_and_six_sweep_or_fail_closed() -> TestResult {
    for (settings, backup) in [
        (Some(AUTH), Some(b"bad".as_slice())),
        (Some(b"{broken".as_slice()), None),
        (Some(b"bad".as_slice()), Some(b"bad".as_slice())),
        (Some(b"".as_slice()), Some(b"[]".as_slice())),
        (None, Some(b"{} garbage".as_slice())),
    ] {
        let temp = TempDir::new("recover")?;
        let lock = temp.lock()?;
        for (name, bytes) in [(SETTINGS, settings), (BACKUP, backup)] {
            if let Some(bytes) = bytes {
                temp.write(name, bytes)?;
            }
        }
        temp.write("settings.json.tmp", b"pending")?;
        temp.write("settings.json.bak.tmp", b"backup pending")?;
        temp.write("unrelated.tmp", b"keep")?;
        let result = recover_settings_backup(temp.path(), &lock, STRICT);
        if settings == Some(AUTH) {
            assert_eq!(result?, SettingsRecovery::Valid);
            temp.assert_no_staging()?;
        } else {
            assert!(matches!(result, Err(EngineError::ConfigCorrupt)));
            for (name, bytes) in [(SETTINGS, settings), (BACKUP, backup)] {
                let path = temp.0.join(name);
                if let Some(bytes) = bytes {
                    assert_eq!(fs::read(path)?, bytes);
                } else {
                    assert!(!path.try_exists()?);
                }
            }
            assert_eq!(fs::read(temp.0.join("settings.json.tmp"))?, b"pending");
            assert_eq!(
                fs::read(temp.0.join("settings.json.bak.tmp"))?,
                b"backup pending"
            );
        }
        assert_eq!(fs::read(temp.0.join("unrelated.tmp"))?, b"keep");
    }
    Ok(())
}

#[test]
fn settings_cases_seven_and_eight_ebusy_rewrite_pinned_inode() -> TestResult {
    for existing in [AUTH, b"", b"{broken"] {
        let temp = TempDir::new("ebusy")?;
        let lock = temp.lock()?;
        let path = temp.0.join(SETTINGS);
        temp.write(SETTINGS, existing)?;
        let before = fs::metadata(&path)?;
        assert!(matches!(
            write_settings_atomic(temp.path(), &lock, STRICT, b"[]", true),
            Err(EngineError::ConfigCorrupt)
        ));
        assert_eq!(fs::read(&path)?, existing);
        temp.assert_no_staging()?;
        write_settings_atomic_with_ebusy_sim(temp.path(), &lock, STRICT, NEW, false)?;
        let after = fs::metadata(&path)?;
        assert_eq!((before.dev(), before.ino()), (after.dev(), after.ino()));
        assert_eq!(after.mode() & 0o777, 0o600);
        assert_eq!(fs::read(path)?, NEW);
        temp.assert_no_staging()?;
    }
    Ok(())
}

#[test]
fn lock_contention_and_release() -> TestResult {
    let temp = TempDir::new("lock")?;
    let lock = temp.lock()?;
    let attempt = || {
        acquire_config_lock_with_timeout(
            temp.path(),
            Duration::from_millis(50),
            Duration::from_millis(10),
        )
    };
    assert!(matches!(attempt(), Err(EngineError::ConfigLockContended)));
    drop(lock);
    let _lock = attempt()?;
    Ok(())
}
