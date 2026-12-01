use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};

use tr_engine::disk::inout::read_at_all;
use tr_engine::disk::lock::write_settings_atomic_with_ebusy_sim;
use tr_engine::{
    EngineError, SettingsRecovery, acquire_config_lock, recover_settings_backup,
    write_settings_atomic,
};

use super::{STRICT, TempDir, TestResult};

const SETTINGS: &str = "settings.json";
const BACKUP: &str = "settings.json.bak";
const TEMP: &str = "settings.json.tmp";
const BACKUP_TEMP: &str = "settings.json.bak.tmp";
const OLD: &[u8] = br#"{
    "rpc-authentication-required": true,
    "rpc-password": "old-fixture",
    "rpc-username": "fixture"
}"#;
const NEW: &[u8] = br#"{"rpc-authentication-required":true,"rpc-password":"new-fixture"}"#;

fn check_saved(temp: &TempDir, bytes: &[u8]) -> TestResult {
    let path = temp.path().join(SETTINGS);
    assert_eq!(fs::read(&path)?, bytes);
    assert_eq!(fs::metadata(path)?.mode() & 0o777, 0o600);
    for name in [BACKUP, TEMP, BACKUP_TEMP] {
        assert!(!temp.path().join(name).try_exists()?, "{name}");
    }
    Ok(())
}

fn seed(existing: Option<&[u8]>) -> TestResult {
    let temp = TempDir::new("settings-seed")?;
    let path = temp.path();
    let lock = acquire_config_lock(path)?;
    if let Some(bytes) = existing {
        fs::write(path.join(SETTINGS), bytes)?;
    }
    for name in [TEMP, BACKUP_TEMP] {
        fs::write(path.join(name), b"interrupted")?;
    }
    assert_eq!(
        recover_settings_backup(path, &lock, STRICT)?,
        SettingsRecovery::NeedsSeed
    );
    assert!(!path.join(TEMP).try_exists()?);
    assert!(!path.join(BACKUP_TEMP).try_exists()?);
    write_settings_atomic(path, &lock, STRICT, OLD, true)?;
    check_saved(&temp, OLD)
}

#[test]
fn case_1_missing_file_can_seed() -> TestResult {
    seed(None)
}

#[test]
fn case_2_empty_file_can_seed() -> TestResult {
    seed(Some(b""))
}

#[test]
fn case_3_restore_valid_backup_into_pinned_inode() -> TestResult {
    for invalid in [b"".as_slice(), b"broken"] {
        let temp = TempDir::new("settings-pinned")?;
        let path = temp.path();
        let lock = acquire_config_lock(path)?;
        let settings = path.join(SETTINGS);
        fs::write(&settings, invalid)?;
        fs::write(path.join(BACKUP), OLD)?;
        let pin = fs::File::open(&settings)?;
        let before = pin.metadata()?;
        assert_eq!(
            recover_settings_backup(path, &lock, STRICT)?,
            SettingsRecovery::RestoredFromBackup
        );
        let after = fs::metadata(&settings)?;
        assert_eq!((after.dev(), after.ino()), (before.dev(), before.ino()));
        let mut contents = vec![0; OLD.len()];
        read_at_all(&pin, &mut contents, 0)?;
        assert_eq!(contents, OLD);
        check_saved(&temp, OLD)?;
    }
    Ok(())
}

#[test]
fn case_4_restore_missing_file_by_renaming_backup() -> TestResult {
    let temp = TempDir::new("settings-restore")?;
    let path = temp.path();
    let lock = acquire_config_lock(path)?;
    let backup = path.join(BACKUP);
    fs::write(&backup, OLD)?;
    fs::set_permissions(&backup, fs::Permissions::from_mode(0o644))?;
    let previous = fs::metadata(backup)?;
    assert_eq!(
        recover_settings_backup(path, &lock, STRICT)?,
        SettingsRecovery::RestoredFromBackup
    );
    let restored = fs::metadata(path.join(SETTINGS))?;
    assert_eq!(
        (restored.dev(), restored.ino()),
        (previous.dev(), previous.ino())
    );
    check_saved(&temp, OLD)
}

#[test]
fn case_5_valid_settings_win_over_stale_staging_files() -> TestResult {
    let temp = TempDir::new("settings-stale")?;
    let path = temp.path();
    let lock = acquire_config_lock(path)?;
    write_settings_atomic(path, &lock, STRICT, OLD, true)?;
    for name in [BACKUP, TEMP, BACKUP_TEMP, "unrelated.tmp"] {
        fs::write(path.join(name), b"stale")?;
    }
    let before = fs::metadata(path.join(SETTINGS))?;
    assert_eq!(
        recover_settings_backup(path, &lock, STRICT)?,
        SettingsRecovery::Valid
    );
    assert_eq!(fs::metadata(path.join(SETTINGS))?.ino(), before.ino());
    assert_eq!(fs::read(path.join("unrelated.tmp"))?, b"stale");
    check_saved(&temp, OLD)
}

#[test]
fn case_6_bad_settings_fail_closed() -> TestResult {
    let corrupt = Some(b"{".as_slice());
    let invalid_backup = Some(b"[]".as_slice());
    for (settings, backup) in [
        (corrupt, None),
        (corrupt, invalid_backup),
        (Some(b"".as_slice()), invalid_backup),
        (None, invalid_backup),
    ] {
        let temp = TempDir::new("settings-corrupt")?;
        let path = temp.path();
        let lock = acquire_config_lock(path)?;
        let initial = [
            (SETTINGS, settings),
            (BACKUP, backup),
            (TEMP, Some(b"pending".as_slice())),
            (BACKUP_TEMP, Some(b"pending backup".as_slice())),
        ];
        for (name, bytes) in initial {
            if let Some(bytes) = bytes {
                fs::write(path.join(name), bytes)?;
            }
        }
        assert!(matches!(
            recover_settings_backup(path, &lock, STRICT),
            Err(EngineError::ConfigCorrupt)
        ));
        for (name, bytes) in initial {
            if let Some(bytes) = bytes {
                assert_eq!(fs::read(path.join(name))?, bytes);
            } else {
                assert!(!path.join(name).try_exists()?);
            }
        }
    }
    Ok(())
}

// Inject only the rename error. Staging, backup, inode rewrite, and cleanup use real files.
fn rewrite_pinned(existing: &[u8]) -> TestResult {
    let temp = TempDir::new("settings-busy")?;
    let path = temp.path();
    let lock = acquire_config_lock(path)?;
    let settings = path.join(SETTINGS);
    fs::write(&settings, existing)?;
    fs::set_permissions(&settings, fs::Permissions::from_mode(0o644))?;
    let pin = fs::File::open(&settings)?;
    let before = pin.metadata()?;
    assert!(matches!(
        write_settings_atomic_with_ebusy_sim(path, &lock, STRICT, b"[]", true),
        Err(EngineError::ConfigCorrupt)
    ));
    assert_eq!(fs::read(&settings)?, existing);
    write_settings_atomic_with_ebusy_sim(path, &lock, STRICT, NEW, false)?;
    let after = fs::metadata(settings)?;
    assert_eq!((after.dev(), after.ino()), (before.dev(), before.ino()));
    let mut contents = vec![0; NEW.len()];
    read_at_all(&pin, &mut contents, 0)?;
    assert_eq!(contents, NEW);
    check_saved(&temp, NEW)
}

#[test]
fn case_7_busy_valid_settings_preserve_inode() -> TestResult {
    rewrite_pinned(OLD)
}

#[test]
fn case_8_busy_empty_or_corrupt_settings_receive_valid_replacement() -> TestResult {
    rewrite_pinned(b"")?;
    rewrite_pinned(b"{broken")
}
