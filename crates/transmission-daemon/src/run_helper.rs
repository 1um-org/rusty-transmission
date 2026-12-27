//! Small async helpers for the daemon drive loop.

use std::future::{Future, pending};
use std::pin::Pin;
use std::time::{Duration, Instant};

use log::LevelFilter;
use tokio::sync::watch;
use tr_engine::{ConfigLock, Engine, EngineConfig, EngineError, EngineHandle};

use crate::DaemonError;
use crate::rpc::BoundRpcServer;
use crate::watchdir::Watchdir;

pub(super) struct Exit {
    pub(super) result: Result<(), DaemonError>,
    pub(super) lock: ConfigLock,
    pub(super) deadline: Instant,
}

/// Log level, watch directory and the effective peer port after a reload.
pub(super) type Reloaded = (LevelFilter, Option<Watchdir>, u16);
pub(super) type ReloadFuture<'a> =
    Pin<Box<dyn Future<Output = Result<Reloaded, DaemonError>> + 'a>>;
type WatchFuture<'a> = Pin<Box<dyn Future<Output = (Watchdir, Result<(), EngineError>)> + 'a>>;

pub(super) async fn optional<T>(future: Option<impl Future<Output = T>>) -> T {
    match future {
        Some(future) => future.await,
        None => pending().await,
    }
}

/// Keeps at most one pinned `Watchdir` step in flight across `tokio::select!` iterations.
pub(super) struct WatchDriver<'a> {
    handle: &'a EngineHandle,
    trash: Option<watch::Sender<bool>>,
    step: Option<WatchFuture<'a>>,
    added_delta: u64,
    errors_delta: u64,
}

impl<'a> WatchDriver<'a> {
    pub(super) fn new(handle: &'a EngineHandle, watcher: Option<Watchdir>) -> Self {
        let mut driver = Self {
            handle,
            trash: None,
            step: None,
            added_delta: 0,
            errors_delta: 0,
        };
        driver.replace(watcher);
        driver
    }

    pub(super) fn replace(&mut self, watcher: Option<Watchdir>) {
        self.step = None;
        self.trash = None;
        if let Some(mut watcher) = watcher {
            self.trash = Some(watcher.bind_trash());
            self.arm(watcher);
        }
    }

    pub(super) fn set_trash(&self, trash: bool) {
        if let Some(tx) = &self.trash {
            let _ = tx.send_replace(trash);
        }
    }

    pub(super) async fn poll_step(&mut self) -> Result<(), EngineError> {
        let Some(step) = self.step.as_mut() else {
            return pending().await;
        };
        let (mut watcher, result) = step.await;
        let (added, errors) = watcher.take_telemetry();
        self.added_delta = self.added_delta.saturating_add(added);
        self.errors_delta = self.errors_delta.saturating_add(errors);
        self.step = None;
        match result {
            Ok(()) => {
                self.arm(watcher);
                Ok(())
            }
            Err(error) => {
                self.trash = None;
                Err(error)
            }
        }
    }

    pub(super) fn take_telemetry(&mut self) -> (u64, u64) {
        (
            std::mem::take(&mut self.added_delta),
            std::mem::take(&mut self.errors_delta),
        )
    }

    fn arm(&mut self, mut watcher: Watchdir) {
        let handle = self.handle;
        self.step = Some(Box::pin(async move {
            let result = watcher.next(handle).await;
            (watcher, result)
        }));
    }
}

pub(super) async fn close_engine(engine: Engine, deadline: Instant) -> ConfigLock {
    let (report, lock) = engine
        .close(deadline.saturating_duration_since(Instant::now()))
        .await;
    if report.timed_out {
        log::warn!("Session shutdown reached its deadline");
    }
    lock
}

pub(super) async fn fail_exit(engine: Engine, error: DaemonError, grace: Duration) -> Exit {
    let deadline = Instant::now() + grace;
    let (report, lock) = engine.close_without_saving(grace).await;
    if report.timed_out {
        log::warn!("Session shutdown reached its deadline");
    }
    Exit {
        result: Err(error),
        lock,
        deadline,
    }
}

/// Reads the `start_paused` setting that governs boot-time torrent loading.
pub(super) fn start_paused(settings: &serde_json::Value) -> bool {
    settings
        .get("start_paused")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false)
}

/// Boot-time resume of persisted torrents, honouring `start_paused`.
pub(super) async fn boot_load_torrents(
    handle: &tr_engine::EngineHandle,
    paused: bool,
) -> Result<usize, EngineError> {
    handle.load_torrents(paused).await
}

/// Pushes live `session_set` changes (trash flag, anti-brute-force) into daemon-owned state.
pub(super) async fn sync_session(
    handle: &EngineHandle,
    watcher: &WatchDriver<'_>,
    abf: &crate::rpc::AntiBruteForce,
) {
    let fields = [
        "trash_original_torrent_files",
        "anti_brute_force_enabled",
        "anti_brute_force_threshold",
    ]
    .map(String::from)
    .to_vec();
    let Ok(session) = handle.session_get(Some(fields)).await else {
        return;
    };
    let flag = |key: &str| session.get(key).and_then(serde_json::Value::as_bool);
    if let Some(trash) = flag("trash_original_torrent_files") {
        watcher.set_trash(trash);
    }
    let threshold = session
        .get("anti_brute_force_threshold")
        .and_then(serde_json::Value::as_u64);
    if let (Some(enabled), Some(threshold)) = (flag("anti_brute_force_enabled"), threshold) {
        abf.set(enabled, threshold.max(1));
    }
}

/// Opens any configured watch directory off the single-threaded reactor.
pub(super) async fn open_watchdir(config: EngineConfig) -> Result<Option<Watchdir>, DaemonError> {
    BoundRpcServer::run_blocking(move || Watchdir::from_config(&config).map_err(DaemonError::from))
        .await
        .map_err(EngineError::from)?
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::WatchDriver;
    use crate::watchdir::Watchdir;
    use crate::watchdir_tests::{COMPAT, Fixture, close};

    #[tokio::test(flavor = "current_thread")]
    async fn watch_driver_keeps_single_pinned_scan_across_events_and_trash_toggle()
    -> Result<(), Box<dyn std::error::Error>> {
        let fixture = Fixture::new("driver-pin")?;
        let config = fixture.config(COMPAT, true, false)?;
        for idx in 0..8u32 {
            let link = format!("magnet:?xt=urn:btih:{idx:040x}&dn=p{idx}\n");
            std::fs::write(fixture.watch.join(format!("m{idx:02}.magnet")), link)?;
        }
        let engine = fixture.start(config.clone()).await?;
        let (handle, mut events) = (engine.handle(), engine.events());
        let watch = Watchdir::from_config(&config)?
            .ok_or_else(|| std::io::Error::other("missing watchdir"))?;
        let mut driver = WatchDriver::new(&handle, Some(watch));
        driver.set_trash(true);
        let mut saw_events = 0usize;
        let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
        loop {
            tokio::select! {
                biased;
                ev = events.recv() => if ev.is_ok() { saw_events += 1; },
                step = driver.poll_step() => { step?; break; }
                _ = tokio::time::sleep_until(deadline) => {
                    return Err(std::io::Error::other("pinned scan timed out").into());
                }
            }
        }
        assert!(saw_events >= 1);
        for idx in 0..8u32 {
            assert!(!fixture.watch.join(format!("m{idx:02}.magnet")).exists());
            assert!(
                !fixture
                    .watch
                    .join(format!("m{idx:02}.magnet.added"))
                    .exists()
            );
        }
        driver.replace(None);
        close(engine).await;
        Ok(())
    }
}

use nix::libc::rlim_t;

/// Open sockets and files both count against this, so thousands of torrents need headroom.
const WANTED_NOFILE: rlim_t = 16_384;

fn nofile_warning(soft: rlim_t) -> Option<String> {
    (soft < WANTED_NOFILE).then(|| {
        format!(
            "Open file limit is {soft}; high torrent counts need at least {WANTED_NOFILE}. \
             Raise nofile (for containers: --ulimit nofile=65536:65536)."
        )
    })
}

pub(super) fn warn_low_nofile() {
    match nix::sys::resource::getrlimit(nix::sys::resource::Resource::RLIMIT_NOFILE) {
        Ok((soft, _hard)) => {
            if let Some(warning) = nofile_warning(soft) {
                log::warn!("{warning}");
            }
        }
        Err(error) => log::warn!("Could not read the open file limit: {error}"),
    }
}

#[cfg(test)]
mod nofile_tests {
    use super::*;

    #[test]
    fn warns_only_below_the_wanted_limit() {
        assert!(nofile_warning(1_024).is_some_and(|w| w.contains("nofile=65536:65536")));
        assert_eq!(nofile_warning(WANTED_NOFILE), None);
    }
}
