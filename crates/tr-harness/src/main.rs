#![forbid(unsafe_code)]
#![allow(clippy::print_stderr, clippy::print_stdout)]

use std::process::ExitCode;

use tr_engine::EnvMode;
use tr_harness::cli::{self, Command, RelayArgs};
use tr_harness::{HarnessError, difftest, disk_compat, oracle, rpc_diff, udp_relay::UdpRelay};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), HarnessError> {
    match cli::parse(std::env::args_os().skip(1))? {
        Command::Help => {
            print!("{}", cli::HELP);
            Ok(())
        }
        Command::Oracle(target, options) => oracle::launch(target, &options, &EnvMode::Process),
        Command::RpcDiff(options) => rpc_diff::run(&options, &EnvMode::Process),
        Command::DiskCompat => disk_compat::run(&EnvMode::Process),
        Command::Difftest(options) => difftest::run(&options, &EnvMode::Process),
        Command::Swarm(command) => tr_harness::swarm::run(command),
        Command::Relay(args) => tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?
            .block_on(relay(args)),
    }
}

async fn relay(args: RelayArgs) -> Result<(), HarnessError> {
    let relay = UdpRelay::bind(args.listen, args.faults, args.seed).await?;
    println!("{}", relay.local_addr()?);
    relay
        .run(args.engine, args.peers, async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
