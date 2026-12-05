#![forbid(unsafe_code)]
//! A-02/A-S2: a ratio-limit stop stays paused across restart and a manual Start sticks.

use std::fs;
use std::time::Duration;

use super::common::{Fixture, TestResult, build, pattern};
use super::{first_i64, rows, start_with};
use tr_engine::{EngineSeams, EnvMode, HookMode, HookRecorder, TorrentAction};
use tr_engine::{TorrentGetId, TorrentGetIds};

const EXTRA: &str = r#""script_torrent_done_seeding_enabled":true,"script_torrent_done_seeding_filename":"hook.sh","ratio_limit_enabled":true,"ratio_limit":0.0"#;

async fn settle(rec: &HookRecorder, runs: &mut usize) -> TestResult {
    for _ in 0..40 {
        tokio::time::sleep(Duration::from_millis(100)).await;
        *runs += rec.drain()?.len();
    }
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn ratio_stop_survives_restart_and_manual_start_sticks() -> TestResult {
    let fx = Fixture::new("seedrestart")?;
    fs::write(fx.root.join("hook.sh"), b"fixture only")?;
    let built = build("t", &[("f.bin", pattern(32 * 1024, 7))], 16 * 1024)?;
    built.store(&fx)?;
    built.write_payload(&fx, "")?;
    let rec = HookRecorder::default();
    let mut runs = 0;
    let boot = || EngineSeams {
        env: EnvMode::Fixed(Default::default()),
        hooks: HookMode::DryRun(rec.clone()),
        ..EngineSeams::default()
    };
    let root = fx.root.clone();
    let tweak = |c: &mut tr_engine::EngineConfig| {
        c.allow_scripts = true;
        c.hook_root = Some(root.clone());
    };
    let engine = start_with(&fx, EXTRA, boot(), tweak).await?;
    let handle = engine.handle();
    assert_eq!(handle.load_torrents(false).await?, 1);
    settle(&rec, &mut runs).await?;
    assert_eq!(first_i64(&handle, "status").await?, 0, "stopped by limit");
    handle.save_state().await?;
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    let resume = fs::read(built.resume_path(&fx))?;
    assert!(
        resume.windows(11).any(|w| w == b"6:pausedi1e"),
        "resume must say paused"
    );

    let engine = start_with(&fx, EXTRA, boot(), tweak).await?;
    let handle = engine.handle();
    if rows(&handle, &["status"]).await?.is_empty() {
        assert_eq!(handle.load_torrents(false).await?, 1);
    }
    settle(&rec, &mut runs).await?;
    assert_eq!(first_i64(&handle, "status").await?, 0, "still paused");
    assert_eq!(runs, 1, "done hook fired once in total");
    let ids = TorrentGetIds::Selected(vec![TorrentGetId::Id(1)]);
    for action in [TorrentAction::Start, TorrentAction::StartNow] {
        handle.torrent_action(ids.clone(), action).await?;
        settle(&rec, &mut runs).await?;
        assert_ne!(first_i64(&handle, "status").await?, 0, "{action:?} sticks");
        assert_eq!(first_i64(&handle, "seed_ratio_mode").await?, 2);
        handle
            .torrent_action(ids.clone(), TorrentAction::Stop)
            .await?;
    }
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}

/// Restart after a ratio stop, then issue `action` before any seed-limit tick can run.
async fn immediate_manual_start(name: &str, action: TorrentAction) -> TestResult {
    let fx = Fixture::new(name)?;
    fs::write(fx.root.join("hook.sh"), b"fixture only")?;
    let built = build("t", &[("f.bin", pattern(32 * 1024, 7))], 16 * 1024)?;
    built.store(&fx)?;
    built.write_payload(&fx, "")?;
    let rec = HookRecorder::default();
    let mut runs = 0;
    let boot = || EngineSeams {
        env: EnvMode::Fixed(Default::default()),
        hooks: HookMode::DryRun(rec.clone()),
        ..EngineSeams::default()
    };
    let root = fx.root.clone();
    let tweak = |c: &mut tr_engine::EngineConfig| {
        c.allow_scripts = true;
        c.hook_root = Some(root.clone());
    };
    let engine = start_with(&fx, EXTRA, boot(), tweak).await?;
    let handle = engine.handle();
    assert_eq!(handle.load_torrents(false).await?, 1);
    settle(&rec, &mut runs).await?;
    assert_eq!(first_i64(&handle, "status").await?, 0, "stopped by limit");
    handle.save_state().await?;
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);

    let engine = start_with(&fx, EXTRA, boot(), tweak).await?;
    let handle = engine.handle();
    if rows(&handle, &["status"]).await?.is_empty() {
        assert_eq!(handle.load_torrents(false).await?, 1);
    }
    let ids = TorrentGetIds::Selected(vec![TorrentGetId::Id(1)]);
    handle.torrent_action(ids, action).await?;
    settle(&rec, &mut runs).await?;
    assert_ne!(first_i64(&handle, "status").await?, 0, "{action:?} sticks");
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn start_now_right_after_boot_survives_enforcement() -> TestResult {
    immediate_manual_start("seedimmnow", TorrentAction::StartNow).await
}

#[tokio::test(flavor = "current_thread")]
async fn start_right_after_boot_survives_enforcement() -> TestResult {
    immediate_manual_start("seedimmstart", TorrentAction::Start).await
}
