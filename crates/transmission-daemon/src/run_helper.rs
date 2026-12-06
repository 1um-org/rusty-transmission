//! Small async helpers for the daemon drive loop.

use std::future::{Future, pending};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::time::{Duration, Instant};

use log::LevelFilter;
use tokio::sync::watch;
use tr_engine::{ConfigLock, Engine, EngineConfig, EngineError, EngineHandle, PrivacyProfile};

use crate::DaemonError;
use crate::config_load::open_settings;
use crate::rpc::BoundRpcServer;
use crate::watchdir::Watchdir;

pub(super) struct Exit {
    pub(super) result: Result<(), DaemonError>,
    pub(super) lock: ConfigLock,
    pub(super) deadline: Instant,
}

pub(super) type Reloaded = (LevelFilter, Option<Watchdir>);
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
}

impl<'a> WatchDriver<'a> {
    pub(super) fn new(handle: &'a EngineHandle, watcher: Option<Watchdir>) -> Self {
        let mut driver = Self {
            handle,
            trash: None,
            step: None,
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
        let (watcher, result) = step.await;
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
    let lock = close_engine(engine, deadline).await;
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

/// A zero-byte `settings.json` is a torn write; boot and reload must not reset to defaults.
pub(super) fn reject_empty_settings(directory: &Path) -> Result<(), DaemonError> {
    match std::fs::metadata(directory.join("settings.json")) {
        Ok(meta) if meta.is_file() && meta.len() == 0 => Err(EngineError::ConfigCorrupt.into()),
        _ => Ok(()),
    }
}

/// Validates that `settings.json` exists and is non-empty off the reactor (no symlinks in strict mode).
pub(super) async fn prepare_reload_fs(
    directory: PathBuf,
    profile: PrivacyProfile,
) -> Result<(), DaemonError> {
    BoundRpcServer::run_blocking(move || {
        let Some(file) = open_settings(&directory, profile, profile.is_strict())? else {
            return Err(EngineError::ConfigCorrupt.into());
        };
        if file.metadata().map_err(EngineError::from)?.len() == 0 {
            return Err(EngineError::ConfigCorrupt.into());
        }
        Ok(())
    })
    .await
    .map_err(EngineError::from)?
}

/// Opens any configured watch directory off the single-threaded reactor.
pub(super) async fn open_watchdir(config: EngineConfig) -> Result<Option<Watchdir>, DaemonError> {
    BoundRpcServer::run_blocking(move || Watchdir::from_config(&config).map_err(DaemonError::from))
        .await
        .map_err(EngineError::from)?
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;
    use std::time::Duration;

    use tr_engine::PrivacyProfile;

    use super::{WatchDriver, prepare_reload_fs, reject_empty_settings};
    use crate::watchdir::Watchdir;
    use crate::watchdir_tests::{COMPAT, Fixture, close};

    #[test]
    fn sighup_rejects_zero_byte_settings() -> Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir().join(format!("trd-sighup-{}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        assert!(reject_empty_settings(&dir).is_ok());
        std::fs::write(dir.join("settings.json"), b"")?;
        assert!(reject_empty_settings(&dir).is_err());
        std::fs::write(dir.join("settings.json"), b"{}")?;
        assert!(reject_empty_settings(&dir).is_ok());
        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }

    #[tokio::test(flavor = "current_thread")]
    async fn reload_fs_prep_rejects_missing_empty_and_symlink()
    -> Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir().join(format!("trd-reload-fs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)?;
        assert!(
            prepare_reload_fs(dir.clone(), PrivacyProfile::UpstreamCompat)
                .await
                .is_err()
        );
        std::fs::write(dir.join("settings.json"), b"")?;
        assert!(
            prepare_reload_fs(dir.clone(), PrivacyProfile::UpstreamCompat)
                .await
                .is_err()
        );
        std::fs::remove_file(dir.join("settings.json"))?;
        let target = dir.join("real.json");
        std::fs::write(&target, b"{}")?;
        symlink(&target, dir.join("settings.json"))?;
        assert!(
            prepare_reload_fs(dir.clone(), PrivacyProfile::VpnStrict)
                .await
                .is_err()
        );
        assert!(
            prepare_reload_fs(dir.clone(), PrivacyProfile::UpstreamCompat)
                .await
                .is_ok()
        );
        std::fs::remove_file(dir.join("settings.json"))?;
        std::fs::write(dir.join("settings.json"), b"{}")?;
        assert!(
            prepare_reload_fs(dir.clone(), PrivacyProfile::UpstreamCompat)
                .await
                .is_ok()
        );
        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }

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
