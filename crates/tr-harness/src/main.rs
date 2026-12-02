#![forbid(unsafe_code)]
#![allow(clippy::print_stderr, clippy::print_stdout)]

use std::process::ExitCode;

use tr_engine::EnvMode;
use tr_harness::cli::{self, Command, RelayArgs};
use tr_harness::{
    HarnessError, bench, difftest, disk_compat, docker_smoke, oracle, privacy_netns, real_torrent,
    rpc_diff, soak, udp_relay::UdpRelay,
};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            match error {
                HarnessError::Privacy {
                    vector: vector @ 1..=8,
                    ..
                } => ExitCode::from(vector + 9),
                _ => ExitCode::FAILURE,
            }
        }
    }
}

fn run() -> Result<(), HarnessError> {
    match cli::parse(std::env::args_os().skip(1))? {
        Command::Help => {
            print!("{}", cli::HELP);
            Ok(())
        }
        Command::DockerSmoke {
            local_selftest: true,
        } => docker_smoke::local_selftest(),
        Command::DockerSmoke {
            local_selftest: false,
        } => docker_smoke::run(),
        Command::PrivacyNetns(Some(worker)) => privacy_netns::worker(worker),
        Command::PrivacyNetns(None) => privacy_netns::run(),
        Command::Oracle(target, options) => oracle::launch(target, &options, &EnvMode::Process),
        Command::RpcDiff(options) => rpc_diff::run(&options, &EnvMode::Process),
        Command::DiskCompat => disk_compat::run(&EnvMode::Process),
        Command::Difftest(options) => difftest::run(&options, &EnvMode::Process),
        Command::Swarm(command) => tr_harness::swarm::run(command),
        Command::Soak(options) => soak::run(&options),
        Command::BenchTracker(seeders) => bench::tracker_worker(seeders),
        Command::Bench(options) => bench::run(&options, &EnvMode::Process),
        Command::RealTorrent(options) => real_torrent::run(&options, &EnvMode::Process),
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
