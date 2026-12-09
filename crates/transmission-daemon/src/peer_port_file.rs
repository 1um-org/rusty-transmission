//! `TR_PEER_PORT_FILE`: peer port published by a VPN sidecar's port forwarding.
//!
//! The sidecar writes `"{port}\n"`. A valid port wins over `settings.json`, `TR_SETTING_PEER_PORT`
//! and `-p` at load time; afterwards the file is polled and changes go through `session-set`.
//! A missing or bad file never blocks startup: the current port stays and one warning is logged.

use std::fs::File;
use std::io::{self, Read as _};
use std::num::NonZeroU16;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Map, Value, json};
use tokio::time::{Instant, Interval, MissedTickBehavior};
use tr_engine::{EngineHandle, EnvMode};

pub const ENV: &str = "TR_PEER_PORT_FILE";
pub const POLL_INTERVAL: Duration = Duration::from_secs(30);
/// Longest content kept from the file; a port needs 5 digits plus whitespace.
const MAX_BYTES: usize = 64;

/// What the port file held at one read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reading {
    Port(NonZeroU16),
    Missing,
    Unreadable(String),
    Empty,
    Zero,
    Invalid(String),
}

impl Reading {
    fn problem(&self) -> Option<String> {
        match self {
            Self::Port(_) => None,
            Self::Missing => Some("does not exist".into()),
            Self::Unreadable(error) => Some(format!("cannot be read ({error})")),
            Self::Empty => Some("is empty".into()),
            Self::Zero => Some("holds port 0".into()),
            Self::Invalid(text) => Some(format!("holds an invalid port {text:?}")),
        }
    }
}

pub fn read(path: &Path) -> Reading {
    let mut bytes = Vec::new();
    let result =
        File::open(path).and_then(|file| file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes));
    match result {
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Reading::Missing,
        Err(error) => return Reading::Unreadable(error.kind().to_string()),
    }
    bytes.truncate(MAX_BYTES);
    let text = String::from_utf8_lossy(&bytes);
    let text = text.trim();
    if text.is_empty() {
        return Reading::Empty;
    }
    match text.parse::<u16>().map(NonZeroU16::new) {
        Ok(Some(port)) => Reading::Port(port),
        Ok(None) => Reading::Zero,
        Err(_) => Reading::Invalid(text.to_owned()),
    }
}

fn configured_path(env: &EnvMode) -> Option<PathBuf> {
    env.var_os(ENV)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn keep_message(path: &Path, problem: &str, current: &Value) -> String {
    format!(
        "{ENV} {} {problem}; keeping peer port {current}",
        path.display()
    )
}

/// Applies a valid port file to merged settings; a bad file only adds a warning.
pub fn apply_startup(env: &EnvMode, settings: &mut Map<String, Value>, warnings: &mut Vec<String>) {
    let Some(path) = configured_path(env) else {
        return;
    };
    match read(&path) {
        Reading::Port(port) => {
            settings.insert("peer_port".into(), Value::from(port.get()));
        }
        reading => {
            let current = settings.get("peer_port").cloned().unwrap_or(Value::Null);
            let problem = reading.problem().unwrap_or_default();
            warnings.push(keep_message(&path, &problem, &current));
        }
    }
}

/// Polls the port file and hands back ports that differ from the one in use.
#[derive(Debug)]
pub struct PeerPortFile {
    path: PathBuf,
    current: u16,
    reported: Option<Reading>,
    failed: Option<NonZeroU16>,
    ticker: Interval,
}

impl PeerPortFile {
    /// Must be called inside the Tokio runtime; the first poll is one interval from now.
    pub fn from_env(env: &EnvMode, current: u16) -> Option<Self> {
        let path = configured_path(env)?;
        let mut ticker = tokio::time::interval_at(Instant::now() + POLL_INTERVAL, POLL_INTERVAL);
        ticker.set_missed_tick_behavior(MissedTickBehavior::Delay);
        Some(Self {
            path,
            current,
            reported: None,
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
        let reading = read(&self.path);
        if let Reading::Port(port) = reading {
            self.reported = None;
            return (port.get() != self.current).then_some(port);
        }
        if self.reported.as_ref() != Some(&reading) {
            let problem = reading.problem().unwrap_or_default();
            log::warn!(
                "{}",
                keep_message(&self.path, &problem, &Value::from(self.current))
            );
            self.reported = Some(reading);
        }
        None
    }

    pub fn mark_applied(&mut self, port: NonZeroU16) {
        self.current = port.get();
        self.failed = None;
    }

    /// Sets the port through `session-set`, which rebinds the peer listeners.
    pub async fn apply(&mut self, handle: &EngineHandle, port: NonZeroU16) {
        match handle.session_set(json!({ "peer_port": port.get() })).await {
            Ok(_) => {
                log::info!("Peer port set to {port} from {ENV} {}", self.path.display());
                self.mark_applied(port);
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
