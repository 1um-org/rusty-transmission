//! Local regression gates for the generated codec property targets.

use std::path::Path;
use std::process::Command;
use std::thread;

use crate::check::TierArgs;

const TARGETS: [&str; 13] = [
    "bencode",
    "metainfo",
    "magnet",
    "resume",
    "json_rpc",
    "compat",
    "bt_wire",
    "ltep",
    "tracker_udp",
    "dht_msg",
    "blocklist",
    "clients",
    "wildmat_url",
];
const FUZZ_FLAGS: [&str; 6] = [
    "-seed=20261115",
    "-runs=1000000",
    "-max_total_time=3600",
    "-timeout=5",
    "-rss_limit_mb=1024",
    "-max_len=16777217",
];
const MIN_RUNS: u64 = 1_000_000;
const PARALLELISM: usize = 4;
const NIGHTLY: &str = "nightly-2026-11-10";

pub(crate) fn run_t3(root: &Path, args: &TierArgs, offline: bool) -> Result<(), String> {
    if !args.with_soak {
        println!("The 24-hour soak is opt-in. Run either command to include it:");
        println!("cargo run --release --locked --offline -p tr-harness -- soak --hours 24");
        println!("cargo xtask tier t3 --with-soak");
    }
    let missing: Vec<_> = TARGETS
        .iter()
        .map(|target| format!("fuzz/fuzz_targets/{target}.rs"))
        .filter(|path| !root.join(path).is_file())
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "missing T3 property targets: {}",
            missing.join(", ")
        ));
    }
    let mut results = thread::scope(|scope| {
        let mut results = Vec::new();
        for batch in TARGETS.chunks(PARALLELISM) {
            let workers: Vec<_> = batch
                .iter()
                .map(|&target| (target, scope.spawn(move || fuzz(root, target, offline))))
                .collect();
            results.extend(workers.into_iter().map(|(target, worker)| {
                worker
                    .join()
                    .unwrap_or_else(|_| Err(format!("{target}: worker failed")))
            }));
        }
        results
    });
    let mut bench = harness(root, offline);
    bench.args(["bench", "--runs", "7"]);
    if let Some(image) = &args.image {
        bench.args(["--image", image]);
    }
    if let Some(image) = &args.port_image {
        bench.args(["--port-image", image]);
    } else if args.waive_port_bench {
        bench.arg("--waive-port-bench");
    }
    results.push(run_harness(bench, "bench"));
    if args.with_soak {
        let mut soak = harness(root, offline);
        soak.args(["soak", "--hours", "24"]);
        results.push(run_harness(soak, "soak"));
    }
    collect_failures(results)
}

fn fuzz(root: &Path, target: &str, offline: bool) -> Result<(), String> {
    let mut command = Command::new("rustup");
    command
        .current_dir(root)
        .args(["run", NIGHTLY, "cargo", "fuzz", "run", target, "--"])
        .args(FUZZ_FLAGS);
    if offline {
        command.env("CARGO_NET_OFFLINE", "true");
    }
    let output = command
        .output()
        .map_err(|error| format!("{target}: {error}"))?;
    let status = output.status.to_string();
    let stderr = String::from_utf8_lossy(&output.stderr);
    validate_result(target, output.status.success(), &status, &stderr)?;
    println!("{target}: passed");
    Ok(())
}

pub(crate) fn validate_result(
    target: &str,
    success: bool,
    status: &str,
    stderr: &str,
) -> Result<(), String> {
    if !success {
        let tail: Vec<_> = stderr.lines().rev().take(16).collect();
        let detail = tail.into_iter().rev().collect::<Vec<_>>().join("\n");
        return Err(format!("{target}: {status}\n{detail}"));
    }
    let summary = stderr
        .lines()
        .rev()
        .find_map(|line| line.trim_start().strip_prefix("Done "))
        .ok_or_else(|| format!("{target}: missing libFuzzer completion summary"))?;
    let mut fields = summary.split_whitespace();
    let count = fields.next().and_then(|count| count.parse::<u64>().ok());
    let count = count
        .filter(|_| {
            fields.next() == Some("runs") && fields.next() == Some("in") && fields.next().is_some()
        })
        .ok_or_else(|| format!("{target}: invalid libFuzzer completion summary"))?;
    if count < MIN_RUNS {
        return Err(format!(
            "{target}: completed {count} runs, expected at least {MIN_RUNS}"
        ));
    }
    Ok(())
}

pub(crate) fn collect_failures(
    results: impl IntoIterator<Item = Result<(), String>>,
) -> Result<(), String> {
    let failures: Vec<_> = results.into_iter().filter_map(Result::err).collect();
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}

fn harness(root: &Path, offline: bool) -> Command {
    let mut command = Command::new("cargo");
    command.current_dir(root).args(["run", "--release"]);
    if offline {
        command.args(["--locked", "--offline"]);
    }
    command.args(["-p", "tr-harness", "--"]);
    command
}

fn run_harness(mut command: Command, step: &str) -> Result<(), String> {
    let status = command
        .status()
        .map_err(|error| format!("{step}: {error}"))?;
    if !status.success() {
        return Err(format!("{step}: {status}"));
    }
    Ok(())
}
