#![forbid(unsafe_code)]
//! Persistence/boot regressions: unflushed blocks never seed, bandwidth survives restart,
//! stale files are caught, and unreadable, oversize or mismatched state is survived.

#[path = "hardening_chaos/common.rs"]
mod common;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

use common::{Built, Fixture, TestResult, build, pattern};
use tr_codec::bitfield::Bitfield;
use tr_codec::json::Value;
use tr_codec::resume::{self, ResumeData, SpeedLimitResume};
use tr_codec::{InfoHash, Style};
use tr_engine::bandwidth::TorrentKey;
use tr_engine::session::init::StartupState;
use tr_engine::torrent::TorrentState;
use tr_engine::{
    Engine, EngineSeams, EnvMode, TorrentAction, TorrentGetFormat, TorrentGetIds, TorrentGetReq,
    acquire_config_lock,
};

const PIECE: u32 = 32 * 1024;

fn write_resume(fx: &Fixture, built: &Built, data: &ResumeData) -> TestResult<Vec<u8>> {
    fs::create_dir_all(fx.config.join("resume"))?;
    let bytes = resume::encode(data, Style::Tr5);
    fs::write(built.resume_path(fx), &bytes)?;
    Ok(bytes)
}

async fn start(fx: &Fixture, extra: &str) -> TestResult<Engine> {
    let seams = EngineSeams {
        env: EnvMode::Fixed(Default::default()),
        ..EngineSeams::default()
    };
    Ok(Engine::start(fx.config(extra)?, seams, acquire_config_lock(&fx.config)?).await?)
}

fn bits(count: usize, set: &[usize]) -> Bitfield {
    let mut bitfield = Bitfield::new(count);
    set.iter().for_each(|&i| bitfield.set(i, true));
    bitfield
}

fn mtime(path: &Path) -> TestResult<i64> {
    let mod_t = fs::metadata(path)?.modified()?;
    Ok(i64::try_from(mod_t.duration_since(UNIX_EPOCH)?.as_secs())?)
}

fn boot_one<'a>(
    state: &'a StartupState,
    hash: &InfoHash,
) -> TestResult<&'a tr_engine::torrent::state::TorrentEntry> {
    let id = state.torrents.id_by_hash(hash).ok_or("dropped")?;
    Ok(state.torrents.torrents.get(&id).ok_or("missing entry")?)
}

fn boot(fx: &Fixture) -> TestResult<StartupState> {
    let cfg = fx.config("")?;
    let seams = EngineSeams {
        env: EnvMode::Fixed(Default::default()),
        ..EngineSeams::default()
    };
    let mut state = StartupState::load(&cfg, &seams)?;
    let _ = state.load_torrents(&cfg, &seams, false)?;
    Ok(state)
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

#[test]
fn resume_claiming_unflushed_blocks_boots_them_as_missing() -> TestResult {
    let fx = Fixture::new("unflushed")?;
    let a = pattern(PIECE as usize, 2);
    let b = pattern(PIECE as usize, 6);
    let built = build("pack", &[("a.bin", a.clone()), ("b.bin", b)], PIECE)?;
    built.store(&fx)?;
    let r = ResumeData {
        pieces: Some(bits(2, &[0, 1])),
        blocks: Some(bits(4, &[0, 1, 2, 3])),
        ..ResumeData::default()
    };
    write_resume(&fx, &built, &r)?;
    // (b) Existing empty download_dir without timestamps (unmounted mount point):
    // stop with "No data found!", preserve progress, set preserve_resume, and never seed.
    let unmounted = boot(&fx)?;
    let u = boot_one(&unmounted, &built.hash)?;
    assert_eq!(u.torrent.state, TorrentState::Stopped);
    assert_eq!(u.flags.local_error.as_deref(), Some("No data found!"));
    assert_eq!(u.torrent.checked_pieces.count(), 2);
    assert_eq!(u.torrent.completed_blocks.count(), 4);
    assert!(unmounted.preserve_resume.contains(&built.hash));
    // (a) `a.bin` flushed (`found == 1`) while `b.bin` missing: clear piece 1 & blocks 2..4.
    fs::create_dir_all(fx.download.join("pack"))?;
    fs::write(fx.download.join("pack/a.bin"), &a)?;
    let state = boot(&fx)?;
    let e = boot_one(&state, &built.hash)?;
    assert!(e.torrent.checked_pieces.test(0) && !e.torrent.checked_pieces.test(1));
    assert_eq!(e.torrent.completed_blocks.count(), 2);
    assert!(!e.torrent.completed_blocks.test(2) && !e.torrent.completed_blocks.test(3));
    assert_eq!(e.torrent.state, TorrentState::Verifying);
    Ok(())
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
    let state = boot(&fx)?;
    let id = state.torrents.id_by_hash(&built.hash).ok_or("dropped")?;
    let att = state.bandwidth.torrent(TorrentKey::from(id)).ok_or("att")?;
    assert_eq!(att.group.as_deref(), Some("slow"));
    assert_eq!(att.limits.download, Some(64_000));
    let engine = start(&fx, "").await?;
    let handle = engine.handle();
    assert_eq!(handle.load_torrents(false).await?, 1);
    let f = "group download_limit download_limited bandwidth_priority";
    let req = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields: f.split_whitespace().map(str::to_owned).collect(),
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

#[test]
fn file_truncated_or_touched_while_stopped_is_reverified_at_boot() -> TestResult {
    let fx = Fixture::new("stale")?;
    let a = pattern(PIECE as usize, 2);
    let built = build(
        "pack",
        &[("a.bin", a.clone()), ("b.bin", pattern(PIECE as usize, 6))],
        PIECE,
    )?;
    built.store(&fx)?;
    built.write_payload(&fx, "")?;
    let (pa, pb) = (
        fx.download.join("pack/a.bin"),
        fx.download.join("pack/b.bin"),
    );
    let (ma, mb) = (mtime(&pa)?, mtime(&pb)?);
    let r = ResumeData {
        pieces: Some(bits(2, &[0, 1])),
        blocks: Some(bits(4, &[0, 1, 2, 3])),
        mtimes: vec![ma, mb],
        ..ResumeData::default()
    };
    write_resume(&fx, &built, &r)?;
    fs::write(&pa, a.get(..a.len() / 2).unwrap_or_default())?;
    let later = UNIX_EPOCH + Duration::from_secs(u64::try_from(mb + 100)?);
    let f = fs::OpenOptions::new().write(true).open(&pb)?;
    f.set_modified(later)?;
    let state = boot(&fx)?;
    let e = boot_one(&state, &built.hash)?;
    assert!(!e.torrent.checked_pieces.test(0) && !e.torrent.checked_pieces.test(1));
    assert_eq!(e.torrent.state, TorrentState::Verifying);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn unreadable_resume_is_never_overwritten_with_blank() -> TestResult {
    let fx = Fixture::new("unreadable")?;
    let built = solo(&fx, 2, 8)?;
    let r = ResumeData {
        blocks: Some(bits(4, &[0, 1])),
        ..ResumeData::default()
    };
    let original = write_resume(&fx, &built, &r)?;
    let path = built.resume_path(&fx);
    let mode = |b| fs::set_permissions(&path, fs::Permissions::from_mode(b));
    mode(0o000)?;
    let engine = start(&fx, "").await?;
    assert_eq!(engine.handle().load_torrents(false).await?, 1);
    let (report, _lock) = engine.close(Duration::from_secs(8)).await;
    mode(0o644)?;
    assert!(!report.timed_out);
    assert_eq!(fs::read(&path)?, original);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn oversize_dht_state_does_not_abort_boot() -> TestResult {
    let fx = Fixture::new("dht")?;
    solo(&fx, 1, 1)?;
    fs::write(fx.config.join("dht.dat"), vec![b'd'; 40_000])?;
    let engine = start(&fx, r#""dht_enabled":true"#).await?;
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
    let state = boot(&fx)?;
    let e = boot_one(&state, &built.hash)?;
    assert_eq!(e.torrent.state, TorrentState::Verifying);
    assert_eq!(e.torrent.completed_blocks.count(), 0);
    assert!(e.flags.local_error.is_none());
    Ok(())
}

#[test]
fn partial_resume_with_zero_mtimes_restarts_running_when_part_exists() -> TestResult {
    let fx = Fixture::new("partial-zero-mtimes")?;
    let built = solo(&fx, 2, 11)?;
    let part = fx.download.join("solo.part");
    fs::write(&part, vec![0u8; PIECE as usize * 2])?;
    let r = ResumeData {
        paused: Some(false),
        pieces: Some(bits(2, &[0])),
        blocks: Some(bits(4, &[0, 1])),
        mtimes: vec![0],
        ..ResumeData::default()
    };
    write_resume(&fx, &built, &r)?;
    let state = boot(&fx)?;
    let e = boot_one(&state, &built.hash)?;
    assert_eq!(e.torrent.state, TorrentState::Running);
    assert!(e.flags.local_error.is_none());
    assert!(e.torrent.checked_pieces.test(0) && !e.torrent.checked_pieces.test(1));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn recovered_no_data_torrent_resumes_persisting_state() -> TestResult {
    let fx = Fixture::new("recover-preserve")?;
    let built = solo(&fx, 1, 7)?;
    let r = ResumeData {
        paused: Some(false),
        pieces: Some(bits(1, &[0])),
        blocks: Some(bits(2, &[0, 1])),
        ..ResumeData::default()
    };
    let original = write_resume(&fx, &built, &r)?;
    let engine = start(&fx, "").await?;
    let h = engine.handle();
    assert_eq!(h.load_torrents(false).await?, 1);
    built.write_payload(&fx, "")?;
    h.torrent_action(TorrentGetIds::All, TorrentAction::Start)
        .await?;
    h.torrent_set(tr_codec::json::parse(br#"{"labels":["recovered"]}"#)?)
        .await?;
    h.save_state().await?;
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    let saved = fs::read(built.resume_path(&fx))?;
    assert_ne!(saved, original);
    assert_eq!(resume::decode(&saved, None)?.labels, vec!["recovered"]);
    Ok(())
}
