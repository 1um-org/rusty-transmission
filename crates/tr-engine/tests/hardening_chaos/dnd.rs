//! Do-not-download files: `.part` suffixing, completeness rechecks, and seed limits.

use std::fs;
use std::path::Path;
use std::time::Duration;

use tr_codec::bitfield::Bitfield;
use tr_codec::json::{Value, parse};
use tr_codec::resume::{ResumeData, Style, encode};
use tr_engine::disk::ConfinedDir;
use tr_engine::disk::open_files::OpenFiles;
use tr_engine::torrent::TorrentId;
use tr_engine::torrent::completion::{
    Completeness, CompletionAction, CompletionCheck, CompletionIo, completeness,
    on_piece_completed, recheck_completeness,
};
use tr_engine::torrent::lifecycle::{AddTorrentParams, TorrentLifecycle};
use tr_engine::torrent::state::TorrentEntry;
use tr_engine::torrent::storage_loc::{file_wanted, set_files_wanted};
use tr_engine::{
    Engine, EngineHandle, EngineSeams, EnvMode, TorrentGetFormat, TorrentGetIds, TorrentGetReq,
    acquire_config_lock,
};

use super::common::{Built, COMPAT, Fixture, TestResult, build, pattern};

pub const PIECE: u32 = 32 * 1024;

/// Two single-piece files: `a` (piece 0) and `b` (piece 1).
pub fn two_files() -> TestResult<Built> {
    let files = [
        ("a.bin", pattern(PIECE as usize, 1)),
        ("b.bin", pattern(PIECE as usize, 2)),
    ];
    build("pair", &files, PIECE)
}

pub fn lifecycle_with(
    fixture: &Fixture,
    built: &Built,
) -> TestResult<(TorrentLifecycle, TorrentId)> {
    let mut lifecycle = TorrentLifecycle::default();
    let id = lifecycle.add(AddTorrentParams {
        info_hash: built.hash,
        metainfo: Some(built.meta.clone()),
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(false),
        download_dir: fixture.download.to_string_lossy().into_owned(),
        incomplete_dir: None,
        now_unix: 10,
        has_local_data_override: Some(true),
    })?;
    Ok((lifecycle, id))
}

fn check(previous: Completeness, dir: &Path) -> CompletionCheck<'_> {
    CompletionCheck {
        previous,
        verify_when_complete: false,
        just_verified: false,
        downloaded_this_session: 0,
        current_dir: dir,
        now: 50,
    }
}

fn entry_mut(lifecycle: &mut TorrentLifecycle, id: TorrentId) -> TestResult<&mut TorrentEntry> {
    Ok(lifecycle.torrents.get_mut(&id).ok_or("missing entry")?)
}

fn exists(fixture: &Fixture, rel: &str) -> bool {
    fixture.download.join(rel).exists()
}

#[test]
fn unwanted_file_keeps_part_suffix_while_wanted_file_is_renamed() -> TestResult {
    let fixture = Fixture::new("dnd-part")?;
    let built = two_files()?;
    built.write_payload(&fixture, ".part")?;
    let (mut lifecycle, id) = lifecycle_with(&fixture, &built)?;
    let root = ConfinedDir::open_root(&fixture.download, COMPAT)?;
    let io = CompletionIo {
        root: &root,
        profile: COMPAT,
        rename_partial_files: true,
        now: 20,
    };
    let entry = entry_mut(&mut lifecycle, id)?;
    assert!(set_files_wanted(entry, &[1], false)?);
    assert!(file_wanted(entry, 0) && !file_wanted(entry, 1));
    let mut files = OpenFiles::new();
    let done = on_piece_completed(entry, 0, &mut files, io, || Ok(()))?;
    assert_eq!(done.completed_files, vec![0]);
    assert!(exists(&fixture, "pair/a.bin"));
    assert!(!exists(&fixture, "pair/a.bin.part"));
    // The unwanted file never completes, so it keeps its `.part` suffix.
    assert!(exists(&fixture, "pair/b.bin.part"));
    assert!(!exists(&fixture, "pair/b.bin"));
    Ok(())
}

#[test]
fn recheck_completeness_tracks_wanted_set_in_both_directions() -> TestResult {
    let fixture = Fixture::new("dnd-recheck")?;
    let built = two_files()?;
    built.write_payload(&fixture, ".part")?;
    let (mut lifecycle, id) = lifecycle_with(&fixture, &built)?;
    let root = ConfinedDir::open_root(&fixture.download, COMPAT)?;
    let io = CompletionIo {
        root: &root,
        profile: COMPAT,
        rename_partial_files: true,
        now: 20,
    };
    let entry = entry_mut(&mut lifecycle, id)?;
    let mut files = OpenFiles::new();
    on_piece_completed(entry, 0, &mut files, io, || Ok(()))?;
    assert_eq!(completeness(entry), Completeness::Leech);
    let dir = fixture.download.clone();
    // Nothing changed yet: no actions.
    assert!(recheck_completeness(entry, check(Completeness::Leech, &dir)).is_empty());

    assert!(set_files_wanted(entry, &[1], false)?);
    assert_eq!(completeness(entry), Completeness::PartialSeed);
    let actions = recheck_completeness(entry, check(Completeness::Leech, &dir));
    assert!(actions.contains(&CompletionAction::SaveResume));
    assert!(actions.iter().any(|a| matches!(
        a,
        CompletionAction::Changed {
            completeness: Completeness::PartialSeed,
            ..
        }
    )));
    assert!(
        actions
            .iter()
            .any(|a| matches!(a, CompletionAction::Done { .. }))
    );
    assert!(entry.resume.done_date.is_some());

    // Wanting the file again demotes the torrent back to a leech without a done event.
    assert!(set_files_wanted(entry, &[1], true)?);
    assert_eq!(completeness(entry), Completeness::Leech);
    let actions = recheck_completeness(entry, check(Completeness::PartialSeed, &dir));
    assert!(
        !actions
            .iter()
            .any(|a| matches!(a, CompletionAction::Done { .. }))
    );
    assert!(actions.iter().any(|a| matches!(
        a,
        CompletionAction::Changed {
            completeness: Completeness::Leech,
            ..
        }
    )));
    Ok(())
}

async fn torrent_row(handle: &EngineHandle) -> TestResult<Value> {
    let req = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields: vec![
            "id".into(),
            "status".into(),
            "size_when_done".into(),
            "left_until_done".into(),
            "have_valid".into(),
            "uploaded_ever".into(),
            "is_finished".into(),
        ],
        format: TorrentGetFormat::Object,
    };
    let rows = handle.torrent_get(req).await?.torrents;
    rows.as_array()
        .and_then(|arr| arr.first())
        .cloned()
        .ok_or_else(|| "missing torrent row".into())
}

#[tokio::test(flavor = "current_thread")]
async fn seed_limit_applies_only_once_the_wanted_files_are_done() -> TestResult {
    let fixture = Fixture::new("dnd-seed")?;
    let built = two_files()?;
    built.store(&fixture)?;
    let (_, a_bytes) = built.files.first().ok_or("missing a.bin")?;
    let a_path = fixture.download.join("pair/a.bin");
    if let Some(parent) = a_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&a_path, a_bytes)?;

    let mut blocks = Bitfield::new(4);
    blocks.set_span(0, 2, true);
    let mut pieces = Bitfield::new(2);
    pieces.set(0, true);
    let resume = ResumeData {
        download_dir: Some(fixture.download.to_string_lossy().into_owned()),
        paused: Some(false),
        uploaded: Some(u64::from(PIECE)),
        blocks: Some(blocks),
        pieces: Some(pieces),
        dnd: vec![false, false],
        ..ResumeData::default()
    };
    let resume_path = built.resume_path(&fixture);
    if let Some(parent) = resume_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&resume_path, encode(&resume, Style::Tr5))?;

    let seams = EngineSeams {
        env: EnvMode::Fixed(Default::default()),
        ..EngineSeams::default()
    };
    let cfg = fixture.config(r#""ratio_limit":1.0,"ratio_limit_enabled":true"#)?;
    let engine = Engine::start(cfg, seams, acquire_config_lock(&fixture.config)?).await?;
    let handle = engine.handle();
    assert_eq!(handle.load_torrents(false).await?, 1);

    let mut row = torrent_row(&handle).await?;
    for _ in 0..100 {
        if row.get("status").and_then(Value::as_i64) == Some(4) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
        row = torrent_row(&handle).await?;
    }
    let id = row.get("id").and_then(Value::as_u64).ok_or("missing id")?;
    assert_eq!(row.get("status").and_then(Value::as_i64), Some(4));
    assert_eq!(
        row.get("size_when_done").and_then(Value::as_u64),
        Some(u64::from(PIECE) * 2)
    );
    assert_eq!(
        row.get("have_valid").and_then(Value::as_u64),
        Some(u64::from(PIECE))
    );
    assert_eq!(
        row.get("uploaded_ever").and_then(Value::as_u64),
        Some(u64::from(PIECE))
    );
    assert_eq!(row.get("is_finished").and_then(Value::as_bool), Some(false));

    // Wait past one 500ms maintenance pulse: live enforce_seed_limits must not stop while leeching.
    tokio::time::sleep(Duration::from_millis(700)).await;
    let still = torrent_row(&handle).await?;
    assert_eq!(still.get("status").and_then(Value::as_i64), Some(4));
    assert_eq!(
        still.get("is_finished").and_then(Value::as_bool),
        Some(false)
    );

    // Marking b unwanted shrinks size_when_done so enforce_seed_limits stops at ratio 1.0.
    let set_args = format!(r#"{{"ids":[{id}],"files_unwanted":[1]}}"#);
    handle.torrent_set(parse(set_args.as_bytes())?).await?;
    let mut stopped = torrent_row(&handle).await?;
    for _ in 0..100 {
        if stopped.get("status").and_then(Value::as_i64) == Some(0) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
        stopped = torrent_row(&handle).await?;
    }
    assert_eq!(stopped.get("status").and_then(Value::as_i64), Some(0));
    assert_eq!(
        stopped.get("is_finished").and_then(Value::as_bool),
        Some(true)
    );
    assert_eq!(
        stopped.get("size_when_done").and_then(Value::as_u64),
        Some(u64::from(PIECE))
    );
    assert_eq!(
        stopped.get("left_until_done").and_then(Value::as_u64),
        Some(0)
    );

    let (report, _lock) = engine.close(Duration::from_secs(10)).await;
    assert!(!report.timed_out && report.disk_pool_drained);
    Ok(())
}
