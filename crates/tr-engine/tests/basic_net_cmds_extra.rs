#![forbid(unsafe_code)]

use std::error::Error;
use std::fs;
use std::path::Path;
use std::time::Duration;

use tr_codec::json::{Value, parse};
use tr_engine::disk::ConfinedDir;
use tr_engine::disk::open_files::{OpenFileRequest, OpenFiles};
use tr_engine::disk::prealloc::Preallocation;
use tr_engine::{
    Engine, EngineHandle, EngineSeams, TorrentGetFormat, TorrentGetIds, TorrentGetReq,
    acquire_config_lock,
};

#[path = "hardening_chaos/common.rs"]
mod common;
use common::{Built, COMPAT, Fixture, build, pattern};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;
type Booted = (Fixture, Built, Engine, EngineHandle);

async fn boot(label: &str, extra: &str) -> TestResult<Booted> {
    let fx = Fixture::new(label)?;
    let files = [
        ("solo/a.bin", pattern(40_000, 1)),
        ("solo/b.bin", pattern(40_000, 2)),
    ];
    let built = build("solo", &files, 16_384)?;
    built.store(&fx)?;
    built.write_payload(&fx, "")?;
    let (cfg, lock) = (fx.config(extra)?, acquire_config_lock(&fx.config)?);
    let engine = Engine::start(cfg, EngineSeams::default(), lock).await?;
    let handle = engine.handle();
    handle.load_torrents(true).await?;
    Ok((fx, built, engine, handle))
}

fn args(text: &str) -> TestResult<Value> {
    Ok(parse(text.as_bytes())?)
}

async fn close_ok(engine: Engine) {
    let (report, _lock) = engine.close(Duration::from_secs(10)).await;
    assert!(!report.timed_out && report.disk_pool_drained);
}

#[tokio::test(flavor = "current_thread")]
async fn rename_path_collision_fails_and_keeps_resume() -> TestResult {
    let (fx, built, engine, h) = boot("rename", "").await?;
    h.save_state().await?;
    let resume = built.resume_path(&fx);
    let before = fs::read(&resume)?;
    assert!(!before.is_empty(), "save_state must write .resume");
    let call = r#"{"ids":[1],"path":"solo/a.bin","name":"b.bin"}"#;
    assert!(h.torrent_rename_path(args(call)?).await.is_err());
    assert_eq!(
        fs::read(fx.download.join("solo/a.bin"))?,
        pattern(40_000, 1)
    );
    assert_eq!(
        fs::read(fx.download.join("solo/b.bin"))?,
        pattern(40_000, 2)
    );
    h.save_state().await?;
    assert_eq!(fs::read(&resume)?, before);
    close_ok(engine).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn remove_with_data_prunes_empty_dirs() -> TestResult {
    let (fx, _built, engine, h) = boot("remove", "").await?;
    assert!(fx.download.join("solo/a.bin").exists());
    h.torrent_remove(args(r#"{"ids":[1],"delete_local_data":true}"#)?)
        .await?;
    assert!(!fx.download.join("solo").exists());
    let req = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields: vec!["id".into()],
        format: TorrentGetFormat::Object,
    };
    assert_eq!(
        h.torrent_get(req).await?.torrents.as_array().map(Vec::len),
        Some(0)
    );
    close_ok(engine).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn torrent_set_rejects_non_string_labels_and_reads_ratio_limit() -> TestResult {
    let (_fx, _built, engine, h) = boot("set", r#""ratio_limit":3.5"#).await?;
    let bad = args(r#"{"ids":[1],"labels":[1]}"#)?;
    assert!(h.torrent_set(bad).await.is_err());
    let req = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields: vec!["seed_ratio_limit".into(), "labels".into()],
        format: TorrentGetFormat::Object,
    };
    let rows = h.torrent_get(req).await?.torrents;
    let row = rows
        .as_array()
        .and_then(|r| r.first())
        .ok_or("missing row")?;
    assert_eq!(
        row.get("seed_ratio_limit").and_then(Value::as_f64),
        Some(3.5)
    );
    assert_eq!(
        row.get("labels").and_then(Value::as_array).map(Vec::len),
        Some(0)
    );
    close_ok(engine).await;
    Ok(())
}

#[test]
fn read_only_open_never_truncates() -> TestResult {
    let fx = Fixture::new("ro")?;
    let path = fx.download.join("keep.bin");
    fs::write(&path, b"payload")?;
    let root = ConfinedDir::open_root(&fx.download, COMPAT)?;
    let mut files = OpenFiles::new();
    let req = |writable| OpenFileRequest {
        root: &root,
        path: Path::new("keep.bin"),
        writable,
        expected_len: 3,
        preallocation: Preallocation::None,
        profile: COMPAT,
    };
    let ro = files.get_or_open(1, 0, req(false))?;
    assert_eq!(ro.as_file().metadata()?.len(), 7);
    assert_eq!(fs::read(&path)?, b"payload");
    // Writable open enforces expected_len truncation, proving read-only skipped it.
    let rw = files.get_or_open(1, 0, req(true))?;
    assert_eq!(rw.as_file().metadata()?.len(), 3);
    assert_eq!(fs::read(&path)?, b"pay");
    Ok(())
}
