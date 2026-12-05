//! Linux process sampling and the controlled benchmark transfer workload.

use std::ffi::OsStr;
use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::process::{Child, ChildStdin, ChildStdout, Command};
use std::time::{Duration, Instant};

use serde_json::json;
use tr_engine::EnvMode;

use crate::HarnessError;

use super::live::{Daemon, Launch, docker};
pub(crate) use super::tracker::RunDirectory;
pub(super) use super::tracker::{median, time_dh};
use super::{Image, Trial, peers, tracker::Network};

const MIB: f64 = 1024.0 * 1024.0;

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
        let fds = fs::read_dir(root.join("fd"))?.try_fold(0, |n, e| e.map(|_| n + 1))?;
        Self::parse(&status, &stat, fds)
    }
    fn parse(status: &str, stat: &str, fds: usize) -> Result<Self, HarnessError> {
        let field = |k: &str| -> Result<u64, HarnessError> {
            let line = status.lines().find_map(|l| l.strip_prefix(k));
            line.and_then(|l| l.split_whitespace().next())
                .ok_or_else(|| error(format!("missing {k} in proc status")))?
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

struct ProcReader {
    child: Child,
    stdin: Option<ChildStdin>,
    stdout: BufReader<ChildStdout>,
}

impl Drop for ProcReader {
    fn drop(&mut self) {
        drop(self.stdin.take());
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl ProcReader {
    fn open(daemon: &Daemon, product: bool) -> Result<Self, HarnessError> {
        if product {
            let mut reader = Self::spawn(daemon, Some("0"))?;
            reader.read()?;
            return Ok(reader);
        }
        if let Ok(mut reader) = Self::spawn(daemon, None)
            && reader.read().is_ok()
        {
            return Ok(reader);
        }
        let mut reader = Self::spawn(daemon, Some("0"))?;
        reader.read()?;
        Ok(reader)
    }
    fn spawn(daemon: &Daemon, user: Option<&str>) -> Result<Self, HarnessError> {
        let cmd = "while IFS= read -r _; do cat /proc/1/status; echo ===S===; cat /proc/1/stat; echo ===U===; cat /proc/uptime; echo ===F===; ls -1 /proc/1/fd || exit 1; echo ===E===; done";
        let mut child = daemon.spawn_exec(&["sh", "-c", cmd], user)?;
        let stdin = child.stdin.take().ok_or_else(|| error("missing stdin"))?;
        let stdout = BufReader::new(child.stdout.take().ok_or_else(|| error("missing stdout"))?);
        Ok(Self {
            child,
            stdin: Some(stdin),
            stdout,
        })
    }

    fn read(&mut self) -> Result<(ProcSample, f64), HarnessError> {
        let stdin = self.stdin.as_mut().ok_or_else(|| error("stdin closed"))?;
        stdin.write_all(b"\n")?;
        stdin.flush()?;
        let (mut raw, mut line) = (String::new(), String::new());
        loop {
            line.clear();
            if self.stdout.read_line(&mut line)? == 0 {
                return Err(error("proc reader EOF"));
            }
            if line.trim() == "===E===" {
                break;
            }
            raw.push_str(&line);
        }
        let (status, rest) = part(&raw, "\n===S===\n")?;
        let (stat, rest) = part(rest, "\n===U===\n")?;
        let (up, fds) = part(rest, "\n===F===\n")?;
        let uptime: f64 = up
            .split_whitespace()
            .next()
            .ok_or_else(|| error("no uptime"))?
            .parse()
            .map_err(error)?;
        let fd_count = fds.lines().count();
        ensure(fd_count > 0, "empty /proc/1/fd")?;
        Ok((ProcSample::parse(status, stat.trim(), fd_count)?, uptime))
    }
}

fn part<'a>(s: &'a str, sep: &str) -> Result<(&'a str, &'a str), HarnessError> {
    s.split_once(sep).ok_or_else(|| error("proc parse"))
}

pub(super) struct Fixture {
    swarm: peers::Swarms,
    network: Network,
}

impl Fixture {
    pub(super) async fn start(
        directory: &RunDirectory,
        reference: &Image,
        platform: &str,
        env: &EnvMode,
    ) -> Result<Self, HarnessError> {
        let name = directory.name()?.to_owned();
        let net_args = ["network", "create", "--subnet", "10.203.0.0/24", &name];
        docker(Command::new("docker").args(net_args))?;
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
        let run = RunDirectory::new(&format!("bench-{:?}", image.target).to_ascii_lowercase())?;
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
        let mut sampler =
            ProcReader::open(&daemon, image.target == crate::oracle::Target::Product)?;
        let mut probe = Probe {
            d: &mut daemon,
            s: &mut sampler,
            res: Vec::new(),
            lat: Vec::new(),
        };
        const STEADY_SECS: usize = 15;
        let idle = probe.phase(0, 10, false).await?;
        use peers::{PEAK_TORRENTS as PEAK, STEADY_TORRENTS as STEADY};
        self.swarm.load(probe.d, &run, 0, STEADY).await?;
        peers::await_ready(probe.d, STEADY).await?;
        let (before, up0) = probe.s.read()?;
        let transfer_before = downloaded(probe.d).await?;
        let start = Instant::now();
        let active = probe.phase(STEADY, STEADY_SECS, false).await?;
        let transfer_after = downloaded(probe.d).await?;
        let elapsed = start.elapsed().as_secs_f64();
        let (after, up1) = probe.s.read()?;
        let cpu_s = (up1 - up0).max(1.0);
        ensure(transfer_after > transfer_before, "steady transferred zero")?;
        self.swarm.load(probe.d, &run, STEADY, PEAK).await?;
        peers::await_ready(probe.d, PEAK).await?;
        let peak = probe.phase(PEAK, 6, true).await?;
        let (readings, mut latencies) = (probe.res, probe.lat);
        drop(sampler);
        let stop = daemon.stop()?;
        latencies.sort_by(f64::total_cmp);
        let rpc_p95_ms = latencies
            .get((latencies.len() * 95).div_ceil(100).saturating_sub(1))
            .copied()
            .ok_or_else(|| error("no RPC timing samples"))?;
        let max_of = |f: fn(&ProcSample) -> usize| readings.iter().map(f).max().unwrap_or(0);
        Ok(Trial {
            rss_mib: [idle, active, peak],
            threads: max_of(|s| s.threads),
            fds: max_of(|s| s.fds),
            cpu_ticks: (after.cpu_ticks.saturating_sub(before.cpu_ticks) as f64)
                * (STEADY_SECS as f64 / cpu_s),
            rate_mib_s: transfer_after.saturating_sub(transfer_before) as f64 / MIB / elapsed,
            rpc_p95_ms,
            stop_s: stop.as_secs_f64(),
        })
    }
}

struct Probe<'a> {
    d: &'a mut Daemon,
    s: &'a mut ProcReader,
    res: Vec<ProcSample>,
    lat: Vec<f64>,
}

impl Probe<'_> {
    async fn rpc(
        &mut self,
        m: &str,
        a: serde_json::Value,
    ) -> Result<serde_json::Value, HarnessError> {
        let start = Instant::now();
        let res = self.d.call(m, a).await?;
        self.lat.push(start.elapsed().as_secs_f64() * 1000.0);
        Ok(res)
    }

    async fn phase(&mut self, exp: usize, secs: usize, peak: bool) -> Result<f64, HarnessError> {
        let step = Duration::from_secs(1);
        let mut tick = tokio::time::interval_at(tokio::time::Instant::now() + step, step);
        let mut rss = Vec::with_capacity(secs);
        for _ in 0..secs {
            tick.tick().await;
            self.rpc("session_get", json!({"fields":["speed_limit_down"]}))
                .await?;
            let q = json!({"fields":["id","corrupt_ever","total_size","have_valid","peers_connected","status"]});
            let torrents = self.rpc("torrent_get", q).await?;
            let rows = peers::rows(&torrents)?;
            let col = |k| rows.iter().filter_map(move |r| peers::number(r, k));
            let (min_p, max_c) = (col("peers_connected").min(), col("corrupt_ever").max());
            let ok = rows.len() == exp
                && (exp == 0 || (min_p == Some(2) && max_c == Some(0)))
                && (exp != peers::STEADY_TORRENTS || col("status").all(|s| s == 4));
            ensure(
                ok,
                format!("{exp}: n={} p={min_p:?} c={max_c:?}", rows.len()),
            )?;
            let (sample, _) = self.s.read()?;
            rss.push(sample.rss_mib);
            self.res.push(sample);
        }
        Ok(if peak {
            rss.into_iter().fold(0.0_f64, f64::max)
        } else {
            median(rss.iter().skip(rss.len() / 2).copied())
        })
    }
}

async fn downloaded(daemon: &mut Daemon) -> Result<u64, HarnessError> {
    let stats = daemon.call("session_stats", json!({})).await?;
    stats
        .pointer("/current_stats/downloaded_bytes")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| error("benchmark session stats missing downloaded_bytes"))
}

pub(crate) fn ensure(ok: bool, message: impl std::fmt::Display) -> Result<(), HarnessError> {
    if ok { Ok(()) } else { Err(error(message)) }
}

pub(crate) fn error(message: impl std::fmt::Display) -> HarnessError {
    HarnessError::Argument(message.to_string())
}
