use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

use crate::watchdir::Watchdir;
use crate::watchdir_tests::{COMPAT, Fixture, STRICT, TestResult, close, torrent_bytes};

const WAIT: Duration = Duration::from_secs(3);

#[tokio::test(flavor = "current_thread")]
async fn scan_error_is_retried_not_fatal() -> TestResult {
    let fixture = Fixture::new("scan-error")?;
    let config = fixture.config(COMPAT, true, false)?;
    let engine = fixture.start(config.clone()).await?;
    let handle = engine.handle();
    let mut watch =
        Watchdir::from_config(&config)?.ok_or_else(|| io::Error::other("missing watcher"))?;
    watch.next(&handle).await?;
    fs::set_permissions(&fixture.watch, fs::Permissions::from_mode(0o000))?;
    let failed = tokio::time::timeout(WAIT, watch.next(&handle)).await?;
    fs::set_permissions(&fixture.watch, fs::Permissions::from_mode(0o755))?;
    failed?;
    fs::write(fixture.watch.join("late.torrent"), torrent_bytes()?)?;
    tokio::time::timeout(WAIT, watch.next(&handle)).await??;
    assert!(fixture.watch.join("late.torrent.added").is_file());
    close(engine).await;
    Ok(())
}

async fn link_case(profile: tr_engine::PrivacyProfile) -> TestResult<Fixture> {
    let fixture = Fixture::new("links")?;
    let target = fixture.watch.join("fixture.data");
    fs::write(&target, torrent_bytes()?)?;
    std::os::unix::fs::symlink("fixture.data", fixture.watch.join("link.torrent"))?;
    let config = fixture.config(profile, true, false)?;
    let engine = fixture.start(config.clone()).await?;
    let handle = engine.handle();
    let mut watch =
        Watchdir::from_config(&config)?.ok_or_else(|| io::Error::other("missing watcher"))?;
    watch.next(&handle).await?;
    close(engine).await;
    Ok(fixture)
}

#[tokio::test(flavor = "current_thread")]
async fn compat_ingests_symlinked_torrent() -> TestResult {
    let fixture = link_case(COMPAT).await?;
    let added = fixture.watch.join("link.torrent.added");
    assert!(added.is_symlink());
    assert!(!fixture.watch.join("link.torrent").is_symlink());
    assert!(fixture.watch.join("fixture.data").is_file());
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn strict_skips_symlinked_torrent() -> TestResult {
    let fixture = link_case(STRICT).await?;
    let added = fixture.watch.join("link.torrent.added");
    assert!(fixture.watch.join("link.torrent").is_symlink());
    assert!(!added.exists() && !added.is_symlink());
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn duplicate_watchdir_add_syncs_stored_file_even_when_pending_queue_is_empty() -> TestResult {
    let fixture = Fixture::new("dup-sync")?;
    let config = fixture.config(COMPAT, true, true)?;
    let engine = fixture.start(config.clone()).await?;
    let handle = engine.handle();
    let bytes = torrent_bytes()?;
    let added = handle
        .torrent_add(serde_json::json!({"metainfo": tr_codec::base64_encode(&bytes)}))
        .await?;
    let hash = added
        .get("torrent_added")
        .and_then(|v| v.get("hash_string"))
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| io::Error::other("missing hash_string"))?
        .to_owned();
    // Drain pending_sync_torrents so the queue is guaranteed empty before the duplicate add.
    handle.save_state().await?;

    let stored = fixture
        .config
        .join("torrents")
        .join(format!("{hash}.torrent"));
    let held = fixture.config.join("torrents").join(format!("{hash}.held"));
    assert!(stored.is_file());
    fs::rename(&stored, &held)?;

    let mut watch =
        Watchdir::from_config(&config)?.ok_or_else(|| io::Error::other("missing watcher"))?;
    let input = fixture.watch.join("dup.torrent");
    fs::write(&input, &bytes)?;
    tokio::time::timeout(WAIT, watch.next(&handle)).await??;
    // Syncing the missing stored file failed, so watchdir must leave the input intact on disk.
    assert!(input.is_file());

    // Once the stored file is present again, duplicate sync succeeds and watchdir finalizes it.
    fs::rename(&held, &stored)?;
    tokio::time::timeout(WAIT, watch.next(&handle)).await??;
    assert!(!input.exists());
    close(engine).await;
    Ok(())
}
