//! The harness's additive command-line entry points.

use std::ffi::OsString;
use std::net::SocketAddr;

use crate::HarnessError;
use crate::difftest::{self, Suite};
use crate::oracle::{LaunchOptions, Target};
use crate::privacy_netns::Worker;
use crate::rpc_diff;
use crate::udp_relay::Faults;

pub const HELP: &str = "Usage: tr-harness <command> [options]
  docker-smoke [--local-selftest]
  privacy-netns
  oracle <reference|product|port> [--image REF] [-- DAEMON_ARGS...]
  rpc-diff [--profiles both|compat|strict] [--inject-diff] [--port]
  disk-compat
  difftest [--all|--parsers|--peer|--lib] [--seed N] [--count N] [--session-count N] [--oracle]
  swarm [--list | SCENARIO ...]
  udp-relay --engine ADDR --peer ADDR [--peer ADDR ...] [--listen ADDR]
            [--seed N] [--drop-per-mille N] [--reorder-per-mille N]
            [--reorder-delay-ms N] [--jitter-ms N]
";

pub enum Command {
    Help,
    DockerSmoke { local_selftest: bool },
    PrivacyNetns(Option<Worker>),
    Oracle(Target, LaunchOptions),
    Relay(RelayArgs),
    RpcDiff(rpc_diff::Options),
    DiskCompat,
    Difftest(difftest::Options),
    Swarm(crate::swarm::Command),
}

pub struct RelayArgs {
    pub listen: SocketAddr,
    pub engine: SocketAddr,
    pub peers: Vec<SocketAddr>,
    pub faults: Faults,
    pub seed: u64,
}

pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Command, HarnessError> {
    let mut args = args.into_iter();
    let Some(name) = args.next() else {
        return Ok(Command::Help);
    };
    match name.to_str() {
        Some("--help" | "-h" | "help") => Ok(Command::Help),
        Some("docker-smoke") => {
            let local_selftest = match args.next().as_deref() {
                None => false,
                Some(flag) if flag == "--local-selftest" && args.next().is_none() => true,
                _ => return Err(argument("unexpected docker-smoke option")),
            };
            Ok(Command::DockerSmoke { local_selftest })
        }
        Some("privacy-netns") => parse_privacy(args).map(Command::PrivacyNetns),
        Some("oracle") => parse_oracle(args),
        Some("rpc-diff") => rpc_diff::Options::parse(args).map(Command::RpcDiff),
        Some("disk-compat") if args.next().is_none() => Ok(Command::DiskCompat),
        Some("disk-compat") => Err(argument("disk-compat takes no flags")),
        Some(name @ ("difftest" | "difftest-parsers" | "difftest-peer" | "difftest-lib")) => {
            let suite = match name {
                "difftest-parsers" => Suite::Parsers,
                "difftest-peer" => Suite::Peer,
                "difftest-lib" => Suite::Library,
                _ => Suite::All,
            };
            difftest::Options::parse(suite, args).map(Command::Difftest)
        }
        Some("swarm") => crate::swarm::parse(args).map(Command::Swarm),
        Some("udp-relay") => parse_relay(args).map(Command::Relay),
        _ => Err(argument("unknown harness command (see --help)")),
    }
}

fn parse_privacy(mut args: impl Iterator<Item = OsString>) -> Result<Option<Worker>, HarnessError> {
    let Some(mode) = args.next() else {
        return Ok(None);
    };
    let missing = || argument("invalid privacy fixture worker arguments");
    let mut next = || args.next().ok_or_else(missing);
    let worker = match mode.to_str() {
        Some("--stub-worker") => Worker::Stub(
            args.next()
                .map(|v| number(&v, "peer address"))
                .transpose()?,
        ),
        Some("--capture-worker") => {
            let seconds = number(&next()?, "capture duration")?;
            if !(1..=60).contains(&seconds) {
                return Err(missing());
            }
            let hash = args
                .next()
                .map(|value| number(&value, "private torrent hash"))
                .transpose()?;
            Worker::Capture(seconds, hash)
        }
        Some("--probe-worker") => Worker::Probe(number(&next()?, "probe address")?),
        Some("--http-worker") => {
            let address = number(&next()?, "HTTP address")?;
            let path = next()?.into_string().map_err(|_| missing())?;
            let body = args
                .next()
                .map(OsString::into_string)
                .transpose()
                .map_err(|_| missing())?;
            let auth = args
                .next()
                .map(OsString::into_string)
                .transpose()
                .map_err(|_| missing())?;
            Worker::Http {
                address,
                path,
                body,
                auth,
            }
        }
        _ => return Err(missing()),
    };
    if args.next().is_some() {
        return Err(missing());
    }
    Ok(Some(worker))
}

fn parse_oracle(mut args: impl Iterator<Item = OsString>) -> Result<Command, HarnessError> {
    let target = match args.next().as_deref().and_then(|value| value.to_str()) {
        Some("reference") => Target::Reference,
        Some("product") => Target::Product,
        Some("port") => Target::Port,
        _ => return Err(argument("oracle requires reference, product, or port")),
    };
    let mut options = LaunchOptions::default();
    while let Some(flag) = args.next() {
        match flag.to_str() {
            Some("--image") => {
                options.image = Some(
                    args.next()
                        .ok_or_else(|| argument("--image requires a value"))?,
                );
            }
            Some("--") => {
                options.daemon_args.extend(args);
                break;
            }
            _ => {
                return Err(argument(
                    "unknown oracle option (daemon arguments follow --)",
                ));
            }
        }
    }
    Ok(Command::Oracle(target, options))
}

fn parse_relay(mut args: impl Iterator<Item = OsString>) -> Result<RelayArgs, HarnessError> {
    let mut engine = None;
    let mut listen = None;
    let mut peers = Vec::new();
    let mut faults = Faults::default();
    let mut seed = 0;
    while let Some(flag) = args.next() {
        let flag = flag
            .to_str()
            .ok_or_else(|| argument("invalid relay option"))?;
        let value = args
            .next()
            .ok_or_else(|| argument(format!("{flag} requires a value")))?;
        match flag {
            "--listen" => listen = Some(number(&value, flag)?),
            "--engine" => engine = Some(number(&value, flag)?),
            "--peer" => peers.push(number(&value, flag)?),
            "--seed" => seed = number(&value, flag)?,
            "--drop-per-mille" => faults.drop_per_mille = number(&value, flag)?,
            "--reorder-per-mille" => faults.reorder_per_mille = number(&value, flag)?,
            "--reorder-delay-ms" => faults.reorder_delay_ms = number(&value, flag)?,
            "--jitter-ms" => faults.jitter_ms = number(&value, flag)?,
            _ => return Err(argument(format!("unknown relay option {flag}"))),
        }
    }
    let engine: SocketAddr = engine.ok_or_else(|| argument("--engine is required"))?;
    if peers.is_empty() {
        return Err(argument("at least one --peer is required"));
    }
    let listen = listen.unwrap_or(SocketAddr::new(engine.ip(), 0));
    Ok(RelayArgs {
        listen,
        engine,
        peers,
        faults: faults.validate()?,
        seed,
    })
}

fn number<T: std::str::FromStr>(value: &OsString, flag: &str) -> Result<T, HarnessError> {
    value
        .to_str()
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| argument(format!("invalid value for {flag}")))
}

fn argument(message: impl Into<String>) -> HarnessError {
    HarnessError::Argument(message.into())
}

/// Duration for the in-process soak.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SoakOpts {
    pub hours: u64,
}

impl Default for SoakOpts {
    fn default() -> Self {
        Self { hours: 24 }
    }
}

/// Sample count and optional port-baseline selection for the benchmark.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BenchOpts {
    pub runs: u32,
    /// An explicit override. The runner selects the pinned baseline by default.
    pub port_image: Option<OsString>,
    pub waive_port_bench: bool,
}

impl Default for BenchOpts {
    fn default() -> Self {
        Self {
            runs: 7,
            port_image: None,
            waive_port_bench: false,
        }
    }
}

/// A user-supplied torrent path or a request for the isolated selftest.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RealTorrentOpts {
    pub torrent: Option<std::path::PathBuf>,
    pub local_selftest: bool,
}
