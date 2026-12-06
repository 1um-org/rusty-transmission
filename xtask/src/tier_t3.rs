//! Local regression gates for the generated codec property targets.
use crate::check::TierArgs;
use crate::{TmpDir, cache_root, print_timings, timed};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::time::{Duration, Instant};
use std::{env, fs, thread};

const TARGETS: &str = "bencode|wildmat_url|blocklist|magnet|metainfo|resume|compat|json_rpc|\
bt_wire|ltep|tracker_udp|dht_msg|clients";
const TARGET_COUNT: usize = 13;
const FUZZ_FLAGS: &str = "-seed=20261115|-runs=1000000|-max_total_time=3600|-timeout=5|\
-rss_limit_mb=1024|-max_len=16777217";
const MIN_RUNS: u64 = 1_000_000;
const NIGHTLY: &str = "nightly-2026-11-10";
type FuzzDirs<'a> = (&'a Path, &'a Path, &'a Path);

pub(crate) fn fuzz_cache_dir() -> PathBuf {
    let custom = env::var_os("TR_FUZZ_CACHE_DIR").filter(|v| !v.is_empty());
    custom.map_or_else(|| cache_root().join("fuzz"), PathBuf::from)
}
pub(crate) fn run_t3(root: &Path, args: &TierArgs, offline: bool) -> Result<(), String> {
    let (start, mut timings) = (Instant::now(), Vec::new());
    let res = run_t3_stages(root, args, offline, &mut timings);
    print_timings("t3", start, &timings);
    res
}
fn run_t3_stages(
    root: &Path,
    args: &TierArgs,
    offline: bool,
    timings: &mut Vec<(&'static str, Duration)>,
) -> Result<(), String> {
    if !args.with_soak {
        println!("The 24-hour soak is opt-in. Run either command to include it:");
        println!("cargo run --release --locked --offline -p tr-harness -- soak --hours 24");
        println!("cargo xtask tier t3 --with-soak");
    }
    let missing: Vec<_> = TARGETS
        .split('|')
        .map(|t| format!("fuzz/fuzz_targets/{t}.rs"))
        .filter(|p| !root.join(p).is_file())
        .collect();
    if !missing.is_empty() {
        let list = missing.join(", ");
        return Err(format!("missing T3 property targets: {list}"));
    }
    let ncpu = thread::available_parallelism().map_or(4, usize::from);
    let jobs = resolve_fuzz_jobs(env::var("TR_FUZZ_JOBS").ok().as_deref(), ncpu)?;
    let cache = fuzz_cache_dir();
    let (td, ar) = (cache.join("target"), cache.join("artifacts"));
    let cr = cache.join(format!("corpus-{}", std::process::id()));
    let _ = fs::remove_dir_all(&cr);
    for dir in [&td, &ar, &cr] {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let corpus = TmpDir(cr);
    let dirs: FuzzDirs<'_> = (&td, &corpus.0, &ar);
    let (fb, fr, hr) = thread::scope(|s| {
        let hb = s.spawn(|| {
            let (t, c) = (Instant::now(), cargo_harness(root, "build", offline));
            (run_harness(c, "harness-release"), t.elapsed())
        });
        let tb = Instant::now();
        let fb = (fuzz_build(root, &td, offline), tb.elapsed());
        let fr = fb.0.is_ok().then(|| {
            let tr = Instant::now();
            (run_fuzz_pool(root, dirs, offline, jobs), tr.elapsed())
        });
        let p = (Err("harness-release panicked".into()), Duration::ZERO);
        (fb, fr, hb.join().unwrap_or(p))
    });
    timings.push(("fuzz-build", fb.1));
    if let Some((_, d)) = &fr {
        timings.push(("fuzz-13x1M", *d));
    }
    timings.push(("harness-release", hr.1));
    fb.0?;
    if let Some((res, _)) = fr {
        collect_failures(res?)?;
    }
    hr.0?;
    check_bench_host_load(ncpu)?;
    let mut bench = cargo_harness(root, "run", offline);
    bench.args(["--", "bench", "--runs", "7"]);
    if let Some(image) = &args.image {
        bench.args(["--image", image]);
    }
    if let Some(image) = &args.port_image {
        bench.args(["--port-image", image]);
    } else if args.waive_port_bench {
        bench.arg("--waive-port-bench");
    }
    timed("bench", timings, || run_harness(bench, "bench"))?;
    if args.with_soak {
        let mut soak = cargo_harness(root, "run", offline);
        soak.args(["--", "soak", "--hours", "24"]);
        timed("soak", timings, || run_harness(soak, "soak"))?;
    }
    Ok(())
}
type FuzzOut = Result<Vec<Result<(), String>>, String>;
fn run_fuzz_pool(root: &Path, dirs: FuzzDirs<'_>, offline: bool, jobs: usize) -> FuzzOut {
    let err = || "fuzz worker stopped".to_owned();
    thread::scope(|s| {
        let (coord, rx) = mpsc::channel();
        let (mut workers, mut inputs) = (Vec::with_capacity(jobs), Vec::with_capacity(jobs));
        for wid in 0..jobs {
            let (tx, w_rx) = mpsc::channel();
            let tx_c = coord.clone();
            inputs.push(tx);
            workers.push(s.spawn(move || {
                while let Ok((idx, tgt)) = w_rx.recv() {
                    let _ = tx_c.send((wid, idx, fuzz(root, tgt, dirs, offline)));
                }
            }));
        }
        drop(coord);
        let mut tasks = TARGETS.split('|').enumerate();
        for inp in &inputs {
            if let Some(item) = tasks.next() {
                inp.send(item).map_err(|_| err())?;
            }
        }
        let mut ordered = Vec::with_capacity(TARGET_COUNT);
        for _ in 0..TARGET_COUNT {
            let (wid, idx, res) = rx.recv().map_err(|_| err())?;
            ordered.push((idx, res));
            if let Some(item) = tasks.next()
                && let Some(inp) = inputs.get(wid)
            {
                inp.send(item).map_err(|_| err())?;
            }
        }
        drop(inputs);
        for w in workers {
            w.join().map_err(|_| "fuzz worker panicked".to_owned())?;
        }
        ordered.sort_by_key(|(idx, _)| *idx);
        Ok(ordered.into_iter().map(|(_, r)| r).collect())
    })
}
fn resolve_fuzz_jobs(env_val: Option<&str>, ncpu: usize) -> Result<usize, String> {
    let Some(v) = env_val.map(str::trim).filter(|v| !v.is_empty()) else {
        return Ok(ncpu.saturating_sub(2).clamp(4, 6));
    };
    let n: usize = v
        .parse()
        .map_err(|_| format!("invalid TR_FUZZ_JOBS `{v}`"))?;
    Ok(n.clamp(1, TARGET_COUNT))
}
fn fuzz_cmd(root: &Path, sub: &str, target_dir: &Path, offline: bool) -> Command {
    let mut cmd = Command::new("rustup");
    let args = ["run", NIGHTLY, "cargo", "fuzz", sub, "--target-dir"];
    cmd.current_dir(root).args(args).arg(target_dir);
    cmd.env("CARGO_TARGET_DIR", target_dir);
    if offline {
        cmd.env("CARGO_NET_OFFLINE", "true");
    }
    cmd
}
fn tail_lines(text: &str, n: usize) -> String {
    let tail: Vec<_> = text.lines().rev().take(n).collect();
    tail.into_iter().rev().collect::<Vec<_>>().join("\n")
}
fn fuzz_build(root: &Path, target_dir: &Path, offline: bool) -> Result<(), String> {
    let mut c = fuzz_cmd(root, "build", target_dir, offline);
    let out = c.output().map_err(|e| format!("fuzz build: {e}"))?;
    if !out.status.success() {
        let detail = tail_lines(&String::from_utf8_lossy(&out.stderr), 20);
        return Err(format!("fuzz build: {}\n{detail}", out.status));
    }
    Ok(())
}
fn fuzz(root: &Path, target: &str, dirs: FuzzDirs<'_>, offline: bool) -> Result<(), String> {
    let (target_dir, corpus_root, artifacts_root) = dirs;
    let (corpus_dir, artifact_dir) = (corpus_root.join(target), artifacts_root.join(target));
    fs::create_dir_all(&corpus_dir).map_err(|e| format!("{target}: corpus dir: {e}"))?;
    fs::create_dir_all(&artifact_dir).map_err(|e| format!("{target}: artifact dir: {e}"))?;
    let prefix = format!("-artifact_prefix={}/", artifact_dir.display());
    let mut cmd = fuzz_cmd(root, "run", target_dir, offline);
    cmd.arg(target).arg(&corpus_dir).arg("--");
    cmd.args(FUZZ_FLAGS.split('|')).arg(&prefix);
    let out = cmd.output().map_err(|e| format!("{target}: {e}"))?;
    let (st, stderr) = (out.status.to_string(), String::from_utf8_lossy(&out.stderr));
    let ad = artifact_dir.display();
    validate_result(target, out.status.success(), &st, &stderr)
        .map_err(|err| format!("{err}\nartifacts: {ad}"))?;
    println!("{target}: passed");
    Ok(())
}
fn check_bench_host_load(ncpu: usize) -> Result<(), String> {
    if env::var("TR_BENCH_ALLOW_BUSY").ok().as_deref() == Some("1") {
        return Ok(());
    }
    let max = match env::var("TR_BENCH_MAX_LOAD")
        .ok()
        .filter(|v| !v.trim().is_empty())
    {
        Some(v) => {
            let p = v
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|x| x.is_finite() && *x > 0.0);
            p.ok_or_else(|| format!("invalid TR_BENCH_MAX_LOAD `{v}`"))?
        }
        None => (ncpu as f64 * 0.5).max(2.0),
    };
    #[cfg(target_os = "macos")]
    let raw = {
        let mut c = Command::new("sysctl");
        c.args(["-n", "vm.loadavg"]);
        let o = c.output().map_err(|e| format!("sysctl: {e}"))?;
        if !o.status.success() {
            return Err(format!("bench preflight sysctl vm.loadavg: {}", o.status));
        }
        String::from_utf8_lossy(&o.stdout).into_owned()
    };
    #[cfg(not(target_os = "macos"))]
    let raw = fs::read_to_string("/proc/loadavg").map_err(|e| format!("/proc/loadavg: {e}"))?;
    let load1 = parse_load1(&raw).ok_or_else(|| format!("bad loadavg `{}`", raw.trim()))?;
    if load1 > max {
        return Err(format!(
            "bench preflight: 1m loadavg {load1:.2} > max {max:.2} (ncpu={ncpu}); \
             wait for a quieter host, raise TR_BENCH_MAX_LOAD, or set TR_BENCH_ALLOW_BUSY=1"
        ));
    }
    Ok(())
}
fn parse_load1(text: &str) -> Option<f64> {
    let s = text.trim().trim_start_matches('{');
    let tok = s.split_whitespace().next()?;
    tok.parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v >= 0.0)
}
pub(crate) fn validate_result(
    target: &str,
    ok: bool,
    st: &str,
    stderr: &str,
) -> Result<(), String> {
    if !ok {
        return Err(format!("{target}: {st}\n{}", tail_lines(stderr, 16)));
    }
    let s = stderr
        .lines()
        .rev()
        .find_map(|l| l.trim_start().strip_prefix("Done "));
    let summary = s.ok_or_else(|| format!("{target}: missing libFuzzer completion summary"))?;
    let mut f = summary.split_whitespace();
    let count = f.next().and_then(|c| c.parse::<u64>().ok());
    let valid = f.next() == Some("runs") && f.next() == Some("in") && f.next().is_some();
    let c = count.filter(|_| valid);
    let c = c.ok_or_else(|| format!("{target}: invalid libFuzzer completion summary"))?;
    (c >= MIN_RUNS)
        .then_some(())
        .ok_or_else(|| format!("{target}: completed {c} runs, expected at least {MIN_RUNS}"))
}
pub(crate) fn collect_failures(
    results: impl IntoIterator<Item = Result<(), String>>,
) -> Result<(), String> {
    let f: Vec<_> = results.into_iter().filter_map(Result::err).collect();
    f.is_empty().then_some(()).ok_or_else(|| f.join("\n"))
}
fn cargo_harness(root: &Path, sub: &str, offline: bool) -> Command {
    let mut cmd = Command::new("cargo");
    cmd.current_dir(root).args([sub, "--release"]);
    if offline {
        cmd.args(["--locked", "--offline"]);
    }
    cmd.args(["-p", "tr-harness"]);
    cmd
}
fn run_harness(mut cmd: Command, step: &str) -> Result<(), String> {
    let st = cmd.status().map_err(|e| format!("{step}: {e}"))?;
    st.success()
        .then_some(())
        .ok_or_else(|| format!("{step}: {st}"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn t3_load_and_jobs_parsing() -> Result<(), String> {
        assert_eq!(TARGETS.split('|').count(), TARGET_COUNT);
        assert!(parse_load1("{ 2.45 2.31 2.18 }\n") == Some(2.45));
        assert!(parse_load1("0.50 0.40 0.30 1/200 99\n") == Some(0.50));
        assert!(parse_load1("NaN").is_none() && parse_load1("-1.0").is_none());
        assert!(resolve_fuzz_jobs(None, 2)? == 4 && resolve_fuzz_jobs(None, 12)? == 6);
        assert!(resolve_fuzz_jobs(Some("0"), 12)? == 1 && resolve_fuzz_jobs(Some("99"), 12)? == 13);
        assert!(resolve_fuzz_jobs(Some("abc"), 8).is_err());
        Ok(())
    }
}
