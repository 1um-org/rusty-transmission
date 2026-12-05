//! Isolated Docker daemon interoperability and fixture worker entry points.
use std::ffi::OsString;
use std::io::{self, Write};
use std::net::SocketAddr;
use std::path::PathBuf;

use crate::HarnessError;

#[path = "swarm_batch.rs"]
mod batch;
#[path = "swarm_data.rs"]
mod data;
#[path = "swarm_matrix.rs"]
mod matrix;
#[path = "swarm_ops.rs"]
mod ops;
#[path = "swarm_pool.rs"]
mod pool;
#[path = "swarm_rates.rs"]
mod rates;
#[path = "swarm_rpc.rs"]
mod rpc;
#[path = "swarm_runtime.rs"]
mod runtime;
#[path = "swarm_runtime_util.rs"]
mod runtime_util;
#[path = "swarm_storage.rs"]
mod storage;
#[path = "swarm_storage_verify.rs"]
mod storage_verify;
#[path = "swarm_teardown.rs"]
mod teardown;
#[path = "swarm_run_transfer.rs"]
mod transfer;
#[path = "swarm_transfer_exec.rs"]
mod transfer_exec;
#[path = "swarm_transfer_exec.rs"]
mod transfer_exec;

pub(super) use data::Data;
use matrix::{CASES, Kind, Trace};

type Result<T> = std::result::Result<T, HarnessError>;

pub(super) fn fixture(subnet: u8) -> String {
    format!("10.202.{subnet}.10")
}

pub enum Command {
    Run(Vec<String>),
    List,
    Serve(PathBuf),
    Rpc {
        address: SocketAddr,
        method: String,
        params: String,
        legacy: bool,
    },
    Http {
        address: SocketAddr,
        path: String,
    },
}

pub fn parse(mut args: impl Iterator<Item = OsString>) -> Result<Command> {
    let first = args.next();
    let next = |args: &mut dyn Iterator<Item = OsString>| {
        args.next()
            .and_then(|arg| arg.into_string().ok())
            .ok_or_else(|| fail("missing swarm worker argument"))
    };
    let command = match first.as_deref().and_then(|arg| arg.to_str()) {
        Some("--list") => Command::List,
        Some("--serve") => Command::Serve(PathBuf::from(next(&mut args)?)),
        Some("--rpc-batch") => Command::Rpc {
            address: local_address("127.0.0.1:1")?,
            method: "__batch".into(),
            params: next(&mut args)?,
            legacy: false,
        },
        Some("--rpc" | "--legacy-rpc") => Command::Rpc {
            address: local_address(&next(&mut args)?)?,
            method: next(&mut args)?,
            params: next(&mut args)?,
            legacy: first.as_deref().is_some_and(|arg| arg == "--legacy-rpc"),
        },
        Some("--http") => Command::Http {
            address: local_address(&next(&mut args)?)?,
            path: next(&mut args)?,
        },
        _ => {
            return first
                .into_iter()
                .chain(args)
                .map(|arg| arg.into_string().map_err(|_| fail("invalid scenario name")))
                .collect::<Result<_>>()
                .map(Command::Run);
        }
    };
    if args.next().is_some() {
        return Err(fail("unexpected swarm worker argument"));
    }
    Ok(command)
}

fn local_address(input: &str) -> Result<SocketAddr> {
    let address: SocketAddr = input
        .parse()
        .map_err(|_| fail("invalid fixture socket address"))?;
    match address {
        SocketAddr::V4(addr) if addr.ip().octets().starts_with(&[10, 202]) => Ok(address),
        addr if addr.ip().is_loopback() => Ok(address),
        _ => Err(fail("worker address is outside the swarm fixture network")),
    }
}

fn fail(message: impl Into<String>) -> HarnessError {
    HarnessError::Argument(message.into())
}

fn ensure(condition: bool, message: impl Into<String>) -> Result<()> {
    condition.then_some(()).ok_or_else(|| fail(message))
}

pub fn run(command: Command) -> Result<()> {
    match command {
        Command::List => {
            for case in CASES {
                writeln!(io::stdout(), "{}", case.name)?;
            }
            Ok(())
        }
        Command::Run(names) => {
            let selected = if names.is_empty() || names.as_slice() == ["all"] {
                CASES.to_vec()
            } else {
                names
                    .iter()
                    .map(|name| {
                        CASES
                            .iter()
                            .find(|case| case.name == name)
                            .copied()
                            .ok_or_else(|| fail(format!("unknown swarm scenario {name}")))
                    })
                    .collect::<Result<_>>()?
            };
            pool::run_cases(&selected)
        }
        worker => tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?
            .block_on(async move {
                match worker {
                    Command::Serve(root) => crate::swarm_servers::serve(&root).await,
                    Command::Rpc {
                        address,
                        method,
                        params,
                        legacy,
                    } => {
                        if method == "__batch" {
                            return batch::run(&params).await;
                        }
                        let value = serde_json::from_str(&params).map_err(io::Error::other)?;
                        let reply =
                            rates::fixture_rpc(rpc::Rpc::new(address, legacy), &method, &value)
                                .await?;
                        writeln!(io::stdout(), "{reply}")?;
                        Ok(())
                    }
                    Command::Http { address, path } => {
                        let body = rpc::get(address, &path).await?;
                        io::stdout().write_all(&body)?;
                        Ok(())
                    }
                    Command::Run(_) | Command::List => Err(fail("invalid swarm worker command")),
                }
            }),
    }
}
