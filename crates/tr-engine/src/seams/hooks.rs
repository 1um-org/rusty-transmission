//! Hook script invocation with a kill timeout.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::io;
use std::path::PathBuf;
use std::process::{Command, ExitStatus};
use std::time::{Duration, Instant};

use super::{EnvMode, HookRecorder};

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
            Self::Exec => {
                let child = Command::new(invocation.program)
                    .env_clear()
                    .envs(invocation.env)
                    .spawn()?;
                wait_or_kill(child, HOOK_TIMEOUT).map(Some)
            }
            Self::DryRun(recorder) => {
                recorder.record(invocation)?;
                Ok(None)
            }
        }
    }
}

/// Hook scripts are killed and reaped after this long.
pub const HOOK_TIMEOUT: Duration = Duration::from_secs(30);

pub(crate) fn wait_or_kill(
    mut child: std::process::Child,
    timeout: Duration,
) -> io::Result<ExitStatus> {
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        if Instant::now() >= deadline {
            child.kill()?;
            return child.wait();
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}
