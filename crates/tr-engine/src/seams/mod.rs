#![allow(clippy::disallowed_types)]

mod env;
mod hooks;
mod privacy;

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tokio::sync::Semaphore;

pub use env::{EnvMode, RngMode, load_local_zone};
pub use hooks::{HOOK_ENV_KEYS, HOOK_TIMEOUT, HookInvocation, HookMode, HookOutcome};
pub use privacy::{PrivacyProfile, StorageRoots, ValidatedRootPath};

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

type DnsCacheMap = HashMap<(String, u16), (Instant, Vec<SocketAddr>)>;

/// Clonable DNS submission channel: bounded queue, limited concurrency, cancellable (`Io`).
#[derive(Clone, Debug)]
pub struct DnsHandle {
    permits: Arc<Semaphore>,
    queued: Arc<AtomicUsize>,
    capacity: usize,
    cache: Arc<Mutex<DnsCacheMap>>,
}

pub const DNS_CACHE_ENTRIES: usize = 512;

impl DnsHandle {
    pub fn new(concurrency: usize, capacity: usize) -> Self {
        Self {
            permits: Arc::new(Semaphore::new(concurrency.max(1))),
            queued: Arc::new(AtomicUsize::new(0)),
            capacity: capacity.max(1),
            cache: Arc::default(),
        }
    }

    /// Unexpired cached addresses for a host and port.
    pub fn cached(&self, host: &str, port: u16) -> Option<Vec<SocketAddr>> {
        let cache = self.cache.lock().ok()?;
        let (expires, addrs) = cache.get(&(host.to_ascii_lowercase(), port))?;
        (*expires > Instant::now()).then(|| addrs.clone())
    }

    /// Caches a resolution; the TTL is clamped to 60..=300 seconds.
    pub fn store(&self, host: &str, port: u16, addrs: Vec<SocketAddr>, ttl: Duration) {
        let ttl = ttl.clamp(Duration::from_secs(60), Duration::from_secs(300));
        let now = Instant::now();
        let Ok(mut cache) = self.cache.lock() else {
            return;
        };
        if cache.len() >= DNS_CACHE_ENTRIES {
            cache.retain(|_, (expires, _)| *expires > now);
        }
        if cache.len() >= DNS_CACHE_ENTRIES {
            let oldest = cache
                .iter()
                .min_by_key(|(_, (at, _))| *at)
                .map(|(k, _)| k.clone());
            if let Some(key) = oldest {
                cache.remove(&key);
            }
        }
        cache.insert((host.to_ascii_lowercase(), port), (now + ttl, addrs));
    }

    pub fn cache_len(&self) -> usize {
        self.cache.lock().map_or(0, |cache| cache.len())
    }

    /// Drops all cached DNS entries (e.g. after a network rebind).
    pub fn clear(&self) {
        if let Ok(mut cache) = self.cache.lock() {
            cache.clear();
        }
    }

    /// Jobs submitted and not yet finished.
    pub fn pending(&self) -> usize {
        self.queued.load(Ordering::Acquire)
    }

    /// Reserves a queue slot; `Err` when the bounded queue is full.
    pub(crate) fn admit(&self) -> io::Result<DnsSlot> {
        if self.queued.fetch_add(1, Ordering::AcqRel) >= self.capacity {
            self.queued.fetch_sub(1, Ordering::AcqRel);
            return Err(io::Error::new(
                io::ErrorKind::WouldBlock,
                "blocking work queue is full",
            ));
        }
        Ok(DnsSlot {
            permits: self.permits.clone(),
            queued: self.queued.clone(),
        })
    }
}

/// An admitted DNS job: the concurrency semaphore plus the queue counter to release.
pub(crate) struct DnsSlot {
    permits: Arc<Semaphore>,
    queued: Arc<AtomicUsize>,
}

impl DnsSlot {
    pub(crate) async fn permit(&self) -> Option<tokio::sync::OwnedSemaphorePermit> {
        self.permits.clone().acquire_owned().await.ok()
    }

    pub(crate) fn release(self) {
        self.queued.fetch_sub(1, Ordering::AcqRel);
    }
}

#[cfg(test)]
pub mod temp_root;
#[cfg(test)]
mod tests;
