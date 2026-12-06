#![forbid(unsafe_code)]
#![allow(clippy::print_stdout, clippy::print_stderr)]

mod audit;
mod check;
mod check_dag;
#[cfg(test)]
mod check_tests;
mod image;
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

use serde_json::Value;

use check::TierArgs;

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
    if let Some(p) = env_dir.as_deref().and_then(|d| d.parent()) {
        return Ok(p.to_path_buf());
    }
    if let Some(p) = option_env!("CARGO_MANIFEST_DIR").and_then(|d| Path::new(d).parent()) {
        return Ok(p.to_path_buf());
    }
    std::env::current_dir().map_err(|e| format!("cwd: {e}"))
}

fn reject_extra(mut args: impl Iterator<Item = String>) -> Result<(), String> {
    args.next()
        .map_or(Ok(()), |x| Err(format!("unexpected `{x}`")))
}

fn parse_flag(args: impl Iterator<Item = String>, flag: &str) -> Result<bool, String> {
    let mut seen = false;
    for arg in args {
        if arg == flag && !seen {
            seen = true;
        } else {
            return Err(format!("unexpected `{arg}`"));
        }
    }
    Ok(seen)
}

fn parse_opt(mut args: impl Iterator<Item = String>, flag: &str) -> Result<Option<String>, String> {
    let Some(arg) = args.next() else {
        return Ok(None);
    };
    if arg != flag {
        return Err(format!("unexpected `{arg}`"));
    }
    let val = args.next().ok_or_else(|| format!("missing `{flag}`"))?;
    reject_extra(args)?;
    Ok(Some(val))
}

fn parse_tier(mut args: impl Iterator<Item = String>) -> Result<TierArgs, String> {
    let t = args
        .next()
        .ok_or_else(|| format!("missing tier\n{}", usage()))?;
    let tier = match t.as_str() {
        "t0" => "t0",
        "t1" => "t1",
        "t2" => "t2",
        "t3" => "t3",
        other => return Err(format!("invalid tier `{other}` (expected t0|t1|t2|t3)")),
    };
    let mut out = TierArgs {
        tier,
        card: None,
        milestone: None,
        image: None,
        port_image: None,
        waive_port_bench: false,
        with_soak: false,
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
                out.image = Some(
                    args.next()
                        .filter(|value| !value.is_empty() && !value.starts_with('-'))
                        .ok_or("--image requires a product image reference")?,
                );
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
    let parts: Vec<String> = timings
        .iter()
        .map(|(k, d)| format!("{k}={:.1}s", d.as_secs_f64()))
        .collect();
    println!(
        "xtask {tier} timings (wall={:.1}s): {}",
        start.elapsed().as_secs_f64(),
        parts.join(", ")
    );
}

pub(crate) fn cache_root() -> PathBuf {
    if let Some(dir) = std::env::var_os("TR_CACHE_DIR").filter(|v| !v.is_empty()) {
        return PathBuf::from(dir);
    }
    #[cfg(target_os = "macos")]
    if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(home).join("Library/Caches/rusty-transmission");
    }
    #[cfg(not(target_os = "macos"))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CACHE_HOME").filter(|v| !v.is_empty()) {
            return PathBuf::from(xdg).join("rusty-transmission");
        }
        if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
            return PathBuf::from(home).join(".cache/rusty-transmission");
        }
    }
    std::env::temp_dir().join("rusty-transmission")
}

pub(crate) fn join_workers<'a>(
    workers: impl IntoIterator<Item = std::thread::ScopedJoinHandle<'a, Result<(), String>>>,
    label: &str,
) -> Result<(), String> {
    let mut error = None;
    for worker in workers {
        match worker.join() {
            Ok(Ok(())) => {}
            Ok(Err(err)) => _ = error.get_or_insert(err),
            Err(_) => _ = error.get_or_insert_with(|| format!("{label} worker panicked")),
        }
    }
    error.map_or(Ok(()), Err)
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
        let dir = Path::new(mf.ok_or("manifest_path")?)
            .parent()
            .ok_or("manifest_path parent")?;
        out.push((PathBuf::from(exe), dir.to_path_buf()));
    }
    Ok(out)
}

pub(crate) fn print_json_errors(stdout: &str, stderr: &[u8]) {
    for line in stdout.lines() {
        if let Ok(v) = serde_json::from_str::<Value>(line)
            && v.get("reason").and_then(Value::as_str) == Some("compiler-message")
            && let Some(r) = v.pointer("/message/rendered").and_then(Value::as_str)
        {
            eprint!("{r}");
        }
    }
    eprint!("{}", String::from_utf8_lossy(stderr));
}

pub(crate) fn docker_build_stdin(
    root: &Path,
    plat: &str,
    tag: &str,
    df: &str,
) -> Result<(), String> {
    let err = |e: std::io::Error| format!("docker build {tag}: {e}");
    let mut cmd = Command::new("docker");
    cmd.current_dir(root)
        .args(["build", "--platform", plat, "-t", tag, "-"])
        .stdin(Stdio::piped())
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
