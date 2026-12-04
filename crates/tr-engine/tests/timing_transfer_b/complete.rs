//! P1-12, P1-21: completion triggers MoveTo + Done; relocation and missing data force verify.

use std::fs;

use super::common::{Env, TestResult, add, field, obj, path_value, pattern, shutdown, wait_field};

#[tokio::test(flavor = "current_thread")]
async fn verify_completion_with_unwanted_file_moves_data_out_of_incomplete() -> TestResult {
    let env = Env::new("done")?;
    let (a, b) = (pattern(32_768, 4), pattern(32_768, 5));
    // Only the wanted file exists, already sitting in the incomplete dir under its final name (default partial renames on).
    let inc = env.root.join("inc");
    env.write(&inc, "set/a.bin", &a)?;
    let torrent = env.torrent(
        "set",
        &[("a.bin", a.clone()), ("b.bin", b)],
        16_384,
        &[],
        &[],
    )?;
    let extra = format!(
        r#","incomplete_dir":{:?},"incomplete_dir_enabled":true"#,
        inc.to_string_lossy()
    );
    let engine = env.start(&extra).await?;
    let handle = engine.handle();
    add(
        &handle,
        vec![
            ("filename", path_value(&torrent)),
            ("download_dir", path_value(&env.download)),
            ("incomplete_dir", path_value(&inc)),
            ("files_unwanted", vec![1i64].into()),
            ("paused", false.into()),
        ],
    )
    .await?;
    wait_field(&handle, "left_until_done", 30, |v| v.as_i64() == Some(0)).await?;
    wait_field(&handle, "download_dir", 30, |v| {
        v.as_str().is_some_and(|d| !d.contains("inc"))
    })
    .await?;
    let landed = env.download.join("set/a.bin");
    for _ in 0..200 {
        if landed.exists() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }
    shutdown(engine).await;
    assert_eq!(fs::read(landed)?, a);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn verify_completion_with_part_file_strips_suffix_and_moves_out_of_incomplete() -> TestResult
{
    let env = Env::new("done_part")?;
    let (a, b) = (pattern(32_768, 4), pattern(32_768, 5));
    // Only the wanted file exists, already sitting in the incomplete dir under its final name (default partial renames on).
    let inc = env.root.join("inc");
    env.write(&inc, "set/a.bin.part", &a)?;
    let torrent = env.torrent(
        "set",
        &[("a.bin", a.clone()), ("b.bin", b)],
        16_384,
        &[],
        &[],
    )?;
    let extra = format!(
        r#","incomplete_dir":{:?},"incomplete_dir_enabled":true"#,
        inc.to_string_lossy()
    );
    let engine = env.start(&extra).await?;
    let handle = engine.handle();
    add(
        &handle,
        vec![
            ("filename", path_value(&torrent)),
            ("download_dir", path_value(&env.download)),
            ("incomplete_dir", path_value(&inc)),
            ("files_unwanted", vec![1i64].into()),
            ("paused", false.into()),
        ],
    )
    .await?;
    wait_field(&handle, "left_until_done", 30, |v| v.as_i64() == Some(0)).await?;
    wait_field(&handle, "download_dir", 30, |v| {
        v.as_str().is_some_and(|d| !d.contains("inc"))
    })
    .await?;
    let landed = env.download.join("set/a.bin");
    for _ in 0..200 {
        if landed.exists() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }
    shutdown(engine).await;
    assert!(!env.download.join("set/a.bin.part").exists());
    assert_eq!(fs::read(landed)?, a);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn set_location_without_move_and_deleted_files_force_missing_data_fault() -> TestResult {
    let env = Env::new("verify")?;
    let a = pattern(40_000, 8);
    env.write(&env.download, "a.bin", &a)?;
    let torrent = env.torrent("a.bin", &[("a.bin", a)], 16 * 1024, &[], &[])?;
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
    wait_field(&handle, "percent_done", 30, |v| v.as_f64() == Some(1.0)).await?;
    // Pointing at an empty directory without moving must re-verify and find nothing.
    let empty = env.root.join("empty");
    fs::create_dir_all(&empty)?;
    handle
        .torrent_set_location(obj([
            ("ids", id.into()),
            ("location", path_value(&empty)),
            ("move", false.into()),
        ]))
        .await?;
    wait_field(&handle, "percent_done", 30, |v| v.as_f64() == Some(0.0)).await?;
    // Back to the data, then delete it and Start: the missing data must surface as a fault.
    handle
        .torrent_set_location(obj([
            ("ids", id.into()),
            ("location", path_value(&env.download)),
            ("move", false.into()),
        ]))
        .await?;
    wait_field(&handle, "percent_done", 30, |v| v.as_f64() == Some(1.0)).await?;
    fs::remove_file(env.download.join("a.bin"))?;
    let _ = handle
        .torrent_action(
            tr_engine::TorrentGetIds::All,
            tr_engine::TorrentAction::Start,
        )
        .await;
    let error = wait_field(&handle, "error_string", 30, |v| {
        v.as_str().is_some_and(|e| !e.is_empty())
    })
    .await;
    let pct = field(&handle, "percent_done").await?;
    assert!(
        error.is_ok() || pct.as_f64() == Some(0.0),
        "missing data went unnoticed"
    );
    shutdown(engine).await;
    Ok(())
}
