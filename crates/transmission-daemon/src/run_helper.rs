//! Small async helpers for the daemon drive loop.

use std::future::{Future, pending};
use std::path::Path;
use std::pin::Pin;
use std::time::Instant;

use log::LevelFilter;
use tr_engine::{ConfigLock, Engine, EngineError};

use super::run_logging::LogOutput;
use crate::DaemonError;
use crate::watchdir::Watchdir;

pub(super) type Reloaded = (LevelFilter, Option<Watchdir>);
pub(super) type ReloadFuture<'a> =
    Pin<Box<dyn Future<Output = Result<Reloaded, DaemonError>> + 'a>>;

pub(super) async fn optional<T>(future: Option<impl Future<Output = T>>) -> T {
    match future {
        Some(future) => future.await,
        None => pending().await,
    }
}

pub(super) async fn watch_with_logs(
    scan: impl Future<Output = Result<(), EngineError>>,
    tick: &mut tokio::time::Interval,
    logs: &mut LogOutput,
) -> Result<(), EngineError> {
    tokio::pin!(scan);
    loop {
        tokio::select! {
            result = &mut scan => return result,
            _ = tick.tick() => logs.flush(),
        }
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
    handle: &tr_engine::EngineHandle,
    watcher: Option<&mut Watchdir>,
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
    if let (Some(w), Some(trash)) = (watcher, flag("trash_original_torrent_files")) {
        w.set_trash(trash);
    }
    let threshold = session
        .get("anti_brute_force_threshold")
        .and_then(serde_json::Value::as_u64);
    if let (Some(enabled), Some(threshold)) = (flag("anti_brute_force_enabled"), threshold) {
        abf.set(enabled, threshold.max(1));
    }
}

/// A zero-byte `settings.json` is a torn write; reload must not reset to defaults.
pub(super) fn reject_empty_settings(directory: &Path) -> Result<(), DaemonError> {
    match std::fs::metadata(directory.join("settings.json")) {
        Ok(meta) if meta.is_file() && meta.len() == 0 => Err(EngineError::ConfigCorrupt.into()),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::reject_empty_settings;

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
}
