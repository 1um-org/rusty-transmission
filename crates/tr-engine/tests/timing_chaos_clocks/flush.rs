//! P0-5: a failed shutdown flush must never leave `.resume` claiming unflushed blocks.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

use tokio::net::TcpListener;
use tr_engine::spawner::ReactorTasks;
use tr_engine::{Engine, EngineSeams, EnvMode, acquire_config_lock};

use super::common::{
    Fixture, PIECE, TestResult, field, pattern, range_server, torrent, wait_field,
};

fn seams() -> EngineSeams {
    EngineSeams {
        env: EnvMode::Fixed(Default::default()),
        ..EngineSeams::default()
    }
}

#[tokio::test(flavor = "current_thread")]
async fn failed_shutdown_flush_restarts_verifying_not_seeding_zeroes() -> TestResult {
    let payload = pattern(PIECE as usize * 8, 11);
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/payload.bin", listener.local_addr()?);
    // Only the first range request is answered; the rest of the file never arrives.
    let mut tasks = ReactorTasks::default();
    tasks.spawn(range_server(listener, payload.clone(), 1))?;
    let fixture = Fixture::new("flush")?;
    let path = fixture.root.join("payload.bin.torrent");
    fs::write(&path, torrent("payload.bin", &payload, Some(url))?)?;
    let engine = Engine::start(
        fixture.config("")?,
        seams(),
        acquire_config_lock(&fixture.config)?,
    )
    .await?;
    let handle = engine.handle();
    let add = format!(r#"{{"filename":{path:?}}}"#);
    handle
        .torrent_add(tr_codec::json::parse(add.as_bytes())?)
        .await?;
    let progressed = wait_field(&handle, "have_valid", 15, |have| have > 0).await?;
    // Make the flush at shutdown fail: the download tree is no longer writable.
    let mode = |bits| fs::set_permissions(&fixture.download, fs::Permissions::from_mode(bits));
    mode(0o555)?;
    let (report, lock) = engine.close(Duration::from_secs(8)).await;
    mode(0o755)?;
    drop(lock);
    assert!(!report.timed_out);

    let restarted = Engine::start(
        fixture.config("")?,
        seams(),
        acquire_config_lock(&fixture.config)?,
    )
    .await?;
    let handle = restarted.handle();
    assert_eq!(handle.load_torrents(false).await?, 1);
    // Verification settles (status leaves "checking"), and it is not complete.
    assert!(wait_field(&handle, "status", 15, |s| s != 1 && s != 2).await?);
    let total = u64::from(PIECE) * 8;
    let have = field(&handle, "have_valid").await?.unwrap_or(u64::MAX);
    assert!(
        have < total,
        "resume claimed {have}/{total} after a failed flush"
    );
    assert!(field(&handle, "left_until_done").await?.unwrap_or(0) > 0);
    assert!(
        progressed || have == 0,
        "unflushed data was reported without ever progressing"
    );
    assert!(!restarted.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}
