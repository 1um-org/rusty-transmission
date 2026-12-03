//! Boot: `load_torrents` restores saved `.torrent` + `.resume` pairs.

use std::fs;
use std::time::{Duration, Instant};

use nix::sys::signal::Signal;
use serde_json::json;

use crate::common::{Daemon, TestResult};
use crate::support::{
    base64, copy_dir, fresh_dir, launch, magnet, rpc, torrent_bytes, torrent_count,
};

const HASH: &str = "0123456789012345678901234567890123456789";

#[test]
fn boot_restores_saved_torrent_and_resume_files() -> TestResult {
    let mut first = Daemon::start("hd-boot-a", &json!({}), false)?;
    let token = first.endpoint.session()?;
    let added = rpc(
        &first.endpoint,
        &token,
        "torrent_add",
        json!({"metainfo": base64(&torrent_bytes()?), "paused": true}),
    )?;
    assert!(added.pointer("/result/torrent_added").is_some(), "{added}");
    let magnet_add = rpc(
        &first.endpoint,
        &token,
        "torrent_add",
        json!({"filename": magnet(HASH), "paused": true}),
    )?;
    assert!(magnet_add.pointer("/result/torrent_added").is_some());
    first.signal(Signal::SIGTERM)?;
    first.wait(Instant::now() + Duration::from_secs(8))?;

    let saved = first.directory.join("torrents");
    let resumes = first.directory.join("resume");
    let has_ext = |dir: &std::path::Path, ext: &str| -> TestResult<usize> {
        let mut count = 0;
        for entry in fs::read_dir(dir)? {
            if entry?.path().extension().is_some_and(|e| e == ext) {
                count += 1;
            }
        }
        Ok(count)
    };
    assert_eq!(has_ext(&saved, "torrent")?, 1);
    assert_eq!(has_ext(&saved, "magnet")?, 1);
    assert_eq!(has_ext(&resumes, "resume")?, 2);

    let dir = fresh_dir("hd-boot-b")?;
    copy_dir(&saved, &dir.join("torrents"))?;
    copy_dir(&resumes, &dir.join("resume"))?;
    drop(first);
    let second = launch(&dir, &json!({}), false)?;
    let token = second.endpoint.session()?;
    assert_eq!(torrent_count(&second.endpoint, &token)?, 2);
    let reply = rpc(
        &second.endpoint,
        &token,
        "torrent_get",
        json!({"fields":["hash_string","status"]}),
    )?;
    let text = reply.to_string();
    assert!(text.contains(HASH), "{text}");
    Ok(())
}
