use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::{join_workers, print_timings, rules_dag, rules_lines, rules_safety, timed};
#[path = "check_t2.rs"]
mod check_t2;
#[cfg(test)]
pub(crate) use check_t2::{check_t2_image_platform, verify_inject_diff};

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
    let mut errs = Vec::new();
    if let Err(e) = rules_lines::run(r) {
        errs.push(e);
    }
    if let Err(e) = rules_dag::run(r) {
        errs.push(e);
    }
    if let Err(e) = rules_safety::run(r) {
        errs.push(e);
    }
    if errs.is_empty() {
        Ok(())
    } else {
        Err(errs.join("\n"))
    }
}

pub fn run_t2(r: &Path, milestone: Option<&str>, off: bool) -> Result<(), String> {
    check_t2::run(r, milestone, off)
}

pub(crate) fn check_t2_suites(r: &Path, pkg: &str, tests: &str) -> Result<(), String> {
    let mut it = tests.split_whitespace();
    while let Some(tok) = it.next() {
        if tok == "--test" {
            let name = it.next().ok_or("bad T2 suites")?;
            let path = format!("crates/{pkg}/tests/{name}.rs");
            if !r.join(&path).is_file() {
                return Err(format!("missing `{path}`"));
            }
        }
    }
    Ok(())
}

pub(crate) fn has_integration_tests(r: &Path, pkg: &str) -> bool {
    let Ok(entries) = fs::read_dir(r.join(format!("crates/{pkg}/tests"))) else {
        return false;
    };
    entries.flatten().any(|e| {
        let p = e.path();
        p.is_file() && p.extension().is_some_and(|s| s == "rs")
    })
}

pub fn run_tier(r: &Path, args: TierArgs) -> Result<(), String> {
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
    sh(r, "fmt --all -- --check", false, false)?;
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
    sh(r, &cl, off, false)?;
    for seg in verify.split("&&") {
        let rest = seg.trim().strip_prefix("cargo ").ok_or("bad verify_t0")?;
        let mut toks: Vec<&str> = rest.split_whitespace().collect();
        if !off {
            toks.retain(|t| *t != "--offline" && *t != "--locked");
        }
        let uo = off && toks.first().copied() != Some("xtask");
        sh(
            r,
            &toks.join(" "),
            uo,
            toks.first().copied() == Some("test"),
        )?;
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
    timed("fmt", timings, || {
        sh(r, "fmt --all -- --check", false, false)
    })?;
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
    let (unit_bins, codec_bins, harness_exe) = timed("prebuild+audit", timings, || {
        std::thread::scope(|s| {
            let bw = s.spawn(|| check_t2::prebuild_t1(r, tc, codec, harness, off));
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
    timed("clippy+tests", timings, || {
        std::thread::scope(|s| {
            let w = [
                s.spawn(|| sh(r, cl, off, false)),
                s.spawn(|| check_t2::run_test_bins(&unit_bins)),
                s.spawn(|| check_t2::run_codec_and_inject(r, codec, &codec_bins, h)),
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
    c.current_dir(r).args(&full);
    c.output().map_err(|e| format!("{e}"))
}

fn sh(r: &Path, cmd: &str, off: bool, chk: bool) -> Result<(), String> {
    let out = spawn(r, cmd, off)?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    print!("{stdout}");
    eprint!("{}", String::from_utf8_lossy(&out.stderr));
    if !out.status.success() {
        return Err(format!("cargo {cmd} failed"));
    }
    if chk {
        let (suites, passed) = count_test_results(&stdout)?;
        if suites == 0 || passed == 0 {
            return Err(format!("0 tests passed ({suites}/{passed})"));
        }
    }
    Ok(())
}

fn count_test_results(stdout: &str) -> Result<(u64, u64), String> {
    let (mut suites, mut passed) = (0u64, 0u64);
    for l in stdout.lines() {
        if let Some(rest) = l.trim_start().strip_prefix("test result:") {
            suites += 1;
            let mut it = rest.split_whitespace().skip(1);
            passed += it.next().and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
            if it.nth(1) != Some("0") || it.nth(1) != Some("0") {
                return Err(format!("test fail/ignore: {rest}"));
            }
        }
    }
    Ok((suites, passed))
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
