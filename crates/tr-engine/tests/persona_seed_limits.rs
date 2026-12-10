#![forbid(unsafe_code)]
//! Persona: a ratio-limit stop survives a daemon restart, and a manual Start sticks.
//! No idle-limit variant: idle time is measured with `std::time::Instant` (`torrent/state.rs`)
//! and the minimum limit is one minute, so no harness seam can drive it.

#[path = "hardening_chaos/common.rs"]
mod common;
#[path = "../src/seams/temp_root.rs"]
mod temp_root;

use std::fs;
use std::time::{Duration, Instant};

use common::{Built, Fixture, TestResult, build, pattern};
use tr_codec::json::Value;
use tr_engine::{
    Engine, EngineHandle, EngineSeams, EnvMode, HookMode, HookRecorder, TorrentAction,
    TorrentGetFormat, TorrentGetId, TorrentGetIds, TorrentGetReq, acquire_config_lock,
};

const EXTRA: &str = r#""script_torrent_done_seeding_enabled":true,"script_torrent_done_seeding_filename":"hook.sh","ratio_limit_enabled":true,"ratio_limit":0.0"#;
const WAIT: Duration = Duration::from_secs(15);
const STOPPED: i64 = 0;
const UNLIMITED: i64 = 2;

struct Persona {
    fx: Fixture,
    built: Built,
    rec: HookRecorder,
    runs: usize,
}

impl Persona {
    /// A fully downloaded one-torrent config dir with a (dry-run) done-seeding hook.
    fn new(label: &str) -> TestResult<Self> {
        let fx = Fixture::new(label)?;
        fs::write(fx.root.join("hook.sh"), b"fixture only")?;
        let built = build("t", &[("f.bin", pattern(32 * 1024, 7))], 16 * 1024)?;
        built.store(&fx)?;
        built.write_payload(&fx, "")?;
        let rec = HookRecorder::default();
        Ok(Self {
            fx,
            built,
            rec,
            runs: 0,
        })
    }

    /// Boots on the shared config dir and makes sure the torrent is loaded.
    async fn boot(&self) -> TestResult<Engine> {
        let seams = EngineSeams {
            env: EnvMode::Fixed(Default::default()),
            hooks: HookMode::DryRun(self.rec.clone()),
            ..EngineSeams::default()
        };
        let mut config = self.fx.config(EXTRA)?;
        config.allow_scripts = true;
        config.hook_root = Some(self.fx.root.clone());
        let engine = Engine::start(config, seams, acquire_config_lock(&self.fx.config)?).await?;
        if value(&engine.handle(), "status").await?.is_none() {
            assert_eq!(engine.handle().load_torrents(false).await?, 1);
        }
        Ok(engine)
    }

    /// Polls until `field` equals `want`, counting hook runs on the way.
    async fn wait(&mut self, h: &EngineHandle, field: &str, want: Value) -> TestResult {
        let end = Instant::now() + WAIT;
        loop {
            self.runs += self.rec.drain()?.len();
            if value(h, field).await?.as_ref() == Some(&want) {
                return Ok(());
            }
            if Instant::now() >= end {
                return Err(format!("{field} never became {want}").into());
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    /// Several enforcement ticks, each of which must find the torrent in the `stopped` state.
    async fn ticks(&mut self, h: &EngineHandle, stopped: bool) -> TestResult {
        for _ in 0..40 {
            tokio::time::sleep(Duration::from_millis(100)).await;
            self.runs += self.rec.drain()?.len();
            let status = value(h, "status").await?.and_then(|v| v.as_i64());
            assert_eq!(status == Some(STOPPED), stopped, "status {status:?}");
        }
        Ok(())
    }
}

/// One field of the first torrent, `None` when there is no torrent.
async fn value(handle: &EngineHandle, field: &str) -> TestResult<Option<Value>> {
    let req = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields: vec![field.to_owned()],
        format: TorrentGetFormat::Object,
    };
    let rows = handle.torrent_get(req).await?.torrents;
    let row = rows.as_array().and_then(|rows| rows.first());
    Ok(row.and_then(|row| row.get(field)).cloned())
}

// Guards c3793114c: the ratio stop persists as paused, so a restart does not resume seeding.
#[tokio::test(flavor = "current_thread")]
async fn ratio_stop_survives_restart_without_second_hook() -> TestResult {
    let mut p = Persona::new("pv-ratio")?;
    let engine = p.boot().await?;
    let handle = engine.handle();
    p.wait(&handle, "status", STOPPED.into()).await?;
    p.wait(&handle, "is_finished", true.into()).await?;
    handle.save_state().await?;
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    let resume = fs::read(p.built.resume_path(&p.fx))?;
    assert!(
        resume.windows(11).any(|w| w == b"6:pausedi1e"),
        "resume must say paused"
    );

    let engine = p.boot().await?;
    let handle = engine.handle();
    p.ticks(&handle, true).await?;
    p.wait(&handle, "is_finished", true.into()).await?;
    assert_eq!(p.runs, 1, "done hook fired exactly once across both boots");
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}

// Guards c3793114c: a manual Start after a ratio stop stays Running and lifts the ratio limit.
#[tokio::test(flavor = "current_thread")]
async fn manual_start_after_ratio_stop_stays_running() -> TestResult {
    let mut p = Persona::new("pv-manual")?;
    let engine = p.boot().await?;
    let handle = engine.handle();
    p.wait(&handle, "status", STOPPED.into()).await?;
    let ids = TorrentGetIds::Selected(vec![TorrentGetId::Id(1)]);
    handle.torrent_action(ids, TorrentAction::Start).await?;
    p.wait(&handle, "is_finished", false.into()).await?;
    p.ticks(&handle, false).await?;
    p.wait(&handle, "seed_ratio_mode", UNLIMITED.into()).await?;
    assert_eq!(p.runs, 1, "only the first stop ran the done hook");
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}
