#![forbid(unsafe_code)]

use std::error::Error;
use std::fs;
use std::future::{Future, poll_fn};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{SyncSender, sync_channel};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tokio::runtime::Builder;
use tokio::sync::oneshot;
use tr_codec::json::Value;
use tr_engine::disk::DiskJobKind;
use tr_engine::session::init::StartupState;
use tr_engine::session::shutdown::{ShutdownIo, close_session};
use tr_engine::{
    Engine, EngineConfig, EngineError, EngineSeams, EnvMode, PrivacyProfile, StorageRoots,
    acquire_config_lock, acquire_config_lock_with_timeout,
};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;
const BUDGET: Duration = Duration::from_secs(8);

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> TestResult<Self> {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir()
            .canonicalize()?
            .join(format!("tr-shutdown-{}-{stamp}", std::process::id()));
        fs::create_dir(&root)?;
        Ok(Self(root))
    }

    fn config(&self) -> TestResult<EngineConfig> {
        let download = self.0.join("download");
        let config = self.0.join("config");
        fs::create_dir(&download)?;
        fs::create_dir(&config)?;
        Ok(EngineConfig {
            raw_settings: Value::Object(Default::default()),
            config_dir: config,
            profile: PrivacyProfile::UpstreamCompat,
            roots: StorageRoots::new(&download, None, None, &EnvMode::Fixed(Default::default()))?,
            allow_scripts: false,
            hook_root: None,
            allow_private_fetch: false,
            allow_any_fetch_target: false,
            allowed_redirect_origins: Vec::new(),
        })
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn lock_is_held(path: &Path) -> bool {
    matches!(
        acquire_config_lock_with_timeout(path, Duration::ZERO, Duration::from_millis(1)),
        Err(EngineError::ConfigLockContended),
    )
}

fn release_all(gates: Vec<SyncSender<()>>) {
    for gate in gates {
        let _ = gate.try_send(());
    }
}

#[test]
fn close_drains_three_disk_workers_reports_stalled_proc_workers_and_holds_lock() -> TestResult {
    let fixture = Fixture::new()?;
    let config = fixture.config()?;
    let seams = EngineSeams {
        env: EnvMode::Fixed(Default::default()),
        ..EngineSeams::default()
    };
    let runtime = Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(5)
        .build()?;
    let initial = acquire_config_lock(&config.config_dir)?;
    let (lock, proc_gates, barrier_started) = runtime.block_on(async {
        let engine = Engine::start(config.clone(), seams.clone(), initial).await?;
        assert!(lock_is_held(&config.config_dir));
        let (engine_report, lock) = engine.close(BUDGET).await;
        assert!(engine_report.disk_pool_drained);
        assert!(!engine_report.timed_out);
        assert!(engine_report.elapsed <= BUDGET);
        assert!(lock_is_held(&config.config_dir));

        let mut state = StartupState::load(&config, &seams)?;
        state.stats.add_downloaded(4);
        let mut io = ShutdownIo::default();
        let mut disk_gates = Vec::new();
        let mut proc_gates = Vec::new();
        let mut starts = Vec::new();
        let mut disk_work = Vec::new();
        for slot in 0..3 {
            let (release, wait) = sync_channel(1);
            let (started, observed) = oneshot::channel();
            let path = fixture.0.join(format!("disk-{slot}"));
            disk_work.push(io.disk.try_submit(DiskJobKind::DurableWrite, move || {
                let _ = started.send(());
                wait.recv_timeout(BUDGET).map_err(io::Error::other)?;
                fs::write(path, b"durable fixture")
            })?);
            starts.push(observed);
            disk_gates.push(release);
        }
        for _ in 0..2 {
            let (release, wait) = sync_channel(1);
            let (started, observed) = oneshot::channel();
            let _completion = io.dns.try_submit(move || {
                let _ = started.send(());
                wait.recv_timeout(BUDGET)
            })?;
            starts.push(observed);
            proc_gates.push(release);
        }
        for start in starts {
            tokio::time::timeout(Duration::from_secs(2), start).await??;
        }
        assert_eq!(io.disk.active(), 3);
        assert_eq!(io.dns.active(), 2);
        let queued = io.dns.try_submit(|| "queued proc fixture")?;
        assert_eq!(io.dns.queued(), 1);
        let barrier_started = Instant::now();
        let deadline = tokio::time::Instant::from_std(barrier_started + BUDGET);
        let report = {
            let mut close = std::pin::pin!(close_session(
                state,
                &config,
                &seams,
                &lock,
                io,
                deadline,
                |_| async {},
            ));
            let mut disk_gates = Some(disk_gates);
            poll_fn(|cx| {
                let progress = close.as_mut().poll(cx);
                if let Some(gates) = disk_gates.take() {
                    release_all(gates);
                }
                progress
            })
            .await
        };
        assert!(report.elapsed <= BUDGET);
        assert!(!report.timed_out);
        assert!(report.disk_pool_drained);
        assert!(report.stats_saved);
        assert!(report.portmap_unmapped);
        assert_eq!(report.dns_proc_dropped_queued, 1);
        assert_eq!(report.dns_proc_stalled_active, 2);
        for work in disk_work {
            work.await??;
        }
        assert!(queued.await.is_err());
        assert!(lock_is_held(&config.config_dir));
        Ok::<_, Box<dyn Error>>((lock, proc_gates, barrier_started))
    })?;
    for slot in 0..3 {
        assert_eq!(
            fs::read(fixture.0.join(format!("disk-{slot}")))?,
            b"durable fixture"
        );
    }
    assert!(lock_is_held(&config.config_dir));
    release_all(proc_gates);
    runtime.shutdown_timeout(BUDGET.saturating_sub(barrier_started.elapsed()));
    assert!(lock_is_held(&config.config_dir));
    assert!(barrier_started.elapsed() <= BUDGET);
    drop(lock);
    let _next = acquire_config_lock(&config.config_dir)?;
    Ok(())
}
