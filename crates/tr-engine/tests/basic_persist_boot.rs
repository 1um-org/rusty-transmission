#![forbid(unsafe_code)]
//! Persistence/boot regressions: unflushed blocks never seed, bandwidth survives restart,
//! stale files are caught, and unreadable, oversize or mismatched state is survived.

#[path = "hardening_chaos/common.rs"]
mod common;
#[path = "../src/seams/temp_root.rs"]
mod temp_root;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

use common::{Built, Fixture, TestResult, build, pattern};
use tr_codec::bitfield::Bitfield;
use tr_codec::json::Value;
use tr_codec::resume::{self, ResumeData};
use tr_codec::{InfoHash, Style};
use tr_engine::{
    Engine, EngineHandle, EngineSeams, EnvMode, TorrentAction, TorrentGetFormat, TorrentGetIds,
    TorrentGetReq, acquire_config_lock, session::init::StartupState, torrent::TorrentState,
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
    s: &'a StartupState,
    h: &InfoHash,
) -> TestResult<&'a tr_engine::torrent::state::TorrentEntry> {
    let id = s.torrents.id_by_hash(h).ok_or("dropped")?;
    Ok(s.torrents.torrents.get(&id).ok_or("missing entry")?)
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

async fn wait_verify(h: &EngineHandle) -> TestResult<(u64, String, f64)> {
    let fields: Vec<String> = ["status", "error_string", "percent_done"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    for _ in 0..200 {
        let req = TorrentGetReq {
            ids: TorrentGetIds::All,
            fields: fields.clone(),
            format: TorrentGetFormat::Object,
        };
        let rows = h.torrent_get(req).await?.torrents;
        let v = rows.as_array().and_then(|r| r.first()).ok_or("row")?;
        let st = v.get("status").and_then(Value::as_u64).ok_or("status")?;
        if st == 0 {
            let err = v.get("error_string").and_then(Value::as_str).unwrap_or("");
            let pct = v.get("percent_done").and_then(Value::as_f64).unwrap_or(0.0);
            return Ok((st, err.to_owned(), pct));
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    Err("verify did not settle".into())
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
    fs::OpenOptions::new()
        .write(true)
        .open(&pb)?
        .set_modified(later)?;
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
    assert!(!report.timed_out && fs::read(&path)? == original);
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
        paused: Some(true),
        pieces: Some(bits(1, &[0])),
        blocks: Some(bits(2, &[0, 1])),
        ..ResumeData::default()
    };
    let original = write_resume(&fx, &built, &r)?;
    let engine = start(&fx, "").await?;
    let h = engine.handle();
    assert_eq!(h.load_torrents(false).await?, 1);
    // Verify while still unmounted preserves resume & progress without wiping pieces/blocks.
    h.torrent_action(TorrentGetIds::All, TorrentAction::Verify)
        .await?;
    let (st1, err1, pct1) = wait_verify(&h).await?;
    h.save_state().await?;
    assert_eq!((st1, err1.as_str()), (0, "No data found!"));
    assert!((pct1 - 1.0).abs() < f64::EPSILON);
    assert_eq!(fs::read(built.resume_path(&fx))?, original);
    // Remount + verify clears preserve_resume and resumes persisting state with piece 0 intact.
    built.write_payload(&fx, "")?;
    h.torrent_action(TorrentGetIds::All, TorrentAction::Verify)
        .await?;
    let (st2, err2, pct2) = wait_verify(&h).await?;
    assert_eq!((st2, err2.as_str()), (0, ""));
    assert!((pct2 - 1.0).abs() < f64::EPSILON);
    h.torrent_set(tr_codec::json::parse(br#"{"labels":["recovered"]}"#)?)
        .await?;
    h.save_state().await?;
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    let saved = fs::read(built.resume_path(&fx))?;
    assert_ne!(saved, original);
    let shape = resume::ResumeShape {
        file_sizes: &[u64::from(PIECE)],
        piece_count: 1,
        block_count: 2,
    };
    let dec = resume::decode(&saved, Some(shape))?;
    assert_eq!(dec.labels, vec!["recovered"]);
    assert!(dec.pieces.as_ref().is_some_and(|p| p.test(0)));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn removing_unreadable_resume_torrent_clears_stale_marker_on_readd() -> TestResult {
    let fx = Fixture::new("unreadable-rm")?;
    let built = solo(&fx, 1, 9)?;
    write_resume(&fx, &built, &ResumeData::default())?;
    fs::set_permissions(built.resume_path(&fx), fs::Permissions::from_mode(0o000))?;
    let engine = start(&fx, "").await?;
    let h = engine.handle();
    assert_eq!(h.load_torrents(false).await?, 1);
    let _ = h
        .torrent_remove(tr_codec::json::parse(br#"{"ids":[1]}"#)?)
        .await?;
    built.write_payload(&fx, "")?;
    let src = fx.root.join("readd.torrent");
    fs::write(&src, &built.bytes)?;
    let add = format!(
        r#"{{"filename":{:?},"paused":true}}"#,
        src.to_string_lossy()
    );
    let _ = h
        .torrent_add(tr_codec::json::parse(add.as_bytes())?)
        .await?;
    for (act, want_err) in [
        (TorrentAction::Verify, ""),
        (TorrentAction::Start, "No data found!"),
        (TorrentAction::Verify, "No data found!"),
    ] {
        if act == TorrentAction::Start {
            fs::remove_file(fx.download.join("solo"))?;
        }
        h.torrent_action(TorrentGetIds::All, act).await?;
        let (st, err, pct) = wait_verify(&h).await?;
        assert!((st, err.as_str()) == (0, want_err) && (pct - 1.0).abs() < f64::EPSILON);
    }
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}
