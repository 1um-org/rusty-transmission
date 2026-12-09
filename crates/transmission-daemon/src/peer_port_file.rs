//! `TR_PEER_PORT_FILE`: peer port published by a VPN sidecar's port forwarding.
//!
//! The sidecar writes `"{port}\n"`. A valid port wins over `settings.json`, `TR_SETTING_PEER_PORT`
//! and `-p` at load time; afterwards the file is polled and changes go through `session-set`.
//! A missing or bad file never blocks startup: the current port stays and one warning is logged.

use std::fmt;
use std::fs::File;
use std::io::{self, Read as _};
use std::num::NonZeroU16;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Map, Value, json};
use tokio::time::{Instant, Interval, MissedTickBehavior};
use tr_engine::{EngineHandle, EnvMode};

const ENV: &str = "TR_PEER_PORT_FILE";
const POLL_INTERVAL: Duration = Duration::from_secs(30);
/// Longest content kept from the file; a port needs 5 digits plus whitespace.
const MAX_BYTES: usize = 64;

/// Why the port file holds no usable port.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Problem {
    Missing,
    Unreadable(String),
    Empty,
    Zero,
    Invalid(String),
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing => f.write_str("does not exist"),
            Self::Unreadable(error) => write!(f, "cannot be read ({error})"),
            Self::Empty => f.write_str("is empty"),
            Self::Zero => f.write_str("holds port 0"),
            Self::Invalid(text) => write!(f, "holds an invalid port {text:?}"),
        }
    }
}

fn read(path: &Path) -> Result<NonZeroU16, Problem> {
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes))
        .map_err(|error| match error.kind() {
            io::ErrorKind::NotFound => Problem::Missing,
            kind => Problem::Unreadable(kind.to_string()),
        })?;
    bytes.truncate(MAX_BYTES);
    let text = String::from_utf8_lossy(&bytes);
    let text = text.trim();
    if text.is_empty() {
        return Err(Problem::Empty);
    }
    match text.parse::<u16>().map(NonZeroU16::new) {
        Ok(Some(port)) => Ok(port),
        Ok(None) => Err(Problem::Zero),
        Err(_) => Err(Problem::Invalid(text.to_owned())),
    }
}

fn configured_path(env: &EnvMode) -> Option<PathBuf> {
    env.var_os(ENV)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn keep_message(path: &Path, problem: &Problem, current: &Value) -> String {
    format!(
        "{ENV} {} {problem}; keeping peer port {current}",
        path.display()
    )
}

/// The effective `peer_port` of merged settings; 0 when absent or out of range.
pub fn settings_port(settings: &Value) -> u16 {
    settings
        .get("peer_port")
        .and_then(Value::as_u64)
        .and_then(|port| u16::try_from(port).ok())
        .unwrap_or(0)
}

/// Applies a valid port file to merged settings; a bad file only adds a warning.
pub fn apply_startup(env: &EnvMode, settings: &mut Map<String, Value>, warnings: &mut Vec<String>) {
    let Some(path) = configured_path(env) else {
        return;
    };
    match read(&path) {
        Ok(port) => {
            settings.insert("peer_port".into(), Value::from(port.get()));
        }
        Err(problem) => {
            let current = settings.get("peer_port").cloned().unwrap_or(Value::Null);
            warnings.push(keep_message(&path, &problem, &current));
        }
    }
}

/// Polls the port file and hands back ports that differ from the one in use.
#[derive(Debug)]
pub struct PeerPortFile {
    path: PathBuf,
    current: u16,
    reported: Option<Problem>,
    failed: Option<NonZeroU16>,
    ticker: Interval,
}

impl PeerPortFile {
    /// Must be called inside the Tokio runtime; the first poll is one interval from now.
    /// A problem already warned about at load is not logged again until it changes.
    pub fn from_env(env: &EnvMode, current: u16) -> Option<Self> {
        let path = configured_path(env)?;
        let mut ticker = tokio::time::interval_at(Instant::now() + POLL_INTERVAL, POLL_INTERVAL);
        ticker.set_missed_tick_behavior(MissedTickBehavior::Delay);
        let reported = read(&path).err();
        Some(Self {
            path,
            current,
            reported,
            failed: None,
            ticker,
        })
    }

    /// Cancel-safe: waits for the next poll that finds a valid port other than the current one.
    pub async fn next_port(&mut self) -> NonZeroU16 {
        loop {
            self.ticker.tick().await;
            if let Some(port) = self.check() {
                return port;
            }
        }
    }

    fn check(&mut self) -> Option<NonZeroU16> {
        match read(&self.path) {
            Ok(port) => {
                self.reported = None;
                (port.get() != self.current).then_some(port)
            }
            Err(problem) => {
                if self.reported.as_ref() != Some(&problem) {
                    let current = Value::from(self.current);
                    log::warn!("{}", keep_message(&self.path, &problem, &current));
                    self.reported = Some(problem);
                }
                None
            }
        }
    }

    /// Records the port the engine now uses (after a reload re-read settings and the file).
    pub fn reset(&mut self, port: u16) {
        self.current = port;
        self.failed = None;
    }

    /// Sets the port through `session-set`, which rebinds the peer listeners.
    pub async fn apply(&mut self, handle: &EngineHandle, port: NonZeroU16) {
        match handle.session_set(json!({ "peer_port": port.get() })).await {
            Ok(_) => {
                log::info!("Peer port set to {port} from {ENV} {}", self.path.display());
                self.reset(port.get());
            }
            Err(error) if self.failed != Some(port) => {
                log::warn!("Could not set peer port {port} from {ENV}: {error}; will retry");
                self.failed = Some(port);
            }
            Err(_) => {}
        }
    }
}

#[cfg(test)]
#[path = "peer_port_file_tests.rs"]
mod tests;
