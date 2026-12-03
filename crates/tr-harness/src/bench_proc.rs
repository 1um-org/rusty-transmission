//! Linux process sampling and the controlled benchmark transfer workload.

use std::ffi::OsStr;
use std::fs;
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::json;
use tr_codec::crypto::dh768::Dh768;
use tr_engine::EnvMode;

use crate::HarnessError;

use super::live::{Daemon, Launch, cleanup, docker};
use super::{Image, Trial, peers};

const MIB: f64 = 1024.0 * 1024.0;

pub(crate) struct RunDirectory(PathBuf);

impl RunDirectory {
    pub(crate) fn new(label: &str) -> Result<Self, HarnessError> {
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(error)?;
        let path = std::env::temp_dir().canonicalize()?.join(format!(
            "tr-{label}-{}-{}",
            std::process::id(),
            time.as_nanos()
        ));
        fs::DirBuilder::new().mode(0o700).create(&path)?;
        Ok(Self(path))
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }

    pub(crate) fn name(&self) -> Result<&str, HarnessError> {
        self.0
            .file_name()
            .and_then(OsStr::to_str)
            .ok_or_else(|| error("invalid fixture directory name"))
    }
}

impl Drop for RunDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ProcSample {
    pub(crate) rss_mib: f64,
    pub(crate) threads: usize,
    pub(crate) fds: usize,
    pub(crate) cpu_ticks: u64,
}

impl ProcSample {
    pub(crate) fn read(pid: u32) -> Result<Self, HarnessError> {
        let root = std::path::PathBuf::from(format!("/proc/{pid}"));
        let status = fs::read_to_string(root.join("status"))?;
        let stat = fs::read_to_string(root.join("stat"))?;
        let fds =
            fs::read_dir(root.join("fd"))?.try_fold(0, |total, entry| entry.map(|_| total + 1))?;
        Self::parse(&status, &stat, fds)
    }

    fn read_daemon(daemon: &Daemon) -> Result<Self, HarnessError> {
        let sample = daemon.exec(&["cat", "/proc/1/status", "/proc/1/stat"], None)?;
        let (status, stat) = sample
            .rsplit_once('\n')
            .ok_or_else(|| error("missing proc status/stat"))?;
        let list = ["ls", "-1", "/proc/1/fd"];
        let descriptors = daemon
            .exec(&list, None)
            .or_else(|_| daemon.exec(&list, Some("0")))?;
        let fds = descriptors.lines().count();
        Self::parse(status, stat, fds)
    }

    fn parse(status: &str, stat: &str, fds: usize) -> Result<Self, HarnessError> {
        let field = |key: &str| -> Result<u64, HarnessError> {
            status
                .lines()
                .find_map(|line| line.strip_prefix(key))
                .and_then(|line| line.split_whitespace().next())
                .ok_or_else(|| error(format!("missing {key} in proc status")))?
                .parse()
                .map_err(error)
        };
        let (_, suffix) = stat
            .rsplit_once(')')
            .ok_or_else(|| error("invalid /proc stat comm"))?;
        let mut ticks = suffix.split_whitespace().skip(11);
        let mut count = || -> Result<u64, HarnessError> {
            ticks
                .next()
                .ok_or_else(|| error("missing CPU ticks in /proc stat"))?
                .parse()
                .map_err(error)
        };
        Ok(Self {
            rss_mib: field("VmRSS:")? as f64 / 1024.0,
            threads: usize::try_from(field("Threads:")?).map_err(error)?,
            fds,
            cpu_ticks: count()?.saturating_add(count()?),
        })
    }
}

pub(super) struct Fixture {
    swarm: peers::Swarms,
    network: Network,
}

struct Network(String);

impl Fixture {
    pub(super) async fn start(
        directory: &RunDirectory,
        reference: &Image,
        platform: &str,
        env: &EnvMode,
    ) -> Result<Self, HarnessError> {
        let name = directory.name()?.to_owned();
        docker(Command::new("docker").args([
            "network",
            "create",
            "--subnet",
            "10.203.0.0/24",
            &name,
        ]))?;
        let network = Network(name);
        let swarm = peers::Swarms::start(
            directory,
            OsStr::new(&reference.digest),
            platform,
            &network.0,
            env,
        )
        .await?;
        Ok(Self { swarm, network })
    }

    pub(super) async fn trial(
        &self,
        image: &Image,
        platform: &str,
        env: &EnvMode,
    ) -> Result<Trial, HarnessError> {
        let run = RunDirectory::new("bench-trial")?;
        let mut daemon = Daemon::start(
            &run,
            Launch {
                target: image.target,
                image: OsStr::new(&image.digest),
                platform,
                network: &self.network.0,
                public_swarm: false,
                seeder: false,
            },
            env,
        )
        .await?;
        let mut readings = Vec::new();
        let mut latencies = Vec::new();
        let idle = phase(&mut daemon, 0, &mut readings, &mut latencies).await?;
        use peers::{PEAK_TORRENTS as PEAK, STEADY_TORRENTS as STEADY};
        self.swarm.load(&mut daemon, &run, 0, STEADY).await?;
        peers::await_ready(&mut daemon, STEADY).await?;
        let transfer_before = downloaded(&mut daemon).await?;
        let before = ProcSample::read_daemon(&daemon)?;
        let start = Instant::now();
        let active = phase(&mut daemon, STEADY, &mut readings, &mut latencies).await?;
        let transfer_after = downloaded(&mut daemon).await?;
        let elapsed = start.elapsed().as_secs_f64();
        let after = ProcSample::read_daemon(&daemon)?;
        ensure(
            transfer_after > transfer_before,
            "benchmark steady phase transferred zero bytes",
        )?;
        self.swarm.load(&mut daemon, &run, STEADY, PEAK).await?;
        peers::await_ready(&mut daemon, PEAK).await?;
        let peak = phase(&mut daemon, PEAK, &mut readings, &mut latencies).await?;
        let stop = daemon.stop()?;
        latencies.sort_by(f64::total_cmp);
        let rpc_p95_ms = latencies
            .get((latencies.len() * 95).div_ceil(100).saturating_sub(1))
            .copied()
            .ok_or_else(|| error("no RPC timing samples"))?;
        Ok(Trial {
            rss_mib: [idle, active, peak],
            threads: readings
                .iter()
                .map(|sample: &ProcSample| sample.threads)
                .max()
                .unwrap_or(0),
            fds: readings
                .iter()
                .map(|sample: &ProcSample| sample.fds)
                .max()
                .unwrap_or(0),
            cpu_ticks: after.cpu_ticks.saturating_sub(before.cpu_ticks) as f64,
            rate_mib_s: transfer_after.saturating_sub(transfer_before) as f64 / MIB / elapsed,
            rpc_p95_ms,
            stop_s: stop.as_secs_f64(),
        })
    }
}

impl Drop for Network {
    fn drop(&mut self) {
        cleanup(&["network", "rm", &self.0]);
    }
}

async fn phase(
    daemon: &mut Daemon,
    expected: usize,
    resources: &mut Vec<ProcSample>,
    latencies: &mut Vec<f64>,
) -> Result<f64, HarnessError> {
    let second = Duration::from_secs(1);
    let mut tick = tokio::time::interval_at(tokio::time::Instant::now() + second, second);
    let mut peak = 0.0_f64;
    for _ in 0..10 {
        tick.tick().await;
        let start = Instant::now();
        daemon
            .call("session_get", json!({"fields":["speed_limit_down"]}))
            .await?;
        latencies.push(start.elapsed().as_secs_f64() * 1000.0);
        let start = Instant::now();
        let torrents = daemon
            .call(
                "torrent_get",
                json!({"fields":["id","corrupt_ever","total_size","have_valid","peers_connected","status"]}),
            )
            .await?;
        latencies.push(start.elapsed().as_secs_f64() * 1000.0);
        let torrents = peers::rows(&torrents)?;
        ensure(
            torrents.len() == expected
                && torrents.iter().all(|row| {
                    peers::number(row, "corrupt_ever") == Some(0)
                        && peers::number(row, "peers_connected") == Some(2)
                        && (expected != peers::STEADY_TORRENTS
                            || peers::number(row, "status") == Some(4))
                }),
            format!(
                "expected {expected} torrents with two connected peers each and no corrupt bytes"
            ),
        )?;
        let sample = ProcSample::read_daemon(daemon)?;
        peak = peak.max(sample.rss_mib);
        resources.push(sample);
    }
    Ok(peak)
}

async fn downloaded(daemon: &mut Daemon) -> Result<u64, HarnessError> {
    let stats = daemon.call("session_stats", json!({})).await?;
    stats
        .pointer("/current_stats/downloaded_bytes")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| error("benchmark session stats missing downloaded_bytes"))
}

pub(super) fn time_dh() -> Result<f64, HarnessError> {
    let primed = Dh768::from_private([19; 20]).public_key();
    let t0 = Instant::now();
    for tag in 1..=128_u8 {
        let alice = Dh768::from_private([tag; 20]);
        std::hint::black_box(alice.public_key());
        std::hint::black_box(alice.shared_secret(&primed).map_err(error)?);
    }
    Ok(t0.elapsed().as_secs_f64() * 1000.0 / 128.0)
}

pub(super) fn median(values: impl Iterator<Item = f64>) -> f64 {
    let mut values: Vec<_> = values.collect();
    values.sort_by(f64::total_cmp);
    values.get(values.len() / 2).copied().unwrap_or(f64::NAN)
}

pub(crate) fn ensure(ok: bool, message: impl std::fmt::Display) -> Result<(), HarnessError> {
    if ok { Ok(()) } else { Err(error(message)) }
}

pub(crate) fn error(message: impl std::fmt::Display) -> HarnessError {
    HarnessError::Argument(message.to_string())
}
