use std::ffi::OsStr;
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
    integration_test_cmd, reject_card_in_ci, run_test_bins, verify_exact_suites,
    verify_json_targets, verify_running_targets, verify_suite_totals,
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
    pub card: Option<String>,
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
    let ci = std::env::var_os("CI");
    run_tier_with_ci(r, args, ci.as_deref())
}

pub(crate) fn run_tier_with_ci(r: &Path, args: TierArgs, ci: Option<&OsStr>) -> Result<(), String> {
    reject_card_in_ci(ci, args.card.as_deref())?;
    let cfg = fs::read_to_string(r.join(".cargo/config.toml"));
    let off = r.join("Cargo.lock").exists() && cfg.is_ok_and(|s| s.contains("vendored-sources"));
    match args.tier {
        "t0" => run_t0(r, args.card.as_deref(), off),
        "t1" => run_t1(r, args.card.as_deref(), off),
        "t2" => run_t2(r, args.milestone.as_deref(), off),
        "t3" => crate::tier_t3::run_t3(r, &args, off),
        other => Err(format!("unknown tier `{other}`")),
    }
}

fn run_t0(r: &Path, card: Option<&str>, off: bool) -> Result<(), String> {
    let id = card.ok_or("tier t0 requires --card <ID>")?;
    let verify = lookup_verify_t0(r, id)?;
    sh(r, "fmt --all -- --check", false)?;
    let (mut sc, mut prev) = (String::new(), "");
    for tok in verify.split_whitespace() {
        if prev == "-p" && !sc.split_whitespace().any(|x| x == tok) {
            sc.push_str(&format!(" -p {tok}"));
        }
        prev = if prev == "-p" { "" } else { tok };
    }
    let scope = if sc.is_empty() {
        "--workspace"
    } else {
        sc.trim()
    };
    let cl = format!("clippy {scope} --all-targets -- -D warnings");
    sh(r, &cl, off)?;
    for seg in verify.split("&&") {
        let rest = seg.trim().strip_prefix("cargo ").ok_or("bad verify_t0")?;
        let mut toks: Vec<&str> = rest.split_whitespace().collect();
        if !off {
            toks.retain(|t| *t != "--offline" && *t != "--locked");
        }
        let uo = off && toks.first().copied() != Some("xtask");
        let is_test = toks.first().copied() == Some("test");
        let each = toks.iter().any(|&t| t == "--tests" || t == "--test");
        sh_checked(r, &toks.join(" "), uo, is_test.then_some((each, 1, None)))?;
    }
    run_check(r)?;
    crate::check_dag::run(r, Some(id))
}

fn run_t1(r: &Path, card: Option<&str>, off: bool) -> Result<(), String> {
    let (start, mut timings) = (Instant::now(), Vec::new());
    let res = run_t1_stages(r, card, off, &mut timings);
    print_timings("t1", start, &timings);
    res
}

fn run_t1_stages(
    r: &Path,
    card: Option<&str>,
    off: bool,
    timings: &mut Vec<(&'static str, Duration)>,
) -> Result<(), String> {
    let reached = |id| crate::check_dag::card_reached(r, card, id);
    timed("fmt", timings, || sh(r, "fmt --all -- --check", false))?;
    timed("check", timings, || run_check(r))?;
    if reached("W0-B3")? {
        timed("check-dag", timings, || crate::check_dag::run(r, card))?;
    }
    let has_lib = r.join("crates/tr-codec/src/lib.rs").exists() || r.join("src/lib.rs").exists();
    let tc = if has_lib {
        "test --workspace --lib --bins"
    } else {
        "test --workspace --bins"
    };
    let (audit, fuzz, codec, harness) = (
        reached("W0-B4")?,
        reached("W8-C1")?,
        reached("W1-C1")?,
        reached("W7-B4")?,
    );
    if audit && !r.join("xtask/src/audit.rs").is_file() {
        return Err("missing `xtask/src/audit.rs` for `xtask audit`".into());
    }
    if codec && !r.join("crates/tr-codec/tests").is_dir() {
        return Err("missing `crates/tr-codec/tests`".into());
    }
    let codec_suites = if codec {
        let min = if card.is_none() { MIN_CODEC_SUITES } else { 1 };
        check_suite_floor(r, "tr-codec", min)?
    } else {
        Vec::new()
    };
    let (unit_bins, codec_bins, harness_exe) = timed("prebuild+audit", timings, || {
        std::thread::scope(|s| {
            let bw = s.spawn(|| check_t2::prebuild_t1(r, tc, &codec_suites, harness, off));
            let aw = s.spawn(|| check_t2::run_t1_audit_fuzz(r, audit, fuzz));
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

fn lookup_verify_t0(r: &Path, id: &str) -> Result<String, String> {
    let p = r.join("rewrite-plan/05-waves/task-dag.json");
    let raw = fs::read_to_string(p).map_err(|e| format!("{e}"))?;
    let val: Value = serde_json::from_str(&raw).map_err(|e| format!("{e}"))?;
    for c in val.get("cards").and_then(Value::as_array).ok_or("cards")? {
        if c.get("id").and_then(Value::as_str) == Some(id)
            && let Some(cmd) = c.get("verify_t0").and_then(Value::as_str)
        {
            return Ok(cmd.to_owned());
        }
    }
    Err(format!("card `{id}` missing verify_t0"))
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
