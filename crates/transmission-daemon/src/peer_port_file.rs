//! `TR_PEER_PORT_FILE`: peer port published by a VPN sidecar's port forwarding.
//!
//! The sidecar writes `"{port}\n"`. A valid port wins over `settings.json`, `TR_SETTING_PEER_PORT`
//! and `-p` at load time; afterwards the file is polled and changes go through `session-set`.
//! A missing or bad file never blocks startup: the current port stays and one warning is logged.
//!
//! rusty-vpn-sidecar also writes its network namespace id to `netns` beside the port file. This
//! daemon shares that namespace (`--network container:`) and Docker never moves it when the sidecar
//! restarts, so when the id differs from ours on `NETNS_MISMATCH_POLLS` polls in a row the poll
//! returns an error and the daemon shuts down; its restart policy re-joins the new namespace. A
//! missing or unreadable file (older sidecars, no sidecar) skips the check.

use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::{self, Read as _};
use std::num::NonZeroU16;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Map, Value, json};
use tokio::time::{Instant, Interval, MissedTickBehavior};
use tr_engine::{EngineError, EngineHandle, EnvMode};

use crate::DaemonError;

const ENV: &str = "TR_PEER_PORT_FILE";
const POLL_INTERVAL: Duration = Duration::from_secs(5);
/// The sidecar's network namespace id, in the port file's folder.
const NETNS_FILE: &str = "netns";
/// Mismatching polls in a row before the daemon exits (about ten seconds).
const NETNS_MISMATCH_POLLS: u8 = 2;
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

fn open_regular(path: &Path) -> io::Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(nix::libc::O_NONBLOCK)
        .open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "not a regular file",
        ));
    }
    Ok(file)
}

fn read(path: &Path) -> Result<NonZeroU16, Problem> {
    let mut bytes = Vec::new();
    open_regular(path)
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

/// This process's network namespace id, for example `net:[4026532771]`.
fn own_netns() -> Option<String> {
    std::fs::read_link("/proc/self/ns/net")
        .ok()
        .map(|link| link.to_string_lossy().into_owned())
}

/// The sidecar's namespace id; `None` when the file is missing, unreadable or empty.
fn read_netns(path: &Path) -> Option<String> {
    let mut bytes = Vec::new();
    open_regular(path)
        .and_then(|file| file.take(MAX_BYTES as u64).read_to_end(&mut bytes))
        .ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let id = text.trim();
    (!id.is_empty()).then(|| id.to_owned())
}

fn configured_path(env: &EnvMode) -> Option<PathBuf> {
    env.var_os(ENV)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn keep_message(path: &Path, problem: &Problem) -> String {
    format!(
        "{ENV} {} {problem}; keeping current peer port",
        path.display()
    )
}

fn applied_message(path: &Path) -> String {
    format!("Peer port updated from {ENV} {}", path.display())
}

fn retry_message(error: &dyn fmt::Display) -> String {
    format!("Could not update peer port from {ENV}: {error}; will retry")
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
            warnings.push(keep_message(&path, &problem));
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
    /// Our own namespace id and the sidecar's `netns` file, when both are known.
    netns: Option<(String, PathBuf)>,
    netns_mismatches: u8,
}

impl PeerPortFile {
    /// Must be called inside the Tokio runtime; the first poll is one interval from now.
    /// A problem already warned about at load is not logged again until it changes.
    pub fn from_env(env: &EnvMode, current: u16) -> Option<Self> {
        let path = configured_path(env)?;
        let mut ticker = tokio::time::interval_at(Instant::now() + POLL_INTERVAL, POLL_INTERVAL);
        ticker.set_missed_tick_behavior(MissedTickBehavior::Delay);
        let reported = read(&path).err();
        let dir = path.parent().filter(|dir| !dir.as_os_str().is_empty());
        let netns = own_netns().zip(dir.map(|dir| dir.join(NETNS_FILE)));
        Some(Self {
            path,
            current,
            reported,
            failed: None,
            ticker,
            netns,
            netns_mismatches: 0,
        })
    }

    /// Cancel-safe: waits for the next poll that finds a valid port other than the current one.
    /// Fails once the sidecar's network namespace has differed from ours long enough.
    pub async fn next_port(&mut self) -> Result<NonZeroU16, DaemonError> {
        loop {
            self.ticker.tick().await;
            self.check_netns()?;
            if let Some(port) = self.check() {
                return Ok(port);
            }
        }
    }

    fn check_netns(&mut self) -> Result<(), DaemonError> {
        let Some((own, file)) = &self.netns else {
            return Ok(());
        };
        let Some(sidecar) = read_netns(file).filter(|id| id != own) else {
            self.netns_mismatches = 0;
            return Ok(());
        };
        self.netns_mismatches = self.netns_mismatches.saturating_add(1);
        let msg = format!(
            "VPN sidecar network namespace changed ({} holds {sidecar}, ours is {own}): \
             the sidecar restarted",
            file.display()
        );
        if self.netns_mismatches < NETNS_MISMATCH_POLLS {
            log::warn!("{msg}; exiting if it persists");
            return Ok(());
        }
        log::warn!("{msg}; exiting so the restart policy re-joins it");
        Err(EngineError::from(io::Error::other(msg)).into())
    }

    fn check(&mut self) -> Option<NonZeroU16> {
        match read(&self.path) {
            Ok(port) => {
                self.reported = None;
                (port.get() != self.current).then_some(port)
            }
            Err(problem) => {
                if self.reported.as_ref() != Some(&problem) {
                    log::warn!("{}", keep_message(&self.path, &problem));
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

    /// [`Self::apply`] when the port file is configured; the select loop holds it as an `Option`.
    pub async fn apply_opt(file: Option<&mut Self>, handle: &EngineHandle, port: NonZeroU16) {
        if let Some(file) = file {
            file.apply(handle, port).await;
        }
    }

    /// Sets the port through `session-set`, which rebinds the peer listeners.
    pub async fn apply(&mut self, handle: &EngineHandle, port: NonZeroU16) {
        match handle.session_set(json!({ "peer_port": port.get() })).await {
            Ok(_) => {
                log::info!("{}", applied_message(&self.path));
                self.reset(port.get());
            }
            Err(error) if self.failed != Some(port) => {
                log::warn!("{}", retry_message(&error));
                self.failed = Some(port);
            }
            Err(_) => {}
        }
    }
}

#[cfg(test)]
#[path = "peer_port_file_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "peer_port_file_netns_tests.rs"]
mod netns_tests;
