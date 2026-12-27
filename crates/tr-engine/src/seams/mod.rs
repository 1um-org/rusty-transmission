#![allow(clippy::disallowed_types)]

mod dns;
mod env;
mod hooks;
mod privacy;
mod utp_rx_drop_reason;

use std::fs::File;
use std::io::{self, Read};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub use dns::{DNS_CACHE_ENTRIES, DNS_NEG_CACHE_ENTRIES, DNS_NEG_CACHE_TTL, DnsHandle};
pub use env::{EnvMode, RngMode, load_local_zone};
pub use hooks::{HOOK_ENV_KEYS, HOOK_TIMEOUT, HookInvocation, HookMode, HookOutcome};
pub use privacy::{PrivacyProfile, StorageRoots, ValidatedRootPath};
pub use utp_rx_drop_reason::UtpRxDropReason;

pub const VERSION: &str = "4.1.4 (0)";
pub const CLIENT_LTEP_NAME: &str = "Transmission 4.1.4";

static URANDOM: Mutex<Option<File>> = Mutex::new(None);

fn fill_from_slot(slot: &mut Option<File>, bytes: &mut [u8]) -> io::Result<()> {
    if slot.is_none() {
        *slot = Some(File::open("/dev/urandom")?);
    }
    let result = match slot.as_mut() {
        Some(file) => file.read_exact(bytes),
        None => Err(io::Error::other("urandom handle unavailable")),
    };
    if let Err(err) = result {
        *slot = None;
        return Err(err);
    }
    Ok(())
}

pub(super) fn os_fill_bytes(bytes: &mut [u8]) -> io::Result<()> {
    if bytes.is_empty() {
        return Ok(());
    }
    let mut guard = URANDOM
        .lock()
        .map_err(|_| io::Error::other("urandom handle poisoned"))?;
    fill_from_slot(&mut guard, bytes)
}

#[cfg(test)]
fn cached_urandom_fd() -> Option<std::os::fd::RawFd> {
    use std::os::fd::AsRawFd;

    URANDOM
        .lock()
        .ok()
        .and_then(|guard| guard.as_ref().map(AsRawFd::as_raw_fd))
}

#[derive(Clone, Debug, Default)]
pub struct EngineSeams {
    pub clock: ClockMode,
    pub rng: RngMode,
    pub env: EnvMode,
    pub hooks: HookMode,
    pub udp: UdpMode,
}

#[derive(Clone, Debug, Default)]
pub enum ClockMode {
    #[default]
    System,
    Manual(ManualClock),
}

impl ClockMode {
    pub fn now_millis(&self) -> i64 {
        match self {
            Self::System => match SystemTime::now().duration_since(UNIX_EPOCH) {
                Ok(elapsed) => millis(elapsed),
                Err(before) => millis(before.duration()).saturating_neg(),
            },
            Self::Manual(clock) => clock.now_millis(),
        }
    }

    pub fn now_unix(&self) -> i64 {
        self.now_millis().div_euclid(1_000)
    }
}

fn millis(elapsed: Duration) -> i64 {
    i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
}

#[derive(Clone, Debug)]
pub struct ManualClock(Arc<AtomicI64>);

impl ManualClock {
    pub fn new(unix_millis: i64) -> Self {
        Self(Arc::new(AtomicI64::new(unix_millis)))
    }

    pub fn now_millis(&self) -> i64 {
        self.0.load(Ordering::Relaxed)
    }

    pub fn set_millis(&self, unix_millis: i64) {
        self.0.store(unix_millis, Ordering::Relaxed);
    }

    pub fn advance(&self, elapsed: Duration) {
        let step = millis(elapsed);
        let mut now = self.0.load(Ordering::Relaxed);
        while let Err(actual) = self.0.compare_exchange_weak(
            now,
            now.saturating_add(step),
            Ordering::Relaxed,
            Ordering::Relaxed,
        ) {
            now = actual;
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct HookRecorder(Arc<Mutex<Vec<HookInvocation>>>);

impl HookRecorder {
    pub(super) fn record(&self, invocation: HookInvocation) -> io::Result<()> {
        self.0
            .lock()
            .map_err(|_| io::Error::other("hook recorder unavailable"))?
            .push(invocation);
        Ok(())
    }

    pub fn drain(&self) -> io::Result<Vec<HookInvocation>> {
        let mut recorded = self
            .0
            .lock()
            .map_err(|_| io::Error::other("hook recorder unavailable"))?;
        Ok(std::mem::take(&mut *recorded))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UdpMode {
    #[default]
    Kernel,
    Relay(SocketAddr),
}

#[cfg(test)]
pub mod temp_root;
#[cfg(test)]
mod tests;
