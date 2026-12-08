use std::fs;
use std::io;

use crate::watchdir::Watchdir;
use crate::watchdir_tests::{COMPAT, Fixture, TestResult, close, torrent_bytes};

#[tokio::test(flavor = "current_thread")]
async fn duplicate_finalizes_cleanly_without_counting_as_added() -> TestResult {
    let fixture = Fixture::new("dup")?;
    let config = fixture.config(COMPAT, true, false)?;
    let engine = fixture.start(config.clone()).await?;
    let handle = engine.handle();
    let mut watch =
        Watchdir::from_config(&config)?.ok_or_else(|| io::Error::other("missing watcher"))?;
    watch.next(&handle).await?;
    let bytes = torrent_bytes()?;
    fs::write(fixture.watch.join("first.torrent"), &bytes)?;
    watch.next(&handle).await?;
    assert!(fixture.watch.join("first.torrent.added").is_file());
    assert_eq!(watch.take_telemetry(), (1, 0));

    fs::write(fixture.watch.join("second.torrent"), &bytes)?;
    watch.next(&handle).await?;
    assert!(fixture.watch.join("second.torrent.added").is_file());
    assert!(!fixture.watch.join("second.torrent").exists());
    assert_eq!(watch.take_telemetry(), (0, 0));
    close(engine).await;
    Ok(())
}
