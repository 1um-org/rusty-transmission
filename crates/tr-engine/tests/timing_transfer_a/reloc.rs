//! P1-11: a same-filesystem relocate that fails midway rolls back.

use std::fs;

use super::common::{Env, TestResult, add, field, obj, path_value, pattern, shutdown, wait_field};

#[tokio::test(flavor = "current_thread")]
async fn same_fs_relocate_failure_rolls_back_every_moved_file() -> TestResult {
    let env = Env::new("reloc")?;
    let (a, b) = (pattern(40_000, 1), pattern(40_000, 2));
    env.write(&env.download, "set/a.bin", &a)?;
    env.write(&env.download, "set/b.bin", &b)?;
    let torrent = env.torrent(
        "set",
        &[("a.bin", a.clone()), ("b.bin", b.clone())],
        16 * 1024,
        &[],
        &[],
    )?;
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
    wait_field(&handle, "percent_done", 20, |v| v.as_f64() == Some(1.0)).await?;
    // The destination already holds a directory where `b.bin` must land.
    let dest = env.root.join("dest");
    fs::create_dir_all(dest.join("set/b.bin"))?;
    let result = handle
        .torrent_set_location(obj([
            ("ids", id.into()),
            ("location", path_value(&dest)),
            ("move", true.into()),
        ]))
        .await;
    assert!(
        result.is_err(),
        "move into obstructing directory must fail: {result:?}"
    );
    // Same-FS move failed midway on `b.bin`: `a.bin` must roll back and both stay at source.
    let (src_a, src_b) = (
        env.download.join("set/a.bin"),
        env.download.join("set/b.bin"),
    );
    let moved_a = dest.join("set/a.bin");
    assert!(src_a.exists(), "a.bin must be rolled back to source");
    assert!(src_b.exists(), "b.bin must remain at source");
    assert!(!moved_a.exists(), "a.bin must not remain at destination");
    assert!(dest.join("set/b.bin").is_dir(), "obstructing dir intact");
    assert_eq!(fs::read(&src_a)?, a);
    assert_eq!(fs::read(&src_b)?, b);
    let dir = field(&handle, "download_dir").await?;
    assert_eq!(
        dir.as_str(),
        Some(env.download.to_string_lossy().as_ref()),
        "download_dir must remain unchanged after failed move"
    );
    shutdown(engine).await;
    Ok(())
}
