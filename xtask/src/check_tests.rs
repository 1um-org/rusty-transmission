use std::{fs, path::Path};

use crate::TmpDir;
use crate::check::{
    MIN_CODEC_SUITES, MIN_DAEMON_SUITES, MIN_ENGINE_SUITES, TierArgs, check_suite_floor,
    check_t2_image_platform, check_t2_suites, discover_integration_suites, integration_test_cmd,
    run_pkg_integration_tests, run_self, run_t2, run_tier, verify_inject_diff,
};

const LIB_OK: &str = "#![forbid(unsafe_code)]\n\n#[test]\nfn ok() {}\n";

fn mk_tmp(tag: &str) -> Result<TmpDir, String> {
    let dir = crate::temp_root::unique_temp_root(&format!("xtask_chk_{tag}"));
    fs::create_dir_all(&dir).map_err(|e| format!("{e}"))?;
    Ok(TmpDir(dir))
}
fn wr(root: &Path, rel: &str, body: &str) -> Result<(), String> {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{e}"))?;
    }
    fs::write(path, body).map_err(|e| format!("{e}"))
}
fn ws_root() -> Result<&'static Path, String> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or_else(|| "missing workspace root".to_owned())
}
fn targs(tier: &'static str, milestone: Option<&str>) -> TierArgs {
    TierArgs {
        tier,
        milestone: milestone.map(str::to_owned),
        ..TierArgs::default()
    }
}
fn err_has<T>(res: Result<T, String>, needle: &str) -> Result<(), String> {
    let err = res.err().ok_or_else(|| format!("expected `{needle}`"))?;
    err.contains(needle)
        .then_some(())
        .ok_or_else(|| format!("expected `{needle}` in `{err}`"))
}

#[test]
fn t2_milestones_and_unknown_tier() -> Result<(), String> {
    let tmp = mk_tmp("gate")?;
    let r = &tmp.0;
    err_has(run_tier(r, targs("t0", None)), "unknown tier")?;
    err_has(run_tier(r, targs("t9", None)), "unknown tier")?;
    err_has(run_tier(r, targs("t2", Some("w1"))), "matched 0 gates")?;
    err_has(run_tier(r, targs("t2", Some("w0"))), "tls_floor.rs")?;
    for ms in ["w2", "w3", "w4", "w5", "w6"] {
        err_has(run_tier(r, targs("t2", Some(ms))), "missing `crates/")?;
    }
    Ok(())
}

#[test]
fn fail_closed_gates() -> Result<(), String> {
    let tmp = mk_tmp("inline")?;
    let r = &tmp.0;
    err_has(run_self(r, "xtask/src/audit.rs", "audit"), "audit.rs")?;
    err_has(run_t2(r, Some("w0"), false), "tls_floor.rs")?;
    assert!(discover_integration_suites(r, "tr-engine")?.is_empty());
    wr(r, "crates/tr-engine/tests", "not-a-dir")?;
    assert!(discover_integration_suites(r, "tr-engine").is_err());
    fs::remove_file(r.join("crates/tr-engine/tests")).map_err(|e| format!("{e}"))?;
    wr(r, "crates/tr-engine/tests/sub/mod.rs", "")?;
    assert!(discover_integration_suites(r, "tr-engine")?.is_empty());
    for rel in ["z.rs", "a.rs", "nested/main.rs"] {
        wr(r, &format!("crates/tr-engine/tests/{rel}"), "")?;
    }
    let found = check_suite_floor(r, "tr-engine", 3)?;
    assert_eq!(found, vec!["a", "nested", "z"]);
    assert!(check_suite_floor(r, "tr-engine", 4).is_err());
    assert_eq!(
        integration_test_cmd("tr-engine", &found)?,
        "test -p tr-engine --lib --test a --test nested --test z"
    );
    assert!(integration_test_cmd("tr-engine", &[]).is_err());
    err_has(check_t2_suites(r, "tr-engine", "--test a --test b"), "b.rs")?;
    assert_eq!(
        check_t2_suites(r, "tr-engine", "--test a --test nested")?,
        vec!["a", "nested"]
    );
    wr(r, "crates/tr-engine/tests/a/main.rs", "")?;
    assert!(discover_integration_suites(r, "tr-engine").is_err());
    let ws = ws_root()?;
    for (pkg, floor) in [
        ("tr-codec", MIN_CODEC_SUITES),
        ("tr-engine", MIN_ENGINE_SUITES),
        ("transmission-daemon", MIN_DAEMON_SUITES),
    ] {
        let suites = check_suite_floor(ws, pkg, floor)?;
        assert!(suites.windows(2).all(|w| matches!(w, [a, b] if a < b)));
        let c = integration_test_cmd(pkg, &suites)?;
        assert!(!c.contains("--tests") && c.contains(&format!("test -p {pkg} --lib --test ")));
    }
    let _ = discover_integration_suites(ws, "tr-harness")?;
    use std::env::VarError;
    let p = check_t2_image_platform;
    p(Err(VarError::NotPresent))?;
    p(Ok(String::new()))?;
    p(Ok(" linux/amd64 ".into()))?;
    err_has(p(Ok("linux/arm64".into())), "linux/amd64")?;
    err_has(p(Ok("linux/386".into())), "linux/amd64")?;
    err_has(p(Err(VarError::NotUnicode("x".into()))), "non-UTF-8")?;
    let ok = "RPC difference gate: 1 differing requests, stale rules []\nadd/1: /body/result/fixture(1 vs 2)\n";
    verify_inject_diff(Some(1), ok)?;
    let bad = "RPC difference gate: 1 differing requests\n/x";
    for (c, s, n) in [
        (Some(0), ok, "unexpected inject-diff"),
        (None, ok, "unexpected inject-diff"),
        (Some(1), "unknown rpc-diff option", "unknown rpc-diff"),
        (Some(1), bad, "unexpected"),
    ] {
        err_has(verify_inject_diff(c, s), n)?;
    }
    Ok(())
}

#[test]
fn pkg_integration_tests_require_nonzero_lib_and_suites() -> Result<(), String> {
    let tmp = mk_tmp("suites-bin")?;
    let r = &tmp.0;
    let ws = "[workspace]\nresolver = \"2\"\nmembers = [\"crates/d\"]\n";
    let pk = "[package]\nname = \"d\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";
    wr(r, "Cargo.toml", ws)?;
    wr(r, "crates/d/Cargo.toml", pk)?;
    wr(
        r,
        "crates/d/src/main.rs",
        "#![forbid(unsafe_code)]\nfn main() {}\n",
    )?;
    for p in ["src/lib.rs", "tests/a.rs", "tests/nested/main.rs"] {
        wr(r, &format!("crates/d/{p}"), LIB_OK)?;
    }
    let suites = discover_integration_suites(r, "d")?;
    let run = || run_pkg_integration_tests(r, "d", &suites, false);
    run()?;
    wr(r, "crates/d/src/lib.rs", "#![forbid(unsafe_code)]\n")?;
    assert!(run().is_err());
    wr(r, "crates/d/src/lib.rs", LIB_OK)?;
    wr(r, "crates/d/tests/a.rs", "#![forbid(unsafe_code)]\n")?;
    assert!(run().is_err());
    Ok(())
}
