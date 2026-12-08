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

/// What a finished hook run looked like; drained by the reactor into telemetry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HookOutcome {
    pub ran: bool,
    pub timed_out: bool,
    pub nonzero: bool,
}

impl HookMode {
    /// Execute or record a prepared hook on the DNS/process pool.
    pub fn run(&self, invocation: HookInvocation) -> io::Result<Option<ExitStatus>> {
        self.run_outcome(invocation).0
    }

    /// Like `run`, also reporting timeout and non-zero exit for telemetry.
    pub fn run_outcome(
        &self,
        invocation: HookInvocation,
    ) -> (io::Result<Option<ExitStatus>>, HookOutcome) {
        let mut out = HookOutcome::default();
        let res = self.run_inner(invocation, HOOK_TIMEOUT, &mut out);
        (res, out)
    }

    fn run_inner(
        &self,
        invocation: HookInvocation,
        timeout: Duration,
        out: &mut HookOutcome,
    ) -> io::Result<Option<ExitStatus>> {
        match self {
            Self::Exec => {
                let program = invocation.program;
                let child = Command::new(&program)
                    .env_clear()
                    .envs(invocation.env)
                    .spawn()
                    .inspect_err(|err| {
                        log::warn!("Hook script {program:?} failed to spawn: {err}");
                    })?;
                out.ran = true;
                let (status, timed_out) = wait_flagged(child, timeout)
                    .inspect_err(|err| log::warn!("Hook script {program:?} wait failed: {err}"))?;
                out.timed_out = timed_out;
                // A killed timeout is reported as a timeout only, never also as non-zero.
                out.nonzero = !timed_out && !status.success();
                Ok(Some(status))
            }
            Self::DryRun(recorder) => {
                recorder.record(invocation)?;
                out.ran = true;
                Ok(None)
            }
        }
    }
}

/// Hook scripts are killed and reaped after this long.
pub const HOOK_TIMEOUT: Duration = Duration::from_secs(30);

#[cfg(test)]
pub(crate) fn wait_or_kill(
    child: std::process::Child,
    timeout: Duration,
) -> io::Result<ExitStatus> {
    wait_flagged(child, timeout).map(|(status, _)| status)
}

fn wait_flagged(
    mut child: std::process::Child,
    timeout: Duration,
) -> io::Result<(ExitStatus, bool)> {
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(status) = child.try_wait()? {
            if !status.success() {
                log::warn!("Hook script exited with {status}");
            }
            return Ok((status, false));
        }
        if Instant::now() >= deadline {
            child.kill()?;
            let status = child.wait()?;
            log::warn!("Hook script timed out after {timeout:?} and was killed ({status})");
            return Ok((status, true));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bin(name: &str) -> String {
        let p = format!("/bin/{name}");
        if std::path::Path::new(&p).exists() {
            p
        } else {
            format!("/usr/bin/{name}")
        }
    }

    fn outcome(script: &str) -> Result<HookOutcome, Box<dyn std::error::Error>> {
        let env = EnvMode::Fixed(Default::default());
        let inv = HookInvocation::new(PathBuf::from(script), &env, &BTreeMap::new());
        let (res, out) = HookMode::Exec.run_outcome(inv);
        res?;
        Ok(out)
    }

    fn script(name: &str, body: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
        use std::os::unix::fs::PermissionsExt;
        let path = std::env::temp_dir().join(format!("tr-hook-{name}-{}", std::process::id()));
        std::fs::write(&path, format!("#!/bin/sh\n{body}\n"))?;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))?;
        Ok(path)
    }

    #[test]
    fn spawn_failure_is_not_a_run() {
        let env = EnvMode::Fixed(Default::default());
        let inv = HookInvocation::new(PathBuf::from("/nonexistent/hook"), &env, &BTreeMap::new());
        let (res, out) = HookMode::Exec.run_outcome(inv);
        assert!(res.is_err());
        assert_eq!(out, HookOutcome::default());
    }

    #[test]
    fn timeout_is_not_also_nonzero() -> Result<(), Box<dyn std::error::Error>> {
        let path = script("timeout", "exec /bin/sleep 5")?;
        let env = EnvMode::Fixed(Default::default());
        let inv = HookInvocation::new(path.clone(), &env, &BTreeMap::new());
        let mut out = HookOutcome::default();
        HookMode::Exec.run_inner(inv, Duration::from_millis(100), &mut out)?;
        std::fs::remove_file(path)?;
        let want = (true, true, false);
        assert_eq!((out.ran, out.timed_out, out.nonzero), want);
        Ok(())
    }

    #[test]
    fn nonzero_exit_is_not_a_timeout() -> Result<(), Box<dyn std::error::Error>> {
        let path = script("nonzero", "exit 3")?;
        let out = outcome(&path.to_string_lossy())?;
        std::fs::remove_file(path)?;
        assert_eq!((out.ran, out.timed_out, out.nonzero), (true, false, true));
        Ok(())
    }

    #[test]
    fn outcome_flags_nonzero_exit_and_failed_spawn() -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(
            outcome(&bin("true"))?,
            HookOutcome {
                ran: true,
                ..Default::default()
            }
        );
        let bad = outcome(&bin("false"))?;
        assert!(bad.ran && bad.nonzero && !bad.timed_out);
        assert!(outcome("/nonexistent/hook").is_err());
        Ok(())
    }
}
