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
    sh(r, "fmt --all -- --check", false, false)?;
    run_check(r)?;
    if crate::check_dag::card_reached(r, card, "W0-B3")? {
        crate::check_dag::run(r, card)?;
    }
    let cl = "clippy --workspace --all-targets -- -D warnings";
    let tc = if r.join("crates/tr-codec/src/lib.rs").exists() || r.join("src/lib.rs").exists() {
        "test --workspace --lib --bins"
    } else {
        "test --workspace --bins"
    };
    let audit = crate::check_dag::card_reached(r, card, "W0-B4")?;
    let fuzz = crate::check_dag::card_reached(r, card, "W8-C1")?;
    std::thread::scope(|scope| {
        let checks = [
            scope.spawn(|| {
                if audit {
                    run_self(r, "xtask/src/audit.rs", "audit")?;
                }
                if fuzz {
                    sh(r, "check --manifest-path fuzz/Cargo.toml", true, false)?;
                    crate::audit::run_deny(
                        r,
                        &r.join("fuzz/deny.toml"),
                        Some(Path::new("fuzz/Cargo.toml")),
                    )?;
                }
                Ok(())
            }),
            scope.spawn(|| sh(r, cl, off, false)),
            scope.spawn(|| sh(r, tc, off, true)),
        ];
        let mut error = None;
        for check in checks {
            if let Err(err) = check
                .join()
                .unwrap_or_else(|_| Err("check worker panicked".into()))
            {
                error.get_or_insert(err);
            }
        }
        error.map_or(Ok(()), Err)
    })?;
    if crate::check_dag::card_reached(r, card, "W1-C1")? {
        if !r.join("crates/tr-codec/tests").is_dir() {
            return Err("missing `crates/tr-codec/tests`".into());
        }
        sh(r, "test -p tr-codec --tests", off, true)?;
    }
    if crate::check_dag::card_reached(r, card, "W7-B4")? {
        sh(r, "run -p tr-harness -- difftest --all", off, false)?;
        let failure = spawn(r, "run -p tr-harness -- rpc-diff --inject-diff", off)?;
        if failure.status.code() != Some(1) {
            return Err("rpc-diff --inject-diff must exit 1".into());
        }
    }
    Ok(())
}

pub(crate) fn run_t2(r: &Path, ms: Option<&str>, off: bool) -> Result<(), String> {
    let (all, mut ran) = (ms.is_none(), 0usize);
    if all {
        for spec in T2_SUITES.split('|') {
            let mut parts = spec.split(':');
            let _gate = parts.next();
            let pkg = parts.next().ok_or("bad T2_SUITES")?;
            let tests = parts.next().ok_or("bad T2_SUITES")?;
            check_t2_suites(r, pkg, tests)?;
        }
        std::thread::scope(|scope| {
            let workers = [
                scope.spawn(|| run_self(r, "xtask/src/tls_floor.rs", "tls-floor --build-oracle")),
                scope.spawn(|| sh(r, "test -p tr-engine --test disk_cross_open --test tracker_local --test dht_local --test portmap_ssrf --test webseed_redirect --test peer_handshake_mse --test utp_loopback --test verify_resume --test shutdown_barrier --test privacy_profiles", off, true)),
                scope.spawn(|| sh(r, "test -p transmission-daemon --test cli_flags --test entrypoint --test healthcheck --test rpc_compat --test rpc_security --test signals", off, true).and_then(|()| sh(r, "build -p tr-harness", off, false))),
                scope.spawn(|| run_self(r, "xtask/src/image.rs", "image").and_then(|()| run_self(r, "xtask/src/sbom.rs", "sbom --check"))),
            ];
            let mut error = None;
            for worker in workers {
                if let Err(err) = worker
                    .join()
                    .unwrap_or_else(|_| Err("t2 worker panicked".into()))
                {
                    error.get_or_insert(err);
                }
            }
            error.map_or(Ok(()), Err)
        })?;
        ran += 6;
        std::thread::scope(|scope| {
            let workers = [
                scope.spawn(|| {
                    sh(
                        r,
                        "run -p tr-harness -- rpc-diff --profiles both",
                        off,
                        false,
                    )
                }),
                scope.spawn(|| sh(r, "run -p tr-harness -- disk-compat", off, false)),
            ];
            let mut error = None;
            for worker in workers {
                if let Err(err) = worker
                    .join()
                    .unwrap_or_else(|_| Err("w7 worker panicked".into()))
                {
                    error.get_or_insert(err);
                }
            }
            error.map_or(Ok(()), Err)
        })?;
        sh(r, "run -p tr-harness -- privacy-netns", off, false)?;
        sh(r, "run -p tr-harness -- docker-smoke", off, false)?;
        sh(r, "run -p tr-harness -- swarm", off, false)?;
        ran += 5;
    } else if ms == Some("w0") {
        run_self(r, "xtask/src/tls_floor.rs", "tls-floor --build-oracle")?;
        ran += 1;
    } else if let Some(tag) = ms {
        for spec in T2_SUITES.split('|') {
            let mut p = spec.split(':');
            if let (Some(gate), Some(pkg), Some(ts)) = (p.next(), p.next(), p.next())
                && tag == gate
            {
                check_t2_suites(r, pkg, ts)?;
                sh(r, &format!("test -p {pkg} {ts}"), off, true)?;
                ran += 1;
            }
        }
    }
    if !all && ms == Some("w6") {
        run_self(r, "xtask/src/image.rs", "image")?;
        run_self(r, "xtask/src/sbom.rs", "sbom --check")?;
        ran += 2;
    }
    if !all && ms == Some("w7") {
        for cmd in [
            "rpc-diff --profiles both",
            "disk-compat",
            "swarm",
            "docker-smoke",
            "privacy-netns",
        ] {
            sh(r, &format!("run -p tr-harness -- {cmd}"), off, false)?;
            ran += 1;
        }
    }
    if ran == 0 {
        return Err(format!("tier t2 matched 0 gates (milestone={ms:?})"));
    }
    Ok(())
}

pub(crate) fn check_t2_suites(r: &Path, pkg: &str, ts: &str) -> Result<(), String> {
    let mut it = ts.split_whitespace();
    while let Some(tok) = it.next() {
        if tok == "--test" {
            let name = it.next().ok_or("bad T2_SUITES")?;
            let p = format!("crates/{pkg}/tests/{name}.rs");
            if !r.join(&p).is_file() {
                return Err(format!("missing `{p}`"));
            }
        }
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
