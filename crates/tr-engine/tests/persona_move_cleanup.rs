//! A failed `torrent-set-location` move never costs the user files already at the destination.
#![forbid(unsafe_code)]

#[path = "timing_transfer_a/common.rs"]
mod common;
#[path = "../src/seams/temp_root.rs"]
mod temp_root;

use std::fs;

use common::{Env, TestResult, add, field, obj, path_value, pattern, shutdown, wait_field};

#[tokio::test(flavor = "current_thread")]
async fn failed_move_keeps_unrelated_destination_file_and_sources() -> TestResult {
    let env = Env::new("persona-move")?;
    let (a, b) = (pattern(40_000, 3), pattern(40_000, 4));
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
    // The user's own a.bin already lives at the destination; b.bin cannot land (a folder
    // with content squats on its name), so the move fails after a.bin was handled.
    let dest = env.root.join("dest");
    let unrelated = pattern(12_345, 9);
    env.write(&dest, "set/a.bin", &unrelated)?;
    env.write(&dest, "set/b.bin/keep.txt", b"keep")?;
    let result = handle
        .torrent_set_location(obj([
            ("ids", id.into()),
            ("location", path_value(&dest)),
            ("move", true.into()),
        ]))
        .await;
    assert!(result.is_err(), "move onto a squatted name must fail");
    assert_eq!(fs::read(dest.join("set/a.bin"))?, unrelated);
    assert_eq!(fs::read(dest.join("set/b.bin/keep.txt"))?, b"keep");
    let mut left: Vec<_> = fs::read_dir(dest.join("set"))?
        .map(|e| e.map(|e| e.file_name()))
        .collect::<Result<_, _>>()?;
    left.sort();
    assert_eq!(left, ["a.bin", "b.bin"], "no stage or backup left behind");
    assert_eq!(fs::read(env.download.join("set/a.bin"))?, a);
    assert_eq!(fs::read(env.download.join("set/b.bin"))?, b);
    let dir = field(&handle, "download_dir").await?;
    assert_eq!(dir.as_str(), Some(env.download.to_string_lossy().as_ref()));
    shutdown(engine).await;
    Ok(())
}
