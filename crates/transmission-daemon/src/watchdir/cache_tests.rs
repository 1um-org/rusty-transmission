use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use nix::fcntl::AT_FDCWD;
use nix::fcntl::AtFlags;
use nix::sys::stat::{FileStat, fstatat};

use super::{FailKey, MAX_FAILED_ENTRIES, fail_key, record_failed_key, regular, unchanged};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn scratch(label: &str) -> TestResult<PathBuf> {
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir = std::env::temp_dir()
        .canonicalize()?
        .join(format!("tr-wcache-{label}-{}-{stamp}", std::process::id()));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn lstat(path: &std::path::Path) -> io::Result<FileStat> {
    fstatat(AT_FDCWD, path, AtFlags::AT_SYMLINK_NOFOLLOW).map_err(io::Error::from)
}

fn set_mtime(path: &std::path::Path, secs: u64) -> TestResult {
    let file = fs::File::options().write(true).open(path)?;
    file.set_modified(UNIX_EPOCH + Duration::from_secs(secs))?;
    Ok(())
}

#[test]
fn symlinks_are_never_regular_in_either_profile() -> TestResult {
    let dir = scratch("links")?;
    let target = dir.join("real.torrent");
    let alias = dir.join("alias.torrent");
    fs::write(&target, b"x")?;
    std::os::unix::fs::symlink("real.torrent", &alias)?;
    for strict in [false, true] {
        assert!(regular(&lstat(&target)?, strict));
        assert!(!regular(&lstat(&alias)?, strict));
    }
    fs::remove_dir_all(&dir)?;
    Ok(())
}

#[test]
fn failed_cache_key_changes_only_with_mtime_or_len() -> TestResult {
    let dir = scratch("key")?;
    let path = dir.join("bad.torrent");
    fs::write(&path, b"bad")?;
    set_mtime(&path, 1_000_000)?;
    let first = lstat(&path)?;
    let key = fail_key(&first);

    let mut failed: HashMap<OsString, FailKey> = HashMap::new();
    failed.insert("bad.torrent".into(), key);
    // Unchanged file: the retry is skipped.
    assert_eq!(
        failed.get(std::ffi::OsStr::new("bad.torrent")),
        Some(&fail_key(&lstat(&path)?))
    );
    assert!(unchanged(&first, &lstat(&path)?));

    // New mtime, same length: key changes, so a retry is allowed.
    set_mtime(&path, 1_000_100)?;
    let touched = fail_key(&lstat(&path)?);
    assert_ne!(touched, key);

    // New length, same mtime: key changes too.
    fs::write(&path, b"longer")?;
    set_mtime(&path, 1_000_100)?;
    let resized = fail_key(&lstat(&path)?);
    assert_ne!(resized, touched);
    assert_eq!(resized.2, 6);
    fs::remove_dir_all(&dir)?;
    Ok(())
}

#[test]
fn s5_failed_cap_eviction_does_not_arm_retry_spin() {
    let mut failed: HashMap<OsString, FailKey> = HashMap::new();
    for i in 0..MAX_FAILED_ENTRIES {
        assert!(
            record_failed_key(&mut failed, OsString::from(format!("f{i:04}")), (1, 0, 1)),
            "first insert below cap should request one retry"
        );
    }
    assert_eq!(failed.len(), MAX_FAILED_ENTRIES);
    // Updating an existing key does not re-arm retry.
    assert!(!record_failed_key(
        &mut failed,
        OsString::from("f0000"),
        (2, 0, 1)
    ));
    // Evicting at cap MUST NOT arm retry (prevents tight CPU spin when > 4096 invalid files exist).
    for i in 0..64 {
        assert!(
            !record_failed_key(
                &mut failed,
                OsString::from(format!("overflow{i:02}")),
                (1, 0, 1)
            ),
            "evicting at MAX_FAILED_ENTRIES must not set retry = true"
        );
        assert_eq!(failed.len(), MAX_FAILED_ENTRIES);
    }
}
