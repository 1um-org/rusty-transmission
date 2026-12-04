//! P0-4, P1-13: seeding keeps a cached layout and survives files vanishing during a move.

use std::fs;
use std::time::{Duration, Instant};

use super::common::{Env, TestResult, add, field, obj, path_value, pattern, shutdown, wait_field};

const FILES: usize = 64;

#[tokio::test(flavor = "current_thread")]
async fn many_file_seed_serves_from_cached_layout_without_probe_storm() -> TestResult {
    let env = Env::new("many")?;
    let names: Vec<String> = (0..FILES).map(|i| format!("f{i:02}.bin")).collect();
    let files: Vec<(&str, Vec<u8>)> = names
        .iter()
        .enumerate()
        .map(|(i, n)| (n.as_str(), pattern(4096, i as u8)))
        .collect();
    for (n, d) in &files {
        env.write(&env.download, &format!("many/{n}"), d)?;
    }
    let torrent = env.torrent("many", &files, 16 * 1024, &[], &[])?;
    let engine = env.start("").await?;
    let handle = engine.handle();
    add(
        &handle,
        vec![
            ("filename", path_value(&torrent)),
            ("download_dir", path_value(&env.download)),
            ("paused", false.into()),
        ],
    )
    .await?;
    wait_field(&handle, "status", 30, |v| v.as_i64() == Some(6)).await?;
    // Repeated engine round-trips while seeding stay fast: no per-file probing on the hot path.
    let start = Instant::now();
    for _ in 0..50 {
        field(&handle, "percent_done").await?;
    }
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "{:?}",
        start.elapsed()
    );
    assert_eq!(field(&handle, "error_string").await?.as_str(), Some(""));
    shutdown(engine).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn file_vanishing_during_move_does_not_stop_the_seed() -> TestResult {
    let env = Env::new("enoent")?;
    let (a, b) = (pattern(40_000, 1), pattern(40_000, 2));
    env.write(&env.download, "set/a.bin", &a)?;
    env.write(&env.download, "set/b.bin", &b)?;
    let torrent = env.torrent("set", &[("a.bin", a), ("b.bin", b)], 16 * 1024, &[], &[])?;
    let engine = env.start("").await?;
    let handle = engine.handle();
    let id = add(
        &handle,
        vec![
            ("filename", path_value(&torrent)),
            ("download_dir", path_value(&env.download)),
            ("paused", false.into()),
        ],
    )
    .await?;
    wait_field(&handle, "status", 30, |v| v.as_i64() == Some(6)).await?;
    fs::remove_file(env.download.join("set/b.bin"))?;
    let dest = env.root.join("dest");
    fs::create_dir_all(&dest)?;
    let _ = handle
        .torrent_set_location(obj([
            ("ids", id.into()),
            ("location", path_value(&dest)),
            ("move", true.into()),
        ]))
        .await;
    let status = field(&handle, "status").await?;
    let error = field(&handle, "error_string").await?;
    assert!(
        !error.as_str().is_some_and(|e| e.contains("upload")),
        "{error}"
    );
    assert_ne!(status.as_i64(), Some(0), "torrent was stopped: {error}");
    shutdown(engine).await;
    Ok(())
}
