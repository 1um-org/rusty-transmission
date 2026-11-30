use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;

use crate::{rules_dag, rules_lines, rules_safety};

const T2_SUITES: &str = "w2:tr-engine:--test disk_cross_open|\
    w3:tr-engine:--test tracker_local --test dht_local --test portmap_ssrf --test webseed_redirect|\
    w4:tr-engine:--test peer_handshake_mse --test utp_loopback|\
    w5:tr-engine:--test verify_resume --test shutdown_barrier --test privacy_profiles|\
    w6:transmission-daemon:--test cli_flags --test entrypoint --test healthcheck \
    --test rpc_compat --test rpc_security --test signals";

pub struct TierArgs {
    pub tier: &'static str,
    pub card: Option<String>,
    pub milestone: Option<String>,
    pub port_image: Option<String>,
    pub waive_port_bench: bool,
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

pub fn run_tier(r: &Path, args: TierArgs) -> Result<(), String> {
    let cfg = fs::read_to_string(r.join(".cargo/config.toml"));
    let off = r.join("Cargo.lock").exists() && cfg.is_ok_and(|s| s.contains("vendored-sources"));
    match args.tier {
        "t0" => run_t0(r, args.card.as_deref(), off),
        "t1" => run_t1(r, args.card.as_deref(), off),
        "t2" => run_t2(r, args.milestone.as_deref(), off),
        "t3" => run_t3(r, &args, off),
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
    let dag = format!("check-dag --through-card {id}");
    self_if(r, "xtask/src/check_dag.rs", &dag).map(|_| ())
}

fn run_t1(r: &Path, card: Option<&str>, off: bool) -> Result<(), String> {
    sh(r, "fmt --all -- --check", false, false)?;
    run_check(r)?;
    let d = card.map_or("check-dag".into(), |i| {
        format!("check-dag --through-card {i}")
    });
    self_if(r, "xtask/src/check_dag.rs", &d)?;
    self_if(r, "xtask/src/audit.rs", "audit")?;
    let cl = "clippy --workspace --all-targets -- -D warnings";
    sh(r, cl, off, false)?;
    sh(r, "test --workspace --lib --bins", off, true)?;
    if r.join("crates/tr-codec/tests").exists() {
        sh(r, "test -p tr-codec --tests", off, true)?;
    }
    Ok(())
}

fn run_t2(r: &Path, ms: Option<&str>, off: bool) -> Result<(), String> {
    let (all, mut ran) = (ms.is_none(), 0usize);
    if all || ms == Some("w0") {
        let w0 = "tls-floor --build-oracle";
        ran += usize::from(self_if(r, "xtask/src/tls_floor.rs", w0)?);
    }
    for spec in T2_SUITES.split('|') {
        let mut p = spec.split(':');
        if let (Some(tag), Some(pkg), Some(ts)) = (p.next(), p.next(), p.next())
            && let Some(first) = ts.split_whitespace().nth(1)
            && (all || ms == Some(tag))
            && r.join(format!("crates/{pkg}/tests/{first}.rs")).exists()
        {
            sh(r, &format!("test -p {pkg} {ts}"), off, true)?;
            ran += 1;
        }
    }
    if all || ms == Some("w6") {
        ran += usize::from(self_if(r, "xtask/src/image.rs", "image")?);
        ran += usize::from(self_if(r, "xtask/src/sbom.rs", "sbom --check")?);
    }
    if ran == 0 {
        return Err(format!("tier t2 matched 0 gates (milestone={ms:?})"));
    }
    Ok(())
}

fn run_t3(_r: &Path, args: &TierArgs, _off: bool) -> Result<(), String> {
    let _ = (&args.port_image, args.waive_port_bench);
    Err("tier t3 is scheduled for card W8-B1".to_owned())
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

fn self_if(r: &Path, path: &str, cmd: &str) -> Result<bool, String> {
    if !r.join(path).exists() {
        return Ok(false);
    }
    let exe = std::env::current_exe().map_err(|e| format!("{e}"))?;
    let mut c = Command::new(exe);
    let st = c.current_dir(r).args(cmd.split_whitespace()).status();
    if !st.map_err(|e| format!("{e}"))?.success() {
        return Err(format!("xtask {cmd} failed"));
    }
    Ok(true)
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
        if suites == 0 || passed == 0 {
            return Err(format!("0 tests passed ({suites}/{passed})"));
        }
    }
    Ok(())
}
