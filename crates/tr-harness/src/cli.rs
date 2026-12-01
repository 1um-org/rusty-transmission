//! The harness's additive command-line entry points.

use std::ffi::OsString;
use std::net::SocketAddr;

use crate::HarnessError;
use crate::difftest::{self, Suite};
use crate::oracle::{LaunchOptions, Target};
use crate::rpc_diff;
use crate::udp_relay::Faults;

pub const HELP: &str = "Usage: tr-harness <command> [options]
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
