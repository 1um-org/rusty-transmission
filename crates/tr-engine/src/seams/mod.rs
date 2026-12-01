#![allow(clippy::disallowed_types)]

mod privacy;

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::{self, Read};
use std::net::SocketAddr;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitStatus};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tr_codec::crypto::Xoshiro256;
use tr_codec::tzif::LocalZone;

pub use privacy::{PrivacyProfile, StorageRoots, ValidatedRootPath};

pub const VERSION: &str = "4.1.4 (0)";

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
pub enum RngMode {
    #[default]
    Os,
    Seeded(u64),
}

impl RngMode {
    pub fn fill_bytes(&mut self, bytes: &mut [u8]) -> io::Result<()> {
        if bytes.is_empty() {
            return Ok(());
        }
        match self {
            Self::Os => File::open("/dev/urandom")?.read_exact(bytes),
            Self::Seeded(seed) => {
                let mut rng = Xoshiro256::from_seed(*seed);
                *seed = rng.next_u64();
                rng.fill_bytes(bytes);
                Ok(())
            }
        }
    }

    pub fn next_u64(&mut self) -> io::Result<u64> {
        let mut bytes = [0; 8];
        self.fill_bytes(&mut bytes)?;
        Ok(u64::from_le_bytes(bytes))
    }
}

#[derive(Clone, Debug, Default)]
pub enum EnvMode {
    #[default]
    Process,
    Fixed(BTreeMap<OsString, OsString>),
}

impl EnvMode {
    pub fn var_os(&self, key: impl AsRef<OsStr>) -> Option<OsString> {
        match self {
            Self::Process => std::env::var_os(key),
            Self::Fixed(vars) => vars.get(key.as_ref()).cloned(),
        }
    }

    pub fn var(&self, key: impl AsRef<OsStr>) -> Option<String> {
        self.var_os(key)?.into_string().ok()
    }
}

pub fn load_local_zone(env: &EnvMode) -> LocalZone {
    let tz = env.var("TZ");
    if tz.as_deref() == Some("") {
        return LocalZone::utc();
    }
    if let Some(zone) = tz
        .as_deref()
        .and_then(|spec| LocalZone::from_posix_tz(spec).ok())
    {
        return zone;
    }
    if matches!(env, EnvMode::Fixed(_)) {
        return LocalZone::utc();
    }

    let zonefile = tz.as_deref().and_then(|spec| {
        let path = Path::new(spec.strip_prefix(':').map_or(spec, |value| value));
        if path.is_absolute() {
            Some(path.to_path_buf())
        } else if path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
        {
            Some(Path::new("/usr/share/zoneinfo").join(path))
        } else {
            None
        }
    });
    let bytes = zonefile
        .as_deref()
        .and_then(|path| fs::read(path).ok())
        .or_else(|| fs::read("/etc/localtime").ok());
    LocalZone::resolve(tz.as_deref(), bytes.as_deref())
}

#[derive(Clone, Debug, Default)]
pub enum HookMode {
    #[default]
    Exec,
    DryRun(HookRecorder),
}

pub const HOOK_ENV_KEYS: [&str; 10] = [
    "TR_APP_VERSION",
    "TR_TIME_LOCALTIME",
    "TR_TORRENT_BYTES_DOWNLOADED",
    "TR_TORRENT_DIR",
    "TR_TORRENT_HASH",
    "TR_TORRENT_ID",
    "TR_TORRENT_LABELS",
    "TR_TORRENT_NAME",
    "TR_TORRENT_PRIORITY",
    "TR_TORRENT_TRACKERS",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HookInvocation {
    pub program: PathBuf,
    env: BTreeMap<OsString, OsString>,
}

impl HookInvocation {
    pub fn new(
        program: PathBuf,
        env: &EnvMode,
        torrent_vars: &BTreeMap<OsString, OsString>,
    ) -> Self {
        let process = ["PATH", "TZ"]
            .into_iter()
            .filter_map(|key| env.var_os(key).map(|value| (OsString::from(key), value)));
        let torrent = HOOK_ENV_KEYS.into_iter().filter_map(|key| {
            torrent_vars
                .get(OsStr::new(key))
                .map(|value| (OsString::from(key), value.clone()))
        });
        Self {
            program,
            env: process.chain(torrent).collect(),
        }
    }

    pub fn environment(&self) -> &BTreeMap<OsString, OsString> {
        &self.env
    }
}

impl HookMode {
    /// Execute or record a prepared hook on the DNS/process pool.
    pub fn run(&self, invocation: HookInvocation) -> io::Result<Option<ExitStatus>> {
        match self {
            Self::Exec => Command::new(invocation.program)
                .env_clear()
                .envs(invocation.env)
                .spawn()?
                .wait()
                .map(Some),
            Self::DryRun(recorder) => {
                recorder.record(invocation)?;
                Ok(None)
            }
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct HookRecorder(Arc<Mutex<Vec<HookInvocation>>>);

impl HookRecorder {
    fn record(&self, invocation: HookInvocation) -> io::Result<()> {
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
