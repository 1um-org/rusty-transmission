//! ENOSPC during a disk write stops the torrent once, with a truthful resume file.

use std::io;

use tr_codec::resume::decode;
use tr_engine::disk::open_files::OpenFiles;
use tr_engine::session::init::StartupState;
use tr_engine::session::on_io::{DiskAction, DiskCompletion, on_disk_complete};
use tr_engine::session::shutdown::{ShutdownIo, close_session};
use tr_engine::torrent::lifecycle::{AddTorrentParams, TorrentLifecycle};
use tr_engine::torrent::state::Activity;
use tr_engine::torrent::{TorrentId, TorrentState};
use tr_engine::{Engine, EngineConfig, EngineError, EngineSeams, acquire_config_lock};

use super::common::{Fixture, TestResult, build, pattern};

const ENOSPC: i32 = 28;
const PIECE: u32 = 64 * 1024;

fn running(fixture: &Fixture, pieces: usize) -> TestResult<(TorrentLifecycle, TorrentId)> {
    let built = build(
        "big",
        &[("big.bin", pattern(PIECE as usize * pieces, 1))],
        PIECE,
    )?;
    let mut lifecycle = TorrentLifecycle::default();
    let id = lifecycle.add(AddTorrentParams {
        info_hash: built.hash,
        metainfo: Some(built.meta.clone()),
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(false),
        download_dir: fixture.download.to_string_lossy().into_owned(),
        incomplete_dir: None,
        now_unix: 100,
        has_local_data_override: Some(true),
    })?;
    Ok((lifecycle, id))
}

/// Runs the production close-time save and returns how many resume files it wrote.
fn close_and_count(
    state: StartupState,
    config: &EngineConfig,
    seams: &EngineSeams,
    fixture: &Fixture,
) -> TestResult<usize> {
    let lock = acquire_config_lock(&fixture.config)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(8);
    let io = ShutdownIo::default();
    let report = runtime.block_on(close_session(
        state,
        config,
        seams,
        &lock,
        io,
        deadline,
        |_| async {},
    ));
    Ok(report.torrents_saved)
}

fn enospc() -> EngineError {
    EngineError::Io(io::Error::from_raw_os_error(ENOSPC))
}

fn write_ok(
    lifecycle: &mut TorrentLifecycle,
    files: &mut OpenFiles,
    id: TorrentId,
    block: u32,
) -> TestResult {
    let action = on_disk_complete(
        lifecycle,
        files,
        id,
        DiskCompletion::Write(block, Ok(())),
        101,
    )?;
    assert!(matches!(action, DiskAction::CheckPieces(_)));
    Ok(())
}

#[test]
fn enospc_stops_torrent_with_local_error_and_does_not_restart() -> TestResult {
    let fixture = Fixture::new("enospc")?;
    let (mut lifecycle, id) = running(&fixture, 4)?;
    let mut files = OpenFiles::new();
    let entry = lifecycle.torrents.get(&id).ok_or("missing")?;
    assert_eq!(entry.torrent.state, TorrentState::Running);
    for block in 0..3 {
        write_ok(&mut lifecycle, &mut files, id, block)?;
    }
    let failed = on_disk_complete(
        &mut lifecycle,
        &mut files,
        id,
        DiskCompletion::Write(3, Err(enospc())),
        102,
    );
    assert!(failed.is_err());
    let cfg = lifecycle.queue_cfg;
    let entry = lifecycle.torrents.get(&id).ok_or("missing")?;
    assert_eq!(entry.torrent.state, TorrentState::Stopped);
    assert_eq!(entry.activity(&cfg), Activity::Stopped);
    let message = entry.flags.local_error.as_deref().ok_or("no local_error")?;
    assert!(message.to_lowercase().contains("no space"), "{message}");
    // Queue upkeep must not treat the faulted torrent as runnable work.
    for _ in 0..50 {
        let active = lifecycle
            .queue_candidates(103)
            .iter()
            .filter(|candidate| candidate.activity != Activity::Stopped)
            .count();
        assert_eq!(active, 0);
    }
    // Late write results for the stopped torrent keep it stopped and keep the error.
    let late = on_disk_complete(
        &mut lifecycle,
        &mut files,
        id,
        DiskCompletion::Write(2, Err(enospc())),
        104,
    );
    assert!(late.is_err());
    let entry = lifecycle.torrents.get(&id).ok_or("missing")?;
    assert_eq!(entry.torrent.state, TorrentState::Stopped);
    assert!(entry.flags.local_error.is_some());
    Ok(())
}

#[test]
fn resume_after_enospc_records_only_blocks_that_reached_disk() -> TestResult {
    let fixture = Fixture::new("enospc-resume")?;
    let (mut lifecycle, id) = running(&fixture, 4)?;
    let mut files = OpenFiles::new();
    // 64 KiB pieces are four blocks; finish blocks 0..=5, fail block 6.
    for block in 0..6 {
        write_ok(&mut lifecycle, &mut files, id, block)?;
    }
    let failed = on_disk_complete(
        &mut lifecycle,
        &mut files,
        id,
        DiskCompletion::Write(6, Err(enospc())),
        110,
    );
    assert!(failed.is_err());

    let hash = lifecycle
        .torrents
        .get(&id)
        .ok_or("missing")?
        .torrent
        .info_hash;
    let (config, seams) = (fixture.config("")?, EngineSeams::default());
    let mut state = StartupState::load(&config, &seams)?;
    state.torrents = lifecycle;
    assert_eq!(close_and_count(state, &config, &seams, &fixture)?, 1);
    let path = fixture
        .config
        .join("resume")
        .join(format!("{}.resume", hash.to_hex()));
    let saved = decode(&std::fs::read(path)?, None)?;
    let blocks = saved.blocks.ok_or("resume lost completed blocks")?;
    assert_eq!(blocks.count(), 6);
    assert!((0..6).all(|block| blocks.test(block)));
    assert!(!blocks.test(6), "failed block must not be recorded");
    assert_eq!(saved.paused, Some(false));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn saving_twice_without_changes_writes_no_second_resume() -> TestResult {
    let fixture = Fixture::new("enospc-noop")?;
    let built = build("noop", &[("a.bin", pattern(4096, 3))], PIECE)?;
    built.store(&fixture)?;
    let lock = acquire_config_lock(&fixture.config)?;
    let engine = Engine::start(fixture.config("")?, EngineSeams::default(), lock).await?;
    let handle = engine.handle();
    handle.load_torrents(false).await?;
    handle.save_state().await?;
    let path = built.resume_path(&fixture);
    assert!(path.exists(), "first save must write the dirty resume");
    std::fs::remove_file(&path)?;
    handle.save_state().await?;
    assert!(
        !path.exists(),
        "second save with nothing dirty must not rewrite"
    );
    assert!(
        !engine
            .close(std::time::Duration::from_secs(8))
            .await
            .0
            .timed_out
    );
    Ok(())
}
