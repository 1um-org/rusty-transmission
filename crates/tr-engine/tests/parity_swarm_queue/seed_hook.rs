#![forbid(unsafe_code)]
//! X-09: a seed-limit stop runs the `DoneSeeding` hook exactly once.

use std::fs;
use std::time::Duration;

use super::common::{Fixture, TestResult, build, pattern};
use super::{first_i64, start_with};
use tr_engine::{EngineSeams, EnvMode, HookMode, HookRecorder};

#[tokio::test(flavor = "current_thread")]
async fn seed_limit_stop_runs_done_seeding_hook_once() -> TestResult {
    let fx = Fixture::new("doneseed")?;
    fs::write(fx.root.join("hook.sh"), b"fixture only")?;
    let built = build("t", &[("f.bin", pattern(32 * 1024, 5))], 16 * 1024)?;
    built.store(&fx)?;
    built.write_payload(&fx, "")?;
    let recorder = HookRecorder::default();
    let seams = EngineSeams {
        env: EnvMode::Fixed(Default::default()),
        hooks: HookMode::DryRun(recorder.clone()),
        ..EngineSeams::default()
    };
    let extra = r#""script_torrent_done_seeding_enabled":true,"script_torrent_done_seeding_filename":"hook.sh","ratio_limit_enabled":true,"ratio_limit":0.0"#;
    let root = fx.root.clone();
    let engine = start_with(&fx, extra, seams, |c| {
        c.allow_scripts = true;
        c.hook_root = Some(root);
    })
    .await?;
    let handle = engine.handle();
    assert_eq!(handle.load_torrents(false).await?, 1);
    let mut runs = Vec::new();
    for _ in 0..100 {
        runs.extend(recorder.drain()?);
        if !runs.is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    tokio::time::sleep(Duration::from_secs(2)).await;
    runs.extend(recorder.drain()?);
    assert_eq!(runs.len(), 1, "DoneSeeding must run exactly once");
    assert_eq!(
        first_i64(&handle, "status").await?,
        0,
        "seeder stopped by limit"
    );
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}
