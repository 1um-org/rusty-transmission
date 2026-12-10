#![forbid(unsafe_code)]

use std::error::Error;
use std::fs;
use std::path::Path;
use std::time::Duration;

use tr_codec::Style;
use tr_codec::bitfield::Bitfield;
use tr_codec::json::{Value, parse};
use tr_codec::resume::{self, ResumeData, SpeedLimitResume};
use tr_engine::bandwidth::TorrentKey;
use tr_engine::disk::ConfinedDir;
use tr_engine::disk::open_files::{OpenFileRequest, OpenFiles};
use tr_engine::disk::prealloc::Preallocation;
use tr_engine::session::init::StartupState;
use tr_engine::torrent::TorrentState;
use tr_engine::{
    Engine, EngineHandle, EngineSeams, EnvMode, TorrentGetFormat, TorrentGetIds, TorrentGetReq,
    acquire_config_lock,
};

#[path = "hardening_chaos/common.rs"]
mod common;
#[path = "../src/seams/temp_root.rs"]
mod temp_root;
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

const PIECE: u32 = 32 * 1024;

fn write_resume(fx: &Fixture, built: &Built, data: &ResumeData) -> TestResult<Vec<u8>> {
    fs::create_dir_all(fx.config.join("resume"))?;
    let bytes = resume::encode(data, Style::Tr5);
    fs::write(built.resume_path(fx), &bytes)?;
    Ok(bytes)
}

fn bits(count: usize, set: &[usize]) -> Bitfield {
    let mut bitfield = Bitfield::new(count);
    set.iter().for_each(|&i| bitfield.set(i, true));
    bitfield
}

fn solo(fx: &Fixture, pieces: usize, seed: u8) -> TestResult<Built> {
    let built = build(
        "solo",
        &[("solo.bin", pattern(PIECE as usize * pieces, seed))],
        PIECE,
    )?;
    built.store(fx)?;
    Ok(built)
}

fn fixed_seams() -> EngineSeams {
    EngineSeams {
        env: EnvMode::Fixed(Default::default()),
        ..EngineSeams::default()
    }
}

fn boot_state(fx: &Fixture) -> TestResult<StartupState> {
    let (cfg, seams) = (fx.config("")?, fixed_seams());
    let mut state = StartupState::load(&cfg, &seams)?;
    let _ = state.load_torrents(&cfg, &seams, false)?;
    Ok(state)
}

async fn start_fixed(fx: &Fixture, extra: &str) -> TestResult<Engine> {
    let lock = acquire_config_lock(&fx.config)?;
    Ok(Engine::start(fx.config(extra)?, fixed_seams(), lock).await?)
}

#[tokio::test(flavor = "current_thread")]
async fn restored_torrent_reattaches_limits_group_and_priority() -> TestResult {
    let fx = Fixture::new("bandwidth")?;
    let built = solo(&fx, 1, 4)?;
    let grp = br#"{"slow":{"download_limit":50,"download_limited":true}}"#;
    fs::write(fx.config.join("bandwidth-groups.json"), grp)?;
    let lim = SpeedLimitResume {
        speed_bps: Some(64_000),
        use_speed_limit: Some(true),
        use_global_speed_limit: Some(false),
    };
    let r = ResumeData {
        speed_limit_down: Some(lim),
        group: Some("slow".into()),
        bandwidth_priority: Some(1),
        ..ResumeData::default()
    };
    write_resume(&fx, &built, &r)?;
    let state = boot_state(&fx)?;
    let id = state.torrents.id_by_hash(&built.hash).ok_or("dropped")?;
    let att = state.bandwidth.torrent(TorrentKey::from(id)).ok_or("att")?;
    assert_eq!(att.group.as_deref(), Some("slow"));
    assert_eq!(att.limits.download, Some(64_000));
    let engine = start_fixed(&fx, "").await?;
    let handle = engine.handle();
    assert_eq!(handle.load_torrents(false).await?, 1);
    let req = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields: "group download_limit download_limited bandwidth_priority"
            .split_whitespace()
            .map(str::to_owned)
            .collect(),
        format: TorrentGetFormat::Object,
    };
    let rows = handle.torrent_get(req).await?.torrents;
    let v = rows.as_array().and_then(|r| r.first()).ok_or("row")?;
    assert_eq!(v.get("group").and_then(Value::as_str), Some("slow"));
    assert_eq!(v.get("download_limit").and_then(Value::as_u64), Some(64));
    assert_eq!(v.get("download_limited"), Some(&Value::Bool(true)));
    assert_eq!(v.get("bandwidth_priority").and_then(Value::as_i64), Some(1));
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn oversize_dht_state_does_not_abort_boot() -> TestResult {
    let fx = Fixture::new("dht")?;
    solo(&fx, 1, 1)?;
    fs::write(fx.config.join("dht.dat"), vec![b'd'; 40_000])?;
    let engine = start_fixed(&fx, r#""dht_enabled":true"#).await?;
    assert_eq!(engine.handle().load_torrents(false).await?, 1);
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}

#[test]
fn mismatched_resume_bitfield_falls_back_to_cold_verify() -> TestResult {
    let fx = Fixture::new("mismatch")?;
    let built = solo(&fx, 2, 9)?;
    let r = ResumeData {
        blocks: Some(bits(999, &[0, 1, 2])),
        pieces: Some(bits(999, &[0])),
        ..ResumeData::default()
    };
    write_resume(&fx, &built, &r)?;
    let state = boot_state(&fx)?;
    let id = state.torrents.id_by_hash(&built.hash).ok_or("dropped")?;
    let e = state.torrents.torrents.get(&id).ok_or("missing entry")?;
    assert_eq!(e.torrent.state, TorrentState::Verifying);
    assert_eq!(e.torrent.completed_blocks.count(), 0);
    assert!(e.flags.local_error.is_none());
    Ok(())
}
