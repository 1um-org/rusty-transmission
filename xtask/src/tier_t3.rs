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
type FuzzOut = Result<Vec<Result<(), String>>, String>;
type Timings = Vec<(&'static str, Duration)>;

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
    t: &mut Timings,
) -> Result<(), String> {
    if !args.with_soak {
        println!(
            "The 24-hour soak is opt-in. Run either command to include it:\n\
             cargo run --release --locked --offline -p tr-harness -- soak --hours 24\n\
             cargo xtask tier t3 --with-soak"
        );
    }
    let miss: Vec<_> = TARGETS
        .split('|')
        .map(|t| format!("fuzz/fuzz_targets/{t}.rs"))
        .filter(|p| !root.join(p).is_file())
        .collect();
    if !miss.is_empty() {
        return Err(format!("missing T3 property targets: {}", miss.join(", ")));
    }
    let ncpu = thread::available_parallelism().map_or(4, usize::from);
    let jobs = resolve_fuzz_jobs(env::var("TR_FUZZ_JOBS").ok().as_deref(), ncpu)?;
    let (c, pid) = (fuzz_cache_dir(), std::process::id());
    let (td, ar, cr) = (
        c.join("target"),
        c.join("artifacts"),
        c.join(format!("corpus-{pid}")),
    );
    let _ = fs::remove_dir_all(&cr);
    for d in [&td, &ar, &cr] {
        fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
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
    t.extend([("fuzz-build", fb.1), ("harness-release", hr.1)]);
    fb.0?;
    if let Some((res, d)) = fr {
        t.push(("fuzz-13x1M", d));
        collect_failures(res?)?;
    }
    hr.0?;
    check_bench_host_load(ncpu)?;
    let mut bench = cargo_harness(root, "run", offline);
    bench.args(["--", "bench", "--runs", "7"]);
    if let Some(img) = &args.image {
        bench.args(["--image", img]);
    }
    if let Some(img) = &args.port_image {
        bench.args(["--port-image", img]);
    } else if args.waive_port_bench {
        bench.arg("--waive-port-bench");
    }
    timed("bench", t, || run_harness(bench, "bench"))?;
    if args.with_soak {
        let mut soak = cargo_harness(root, "run", offline);
        soak.args(["--", "soak", "--hours", "24"]);
        timed("soak", t, || run_harness(soak, "soak"))?;
    }
    Ok(())
}
fn run_fuzz_pool(root: &Path, dirs: FuzzDirs<'_>, offline: bool, jobs: usize) -> FuzzOut {
    let err = || "fuzz worker stopped".to_owned();
    thread::scope(|s| {
        let (coord, rx) = mpsc::channel();
        let (mut workers, mut inputs) = (Vec::with_capacity(jobs), Vec::with_capacity(jobs));
        for wid in 0..jobs {
            let ((tx, w_rx), tx_c) = (mpsc::channel(), coord.clone());
            inputs.push(tx);
            workers.push(s.spawn(move || {
                while let Ok((i, t)) = w_rx.recv() {
                    let _ = tx_c.send((wid, i, fuzz(root, t, dirs, offline)));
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
        let mut ord = Vec::with_capacity(TARGET_COUNT);
        for _ in 0..TARGET_COUNT {
            let (wid, idx, res) = rx.recv().map_err(|_| err())?;
            ord.push((idx, res));
            if let (Some(item), Some(inp)) = (tasks.next(), inputs.get(wid)) {
                inp.send(item).map_err(|_| err())?;
            }
        }
        drop(inputs);
        for w in workers {
            w.join().map_err(|_| "fuzz worker panicked".to_owned())?;
        }
        ord.sort_by_key(|(idx, _)| *idx);
        Ok(ord.into_iter().map(|(_, r)| r).collect())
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
fn fuzz_cmd(root: &Path, sub: &str, td: &Path, offline: bool) -> Command {
    let mut cmd = Command::new("rustup");
    let args = ["run", NIGHTLY, "cargo", "fuzz", sub, "--target-dir"];
    cmd.current_dir(root).args(args).arg(td);
    cmd.env("CARGO_TARGET_DIR", td);
    if offline {
        cmd.env("CARGO_NET_OFFLINE", "true");
    }
    cmd
}
fn tail_lines(text: &str, n: usize) -> String {
    let mut t: Vec<_> = text.lines().rev().take(n).collect();
    t.reverse();
    t.join("\n")
}
fn fuzz_build(root: &Path, td: &Path, offline: bool) -> Result<(), String> {
    let mut c = fuzz_cmd(root, "build", td, offline);
    let out = c.output().map_err(|e| format!("fuzz build: {e}"))?;
    if !out.status.success() {
        let d = tail_lines(&String::from_utf8_lossy(&out.stderr), 20);
        return Err(format!("fuzz build: {}\n{d}", out.status));
    }
    Ok(())
}
fn fuzz(root: &Path, target: &str, dirs: FuzzDirs<'_>, off: bool) -> Result<(), String> {
    let (td, cr, ar) = dirs;
    let (cd, ad) = (cr.join(target), ar.join(target));
    fs::create_dir_all(&cd).map_err(|e| format!("{target}: corpus dir: {e}"))?;
    fs::create_dir_all(&ad).map_err(|e| format!("{target}: artifact dir: {e}"))?;
    let mut cmd = fuzz_cmd(root, "run", td, off);
    cmd.arg(target).arg(&cd).arg("--");
    cmd.args(FUZZ_FLAGS.split('|'));
    cmd.arg(format!("-artifact_prefix={}/", ad.display()));
    let out = cmd.output().map_err(|e| format!("{target}: {e}"))?;
    let (st, stderr) = (out.status.to_string(), String::from_utf8_lossy(&out.stderr));
    validate_result(target, out.status.success(), &st, &stderr)
        .map_err(|e| format!("{e}\nartifacts: {}", ad.display()))?;
    println!("{target}: passed");
    Ok(())
}
fn parse_bench_cfg(m: Option<&str>, s: Option<&str>, ncpu: usize) -> Result<(f64, u64), String> {
    let max = match m.map(str::trim).filter(|v| !v.is_empty()) {
        Some(v) => {
            let ok = v.parse::<f64>().ok().filter(|x| x.is_finite() && *x > 0.0);
            ok.ok_or_else(|| format!("invalid TR_BENCH_MAX_LOAD `{v}`"))?
        }
        None => (ncpu as f64 * 0.5).max(2.0),
    };
    let sec = match s.map(str::trim).filter(|v| !v.is_empty()) {
        Some(v) => v
            .parse::<u64>()
            .map_err(|_| format!("invalid TR_BENCH_SETTLE_SECS `{v}`"))?,
        None => 120,
    };
    Ok((max, sec))
}
fn check_bench_host_load(ncpu: usize) -> Result<(), String> {
    let ev = |k| env::var(k).ok();
    let (a, m) = (ev("TR_BENCH_ALLOW_BUSY"), ev("TR_BENCH_MAX_LOAD"));
    let s = ev("TR_BENCH_SETTLE_SECS");
    let (max, sec) = parse_bench_cfg(m.as_deref(), s.as_deref(), ncpu)?;
    let slp = |d| thread::sleep(Duration::from_secs(d));
    let cfg = (a.as_deref() == Some("1"), ncpu, max, sec, 5);
    crate::check_load_with(cfg, crate::read_host_load1, slp, |msg| eprintln!("{msg}"))
}
pub(crate) fn validate_result(target: &str, ok: bool, st: &str, err: &str) -> Result<(), String> {
    if !ok {
        return Err(format!("{target}: {st}\n{}", tail_lines(err, 16)));
    }
    let s = err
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
    use crate::{check_load_with, parse_load1};
    #[test]
    fn t3_load_settle_and_jobs_parsing() -> Result<(), String> {
        assert_eq!(TARGETS.split('|').count(), TARGET_COUNT);
        let (a, b) = (
            parse_load1("{ 2.45 2.31 2.18 }\n"),
            parse_load1("0.50 0.40 0.30 1/200 99\n"),
        );
        assert!(a == Some(2.45) && b == Some(0.50));
        assert!(parse_load1("NaN").is_none() && parse_load1("-1.0").is_none());
        assert!(resolve_fuzz_jobs(None, 2)? == 4 && resolve_fuzz_jobs(None, 12)? == 6);
        assert!(resolve_fuzz_jobs(Some("0"), 12)? == 1 && resolve_fuzz_jobs(Some("99"), 12)? == 13);
        assert!(resolve_fuzz_jobs(Some("abc"), 8).is_err());
        assert_eq!(parse_bench_cfg(None, None, 10)?, (5.0, 120));
        assert_eq!(parse_bench_cfg(Some("3.5"), Some("0"), 2)?, (3.5, 0));
        assert!(parse_bench_cfg(Some("0"), None, 8).is_err());
        assert!(parse_bench_cfg(None, Some("x"), 8).is_err());
        let probe = |cfg, r: &mut dyn FnMut() -> Result<f64, String>| {
            let (mut s, mut l) = (0u64, Vec::new());
            let res = check_load_with(cfg, r, |d| s += d, |m| l.push(m.to_owned()));
            (res, s, l)
        };
        let (r, s, l) = probe((false, 10, 5.0, 15, 5), &mut || Ok(1.2));
        assert!(r.is_ok() && s == 0 && l.is_empty());
        let mut seq = [6.2, 5.4, 4.7].into_iter();
        let mut nxt = || Ok(seq.next().unwrap_or(4.0));
        let (r, s, l) = probe((false, 10, 5.0, 15, 5), &mut nxt);
        assert!(r.is_ok() && s == 10 && l.join("").contains("4.70"));
        let (r, s, _) = probe((false, 10, 5.0, 10, 5), &mut || Ok(6.5));
        assert!(s == 10 && r.err().is_some_and(|e| e.contains("after 10s settle")));
        let (r, s, l) = probe((true, 10, 5.0, 120, 5), &mut || Err("no read".into()));
        assert!(r.is_ok() && s == 0 && l.join("").contains("WARNING: TR_BENCH_ALLOW_BUSY=1"));
        Ok(())
    }
}
