//! Boot-time recovery: corrupt resume, rolled-forward moves, unmounted roots.

use std::fs;

use tr_engine::EngineSeams;
use tr_engine::session::init::StartupState;
use tr_engine::torrent::TorrentState;

use super::common::{Fixture, TestResult, build, pattern};

const PIECE: u32 = 32 * 1024;

fn journal_json(hash: &str, src: &str, dst: &str, phase: &str, files: &[(&str, u64)]) -> String {
    let entries: Vec<String> = files
        .iter()
        .map(|(rel, len)| {
            format!(r#"{{"destination":"{rel}","expected_len":{len},"source":"{rel}"}}"#)
        })
        .collect();
    format!(
        r#"{{"destination_root":"{dst}","files":[{}],"info_hash":"{hash}","phase":"{phase}","source_root":"{src}"}}"#,
        entries.join(",")
    )
}

#[test]
fn corrupt_resume_falls_back_to_cold_verify_instead_of_dropping_torrent() -> TestResult {
    let fixture = Fixture::new("corrupt-resume")?;
    let built = build(
        "solo",
        &[("solo.bin", pattern(PIECE as usize * 2, 3))],
        PIECE,
    )?;
    built.store(&fixture)?;
    fs::create_dir_all(fixture.config.join("resume"))?;
    fs::write(built.resume_path(&fixture), b"\x00not bencode at all\xff")?;
    let cfg = fixture.config("")?;
    let seams = EngineSeams::default();
    let mut state = StartupState::load(&cfg, &seams)?;
    assert_eq!(state.load_torrents(&cfg, &seams, false)?, 1);
    let id = state
        .torrents
        .id_by_hash(&built.hash)
        .ok_or("torrent was dropped")?;
    let entry = state.torrents.torrents.get(&id).ok_or("missing entry")?;
    assert_eq!(entry.torrent.state, TorrentState::Verifying);
    assert!(entry.flags.local_error.is_none());
    assert_eq!(entry.torrent.completed_blocks.count(), 0);
    Ok(())
}

#[test]
fn non_dictionary_resume_file_also_restarts_cold() -> TestResult {
    let fixture = Fixture::new("truncated-resume")?;
    let built = build("solo", &[("solo.bin", pattern(PIECE as usize, 9))], PIECE)?;
    built.store(&fixture)?;
    fs::create_dir_all(fixture.config.join("resume"))?;
    fs::write(built.resume_path(&fixture), b"i42e")?;
    let cfg = fixture.config("")?;
    let seams = EngineSeams::default();
    let mut state = StartupState::load(&cfg, &seams)?;
    assert_eq!(state.load_torrents(&cfg, &seams, false)?, 1);
    let id = state.torrents.id_by_hash(&built.hash).ok_or("dropped")?;
    let entry = state.torrents.torrents.get(&id).ok_or("missing entry")?;
    assert_eq!(entry.torrent.state, TorrentState::Verifying);
    Ok(())
}

#[test]
fn rolled_forward_move_clears_incomplete_dir_and_adopts_destination() -> TestResult {
    let fixture = Fixture::new("rolled-forward")?;
    let incomplete = fixture.root.join("incomplete");
    fs::create_dir(&incomplete)?;
    let built = build("solo", &[("solo.bin", pattern(PIECE as usize, 5))], PIECE)?;
    built.store(&fixture)?;
    // The interrupted move already copied the payload and was unlinking the source.
    let dest = fixture.root.join("moved");
    fs::create_dir_all(dest.join("solo"))?;
    fs::write(dest.join("solo/solo.bin"), pattern(PIECE as usize, 5))?;
    fs::create_dir_all(incomplete.join("solo"))?;
    fs::write(incomplete.join("solo/solo.bin"), pattern(PIECE as usize, 5))?;
    let rel = "solo/solo.bin";
    let json = journal_json(
        &built.hash.to_hex(),
        &incomplete.to_string_lossy(),
        &dest.to_string_lossy(),
        "unlinking_source",
        &[(rel, PIECE as u64)],
    );
    fs::write(
        fixture
            .config
            .join(format!("{}.move.pending", built.hash.to_hex())),
        json,
    )?;
    let extra = format!(
        r#""incomplete_dir":{:?},"incomplete_dir_enabled":true"#,
        incomplete.to_string_lossy()
    );
    let cfg = fixture.config(&extra)?;
    let seams = EngineSeams::default();
    let mut state = StartupState::load(&cfg, &seams)?;
    assert_eq!(state.load_torrents(&cfg, &seams, true)?, 1);
    let id = state.torrents.id_by_hash(&built.hash).ok_or("dropped")?;
    let entry = state.torrents.torrents.get(&id).ok_or("missing entry")?;
    assert_eq!(entry.resume.incomplete_dir, None);
    assert_eq!(
        entry.resume.download_dir.as_deref(),
        Some(dest.to_string_lossy().as_ref())
    );
    assert!(entry.flags.local_error.is_none());
    assert!(!incomplete.join("solo/solo.bin").try_exists()?);
    Ok(())
}

#[test]
fn unmounted_move_root_sets_local_error_without_aborting_boot() -> TestResult {
    let fixture = Fixture::new("unmounted")?;
    let built = build("solo", &[("solo.bin", pattern(PIECE as usize, 7))], PIECE)?;
    built.store(&fixture)?;
    let other = build("other", &[("o.bin", pattern(PIECE as usize, 8))], PIECE)?;
    other.store(&fixture)?;
    let gone = fixture.root.join("unmounted-volume");
    let json = journal_json(
        &built.hash.to_hex(),
        &fixture.download.to_string_lossy(),
        &gone.to_string_lossy(),
        "copying",
        &[("solo/solo.bin", PIECE as u64)],
    );
    fs::write(
        fixture
            .config
            .join(format!("{}.move.pending", built.hash.to_hex())),
        json,
    )?;
    let cfg = fixture.config("")?;
    let seams = EngineSeams::default();
    let mut state = StartupState::load(&cfg, &seams)?;
    assert_eq!(state.load_torrents(&cfg, &seams, false)?, 2);
    let id = state.torrents.id_by_hash(&built.hash).ok_or("dropped")?;
    let entry = state.torrents.torrents.get(&id).ok_or("missing entry")?;
    let message = entry.flags.local_error.as_deref().ok_or("no local_error")?;
    assert!(message.contains("move root unavailable"), "{message}");
    assert_eq!(entry.torrent.state, TorrentState::Stopped);
    let sibling = state
        .torrents
        .id_by_hash(&other.hash)
        .ok_or("sibling lost")?;
    let sibling = state
        .torrents
        .torrents
        .get(&sibling)
        .ok_or("missing entry")?;
    assert!(sibling.flags.local_error.is_none());
    Ok(())
}
