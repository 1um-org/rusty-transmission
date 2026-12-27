use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::{join_workers, print_timings, rules_dag, rules_lines, rules_safety, timed};
#[path = "check_suites.rs"]
mod check_suites;
#[path = "check_t2.rs"]
mod check_t2;
pub(crate) use check_suites::{
    MIN_CODEC_SUITES, MIN_DAEMON_SUITES, MIN_ENGINE_SUITES, TestBin, check_suite_floor,
    check_t2_suites, count_test_results, discover_integration_suites, expected_targets,
    integration_test_cmd, run_test_bins, verify_exact_suites, verify_json_targets,
    verify_running_targets, verify_suite_totals,
};
#[cfg(test)]
pub(crate) use check_t2::{check_t2_image_platform, run_pkg_integration_tests, verify_inject_diff};

const SUITES: [(&str, &str, &str); 5] = [
    ("w2", "tr-engine", "--test disk_cross_open"),
    (
        "w3",
        "tr-engine",
        "--test tracker_local --test dht_local --test portmap_ssrf --test webseed_redirect",
    ),
    (
        "w4",
        "tr-engine",
        "--test peer_handshake_mse --test utp_loopback",
    ),
    (
        "w5",
        "tr-engine",
        "--test verify_resume --test shutdown_barrier --test privacy_profiles",
    ),
    (
        "w6",
        "transmission-daemon",
        "--test cli_flags --test entrypoint --test healthcheck --test rpc_compat --test rpc_security --test signals",
    ),
];

#[derive(Default)]
pub struct TierArgs {
    pub tier: &'static str,
    pub milestone: Option<String>,
    pub image: Option<String>,
    pub port_image: Option<String>,
    pub waive_port_bench: bool,
    pub with_soak: bool,
}

pub fn run_check(r: &Path) -> Result<(), String> {
    let errs: Vec<_> = [rules_lines::run(r), rules_dag::run(r), rules_safety::run(r)]
        .into_iter()
        .filter_map(Result::err)
        .collect();
    errs.is_empty().then_some(()).ok_or_else(|| errs.join("\n"))
}

pub fn run_t2(r: &Path, milestone: Option<&str>, off: bool) -> Result<(), String> {
    check_t2::run(r, milestone, off)
}

pub fn run_tier(r: &Path, args: TierArgs) -> Result<(), String> {
    let cfg = fs::read_to_string(r.join(".cargo/config.toml"));
    let off = r.join("Cargo.lock").exists() && cfg.is_ok_and(|s| s.contains("vendored-sources"));
    match args.tier {
        "t1" => run_t1(r, off),
        "t2" => run_t2(r, args.milestone.as_deref(), off),
        "t3" => crate::tier_t3::run_t3(r, &args, off),
        other => Err(format!("unknown tier `{other}`")),
    }
}

fn run_t1(r: &Path, off: bool) -> Result<(), String> {
    let (start, mut timings) = (Instant::now(), Vec::new());
    let res = run_t1_stages(r, off, &mut timings);
    print_timings("t1", start, &timings);
    res
}

fn run_t1_stages(
    r: &Path,
    off: bool,
    timings: &mut Vec<(&'static str, Duration)>,
) -> Result<(), String> {
    timed("fmt", timings, || sh(r, "fmt --all -- --check", false))?;
    timed("check", timings, || run_check(r))?;
    let has_lib = r.join("crates/tr-codec/src/lib.rs").exists() || r.join("src/lib.rs").exists();
    let tc = if has_lib {
        "test --workspace --lib --bins"
    } else {
        "test --workspace --bins"
    };
    if !r.join("xtask/src/audit.rs").is_file() {
        return Err("missing `xtask/src/audit.rs` for `xtask audit`".into());
    }
    if !r.join("crates/tr-codec/tests").is_dir() {
        return Err("missing `crates/tr-codec/tests`".into());
    }
    let codec_suites = check_suite_floor(r, "tr-codec", MIN_CODEC_SUITES)?;
    let (unit_bins, codec_bins, harness_exe) = timed("prebuild+audit", timings, || {
        std::thread::scope(|s| {
            let bw = s.spawn(|| check_t2::prebuild_t1(r, tc, &codec_suites, true, off));
            let aw = s.spawn(|| check_t2::run_t1_audit_fuzz(r, true, true));
            let built = bw
                .join()
                .unwrap_or_else(|_| Err("t1 prebuild panicked".into()));
            let aux = join_workers([aw], "t1-aux");
            let built = built?;
            aux?;
            Ok(built)
        })
    })?;
    let cl = "clippy --workspace --all-targets -- -D warnings";
    let h = harness_exe.as_deref();
    let codec_n = if codec_suites.is_empty() {
        0
    } else {
        codec_suites.len() as u64 + 1
    };
    timed("clippy+tests", timings, || {
        std::thread::scope(|s| {
            let w = [
                s.spawn(|| sh(r, cl, off)),
                s.spawn(|| run_test_bins(&unit_bins, false, 1, false)),
                s.spawn(|| check_t2::run_codec_and_inject(r, &codec_bins, codec_n, h)),
            ];
            join_workers(w, "t1")
        })
    })?;
    if let Some(exe) = &harness_exe {
        timed("difftest", timings, || {
            check_t2::run_exe(r, exe, &["difftest", "--all"])
        })?;
    }
    Ok(())
}

pub(crate) fn run_self(r: &Path, path: &str, cmd: &str) -> Result<(), String> {
    if !r.join(path).is_file() {
        return Err(format!("missing `{path}` for `xtask {cmd}`"));
    }
    let exe = std::env::current_exe().map_err(|e| format!("{e}"))?;
    let mut c = Command::new(exe);
    let st = c.current_dir(r).args(cmd.split_whitespace()).status();
    if !st.map_err(|e| format!("{e}"))?.success() {
        return Err(format!("xtask {cmd} failed"));
    }
    Ok(())
}

fn spawn(r: &Path, cmd: &str, off: bool) -> Result<Output, String> {
    let mut full: Vec<&str> = cmd.split_whitespace().collect();
    if off {
        let pos = full.iter().position(|t| *t == "--").unwrap_or(full.len());
        for f in ["--locked", "--offline"] {
            if !full.contains(&f) {
                full.insert(pos, f);
            }
        }
    }
    let mut c = Command::new("cargo");
    c.current_dir(r)
        .env("CARGO_TERM_COLOR", "never")
        .args(&full);
    c.output().map_err(|e| format!("{e}"))
}

fn sh(r: &Path, cmd: &str, off: bool) -> Result<(), String> {
    sh_checked(r, cmd, off, None)
}

pub(super) fn sh_tests(r: &Path, cmd: &str, off: bool, expected: &[String]) -> Result<(), String> {
    sh_checked(
        r,
        cmd,
        off,
        Some((true, expected.len() as u64, Some(expected))),
    )
}

fn sh_checked(
    r: &Path,
    cmd: &str,
    off: bool,
    chk: Option<(bool, u64, Option<&[String]>)>,
) -> Result<(), String> {
    let out = spawn(r, cmd, off)?;
    let (stdout, stderr) = (
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
    );
    print!("{stdout}");
    eprint!("{stderr}");
    if !out.status.success() {
        return Err(format!("cargo {cmd} failed"));
    }
    if let Some((each, min, targets)) = chk {
        let (suites, passed) = count_test_results(&stdout, each, targets.is_some())?;
        if let Some(exp) = targets {
            verify_running_targets(&stderr, exp)?;
            verify_exact_suites(suites, passed, exp.len() as u64)?;
        } else {
            verify_suite_totals(suites, passed, min)?;
        }
    }
    Ok(())
}

pub(super) fn print_json_errors(stdout: &str, stderr: &[u8]) {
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
