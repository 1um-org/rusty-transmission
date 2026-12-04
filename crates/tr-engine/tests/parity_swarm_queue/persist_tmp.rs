#![forbid(unsafe_code)]
//! X-17b: a failed state save leaves no `*.tmp` files behind.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::Duration;

use super::common::{Fixture, TestResult, build, pattern};
use super::start;
use tr_codec::json::parse;

fn count_tmp(dir: &Path) -> TestResult<usize> {
    let mut found = 0;
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            found += count_tmp(&path)?;
        } else if path.extension().is_some_and(|e| e == "tmp")
            || path.to_string_lossy().contains(".tmp")
        {
            found += 1;
        }
    }
    Ok(found)
}

fn chmod(path: &Path, mode: u32) -> TestResult {
    Ok(fs::set_permissions(path, fs::Permissions::from_mode(mode))?)
}

#[tokio::test(flavor = "current_thread")]
async fn failed_save_on_read_only_config_leaves_no_tmp() -> TestResult {
    let fx = Fixture::new("savetmp")?;
    let built = build("t", &[("f.bin", pattern(32 * 1024, 3))], 16 * 1024)?;
    built.store(&fx)?;
    let engine = start(&fx, "").await?;
    let handle = engine.handle();
    assert_eq!(handle.load_torrents(true).await?, 1);
    handle.save_state().await?;
    handle
        .session_set(parse(br#"{"speed_limit_down":77}"#)?)
        .await?;
    let dirs = [
        fx.config.join("resume"),
        fx.config.join("torrents"),
        fx.config.clone(),
    ];
    for dir in dirs.iter().filter(|d| d.is_dir()) {
        chmod(dir, 0o555)?;
    }
    let result = handle.save_state().await;
    for dir in dirs.iter().rev().filter(|d| d.is_dir()) {
        chmod(dir, 0o755)?;
    }
    assert!(result.is_err(), "save into a read-only config must fail");
    assert_eq!(count_tmp(&fx.config)?, 0);
    handle.save_state().await?;
    assert_eq!(count_tmp(&fx.config)?, 0);
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn failed_settings_rename_cleans_tmp() -> TestResult {
    let fx = Fixture::new("renametmp")?;
    let engine = start(&fx, "").await?;
    let handle = engine.handle();
    handle.save_state().await?;
    let target = fx.config.join("settings.json");
    let _ = fs::remove_file(&target);
    fs::create_dir(&target)?;
    handle
        .session_set(parse(br#"{"speed_limit_down":78}"#)?)
        .await?;
    assert!(
        handle.save_state().await.is_err(),
        "rename onto a directory must fail"
    );
    assert_eq!(count_tmp(&fx.config)?, 0);
    fs::remove_dir(&target)?;
    let _ = engine.close(Duration::from_secs(8)).await;
    Ok(())
}
