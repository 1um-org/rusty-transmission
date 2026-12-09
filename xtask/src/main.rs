#![forbid(unsafe_code)]
#![allow(clippy::print_stdout, clippy::print_stderr)]

mod audit;
mod check;
mod check_dag;
#[cfg(test)]
mod check_tests;
mod image;
mod image_debug;
mod lexer;
mod rules_dag;
mod rules_lines;
mod rules_safety;
#[cfg(test)]
mod rules_tests;
mod sbom;
mod tier_t3;
mod tls_floor;

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};

use check::TierArgs;
use serde_json::Value;

const VALID_MILESTONES: [&str; 7] = ["w0", "w2", "w3", "w4", "w5", "w6", "w7"];
fn main() -> ExitCode {
    if let Err(err) = dispatch() {
        eprintln!("xtask error: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
fn dispatch() -> Result<(), String> {
    let root = workspace_root()?;
    let mut args = std::env::args().skip(1);
    let cmd = args.next().ok_or_else(usage)?;
    match cmd.as_str() {
        "check" => reject_extra(args).and_then(|()| check::run_check(&root)),
        "tier" => check::run_tier(&root, parse_tier(args)?),
        "check-dag" => {
            parse_opt(args, "--through-card").and_then(|c| check_dag::run(&root, c.as_deref()))
        }
        "audit" => reject_extra(args).and_then(|()| audit::run(&root)),
        "tls-floor" => parse_flag(args, "--build-oracle").and_then(|b| tls_floor::run(&root, b)),
        "sbom" => sbom::run(&root, args),
        "image" => parse_opt(args, "--tag").and_then(|t| image::run(&root, t.as_deref())),
        "-h" | "--help" | "help" => {
            println!("{}", usage());
            Ok(())
        }
        other => Err(format!("unknown `{other}`\n{}", usage())),
    }
}
fn workspace_root() -> Result<PathBuf, String> {
    let env_dir = std::env::var_os("CARGO_MANIFEST_DIR").map(PathBuf::from);
    let p = env_dir
        .as_deref()
        .or_else(|| option_env!("CARGO_MANIFEST_DIR").map(Path::new));
    p.and_then(Path::parent).map(Path::to_path_buf).map_or_else(
        || std::env::current_dir().map_err(|e| format!("cwd: {e}")),
        Ok,
    )
}
fn reject_extra(mut args: impl Iterator<Item = String>) -> Result<(), String> {
    args.next()
        .map_or(Ok(()), |x| Err(format!("unexpected `{x}`")))
}
fn parse_flag(mut args: impl Iterator<Item = String>, flag: &str) -> Result<bool, String> {
    args.try_fold(false, |seen, arg| {
        (arg == flag && !seen)
            .then_some(true)
            .ok_or_else(|| format!("unexpected `{arg}`"))
    })
}
fn parse_opt(mut args: impl Iterator<Item = String>, flag: &str) -> Result<Option<String>, String> {
    let Some(arg) = args.next() else {
        return Ok(None);
    };
    if arg != flag {
        return Err(format!("unexpected `{arg}`"));
    }
    let val = args.next().ok_or_else(|| format!("missing `{flag}`"))?;
    reject_extra(args).map(|()| Some(val))
}
fn parse_tier(mut args: impl Iterator<Item = String>) -> Result<TierArgs, String> {
    let t = args
        .next()
        .ok_or_else(|| format!("missing tier\n{}", usage()))?;
    let tier = ["t0", "t1", "t2", "t3"]
        .into_iter()
        .find(|&x| x == t)
        .ok_or_else(|| format!("invalid tier `{t}` (expected t0|t1|t2|t3)"))?;
    let mut out = TierArgs {
        tier,
        ..TierArgs::default()
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--card" => out.card = Some(args.next().ok_or("missing --card")?),
            "--milestone" => {
                let m = args.next().ok_or("missing --milestone")?;
                if !VALID_MILESTONES.contains(&m.as_str()) {
                    return Err(format!("invalid milestone `{m}` (expected w0|w2..w7)"));
                }
                out.milestone = Some(m);
            }
            "--image" if tier == "t3" && out.image.is_none() => {
                let img = args.next().filter(|v| !v.is_empty() && !v.starts_with('-'));
                out.image = Some(img.ok_or("--image requires a product image reference")?);
            }
            "--port-image" => out.port_image = Some(args.next().ok_or("missing --port-image")?),
            "--waive-port-bench" => out.waive_port_bench = true,
            "--with-soak" if tier == "t3" && !out.with_soak => out.with_soak = true,
            other => return Err(format!("unknown tier flag `{other}`")),
        }
    }
    if out.port_image.is_some() && out.waive_port_bench {
        return Err("--port-image and --waive-port-bench are mutually exclusive".into());
    }
    Ok(out)
}
fn usage() -> String {
    "usage: cargo xtask <check|check-dag|audit|tls-floor|sbom|image|tier> [args]\n       cargo xtask tier t3 [--image REF] [--port-image REF | --waive-port-bench] [--with-soak]".into()
}
pub(crate) fn timed<T>(
    label: &'static str,
    timings: &mut Vec<(&'static str, Duration)>,
    f: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    let start = Instant::now();
    let res = f();
    timings.push((label, start.elapsed()));
    res
}
pub(crate) fn print_timings(tier: &str, start: Instant, timings: &[(&'static str, Duration)]) {
    if timings.is_empty() {
        return;
    }
    let parts: Vec<_> = timings
        .iter()
        .map(|(k, d)| format!("{k}={:.1}s", d.as_secs_f64()))
        .collect();
    let (wall, joined) = (start.elapsed().as_secs_f64(), parts.join(", "));
    println!("xtask {tier} timings (wall={wall:.1}s): {joined}");
}
pub(crate) fn cache_root() -> PathBuf {
    let env_p = |k| {
        std::env::var_os(k)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    if let Some(dir) = env_p("TR_CACHE_DIR") {
        return dir;
    }
    #[cfg(target_os = "macos")]
    if let Some(home) = env_p("HOME") {
        return home.join("Library/Caches/rusty-transmission");
    }
    #[cfg(not(target_os = "macos"))]
    if let Some(p) = env_p("XDG_CACHE_HOME").or_else(|| env_p("HOME").map(|h| h.join(".cache"))) {
        return p.join("rusty-transmission");
    }
    std::env::temp_dir().join("rusty-transmission")
}
pub(crate) fn join_workers<'a>(
    workers: impl IntoIterator<Item = std::thread::ScopedJoinHandle<'a, Result<(), String>>>,
    label: &str,
) -> Result<(), String> {
    let mut err = None;
    for w in workers {
        let res = w
            .join()
            .unwrap_or_else(|_| Err(format!("{label} worker panicked")));
        if let Err(e) = res {
            let _ = err.get_or_insert(e);
        }
    }
    err.map_or(Ok(()), Err)
}
pub(crate) struct TmpDir(pub(crate) PathBuf);
impl Drop for TmpDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
pub(crate) fn tmp_dir(prefix: &str) -> PathBuf {
    let ns = std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_nanos());
    std::env::temp_dir().join(format!("{prefix}-{}-{ns}", std::process::id()))
}
pub(crate) fn parse_cargo_artifacts(
    stdout: &str,
    test: bool,
    name: Option<&str>,
) -> Result<Vec<(PathBuf, PathBuf)>, String> {
    let mut out = Vec::new();
    for line in stdout.lines() {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if v.get("reason").and_then(Value::as_str) != Some("compiler-artifact")
            || v.pointer("/profile/test").and_then(Value::as_bool) != Some(test)
            || name.is_some_and(|n| v.pointer("/target/name").and_then(Value::as_str) != Some(n))
        {
            continue;
        }
        let exe = v.get("executable").and_then(Value::as_str);
        let Some(exe) = exe.filter(|s| !s.is_empty()) else {
            continue;
        };
        let mf = v.get("manifest_path").and_then(Value::as_str);
        let dir = Path::new(mf.ok_or("manifest_path")?).parent();
        let dir = dir.ok_or("manifest_path parent")?;
        out.push((PathBuf::from(exe), dir.to_path_buf()));
    }
    Ok(out)
}
pub(crate) fn docker_build_stdin(r: &Path, plat: &str, tag: &str, df: &str) -> Result<(), String> {
    let err = |e: std::io::Error| format!("docker build {tag}: {e}");
    let mut cmd = Command::new("docker");
    cmd.current_dir(r)
        .args(["build", "--platform", plat, "-t", tag, "-"]);
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(err)?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(df.as_bytes()).map_err(err)?;
    }
    let out = child.wait_with_output().map_err(err)?;
    if !out.status.success() {
        let e = String::from_utf8_lossy(&out.stderr);
        return Err(format!("docker build {tag}: {e}"));
    }
    Ok(())
}
pub(crate) fn read_host_load1() -> Result<f64, String> {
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
    let raw =
        std::fs::read_to_string("/proc/loadavg").map_err(|e| format!("/proc/loadavg: {e}"))?;
    parse_load1(&raw).ok_or_else(|| format!("bad loadavg `{}`", raw.trim()))
}
pub(crate) fn parse_load1(text: &str) -> Option<f64> {
    let s = text.trim().trim_start_matches('{');
    let tok = s.split_whitespace().next()?;
    tok.parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v >= 0.0)
}
pub(crate) fn check_load_with(
    (allow, ncpu, max, settle, poll): (bool, usize, f64, u64, u64),
    mut read: impl FnMut() -> Result<f64, String>,
    mut sleep: impl FnMut(u64),
    mut log: impl FnMut(&str),
) -> Result<(), String> {
    if allow {
        let m = format!("WARNING: TR_BENCH_ALLOW_BUSY=1 bypassing host load check (max={max:.2})");
        log(&m);
        return Ok(());
    }
    let mut waited = 0u64;
    loop {
        let load = read()?;
        if load <= max {
            if waited > 0 {
                log(&format!(
                    "bench preflight: load1 {load:.2} <= {max:.2} ({waited}s)"
                ));
            }
            return Ok(());
        }
        let rem = settle.saturating_sub(waited);
        if rem == 0 || poll == 0 {
            return Err(format!(
                "bench preflight: 1m loadavg {load:.2} > max {max:.2} (ncpu={ncpu}) after {waited}s settle; \
                 wait, raise TR_BENCH_MAX_LOAD/TR_BENCH_SETTLE_SECS, or set TR_BENCH_ALLOW_BUSY=1"
            ));
        }
        let step = poll.min(rem);
        let m = format!(
            "bench preflight: load1 {load:.2} > {max:.2}; wait {step}s ({waited}/{settle}s)"
        );
        log(&m);
        sleep(step);
        waited += step;
    }
}
