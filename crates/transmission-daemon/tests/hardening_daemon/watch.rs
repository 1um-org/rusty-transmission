//! Watchdir: symlinks are ignored and failed files are cached by (mtime, len).

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::time::{Duration, SystemTime};

use nix::sys::stat::{UtimensatFlags, utimensat};
use nix::sys::time::TimeSpec;
use serde_json::json;

use crate::common::TestResult;
use crate::support::{fresh_dir, launch, launch_profile, magnet, torrent_count, wait_until};

const GOOD: &str = "1111111111111111111111111111111111111111";
const HIDDEN: &str = "2222222222222222222222222222222222222222";
const FLIP: &str = "3333333333333333333333333333333333333333";

fn watch_settings(watch: &Path) -> serde_json::Value {
    json!({"watch_dir_enabled":true,"watch_dir":watch,"watch_dir_force_generic":true,
        "start_added_torrents":false})
}

fn set_mtime(path: &Path, when: SystemTime) -> TestResult {
    let since = when.duration_since(SystemTime::UNIX_EPOCH)?;
    let stamp = TimeSpec::from(since);
    utimensat(
        nix::fcntl::AT_FDCWD,
        path,
        &stamp,
        &stamp,
        UtimensatFlags::FollowSymlink,
    )?;
    Ok(())
}

#[test]
fn symlinked_inputs_are_not_followed() -> TestResult {
    let dir = fresh_dir("hd-symlink")?;
    let (cfg, downloads, watch) = (dir.join("cfg"), dir.join("dl"), dir.join("watch"));
    for sub in [&cfg, &downloads, &watch] {
        fs::create_dir(sub)?;
    }
    let outside = dir.join("outside.txt");
    fs::write(&outside, magnet(HIDDEN))?;
    symlink(&outside, watch.join("link.magnet"))?;
    fs::write(watch.join("real.magnet"), magnet(GOOD))?;
    let mut settings = watch_settings(&watch);
    if let Some(map) = settings.as_object_mut() {
        map.insert("download_dir".into(), json!(downloads));
    }
    let daemon = launch_profile(&cfg, &settings, false, true)?;
    let token = daemon.endpoint.session()?;
    wait_until("regular file ingested", 10, || {
        Ok(watch.join("real.magnet.added").exists())
    })?;
    std::thread::sleep(Duration::from_millis(2500));
    assert!(watch.join("link.magnet").is_symlink());
    assert!(!watch.join("link.magnet.added").exists());
    assert_eq!(torrent_count(&daemon.endpoint, &token)?, 1);
    drop(daemon);
    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn failed_file_is_not_retried_until_mtime_or_length_changes() -> TestResult {
    let dir = fresh_dir("hd-failcache")?;
    let watch = dir.join("watch");
    fs::create_dir(&watch)?;
    let valid = magnet(FLIP);
    let broken = format!("xxxxxx{}", valid.get(6..).unwrap_or_default());
    assert_eq!(valid.len(), broken.len());
    let file = watch.join("flip.magnet");
    fs::write(&file, &broken)?;
    let stamp = fs::metadata(&file)?.modified()?;
    let daemon = launch(&dir, &watch_settings(&watch), false)?;
    let token = daemon.endpoint.session()?;
    std::thread::sleep(Duration::from_millis(2500));
    assert!(file.exists() && torrent_count(&daemon.endpoint, &token)? == 0);
    // Same length and same mtime but now valid: the cached failure suppresses a retry.
    fs::write(&file, &valid)?;
    set_mtime(&file, stamp)?;
    std::thread::sleep(Duration::from_millis(3000));
    assert!(
        file.exists(),
        "unchanged (path, mtime, len) must not be retried"
    );
    assert_eq!(torrent_count(&daemon.endpoint, &token)?, 0);
    // A new mtime makes it eligible again.
    set_mtime(&file, stamp + Duration::from_secs(5))?;
    wait_until("modified file retried", 10, || {
        Ok(watch.join("flip.magnet.added").exists())
    })?;
    assert_eq!(torrent_count(&daemon.endpoint, &token)?, 1);
    Ok(())
}
