use std::{ffi::OsStr, fs, path::Path, process::Command};

use serde_json::Value;

use crate::TmpDir;
use crate::check::{
    MIN_CODEC_SUITES, MIN_DAEMON_SUITES, MIN_ENGINE_SUITES, TierArgs, check_suite_floor,
    check_t2_image_platform, check_t2_suites, discover_integration_suites, integration_test_cmd,
    reject_card_in_ci, run_check, run_pkg_integration_tests, run_self, run_t2, run_tier_with_ci,
    verify_inject_diff,
};
use crate::check_dag::{card_reached, run as run_dag};

const MINI_TOML: &str = "[package]\nname = \"mini\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";
const XT_TOML: &str = "[package]\nname = \"mini-xtask\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";
const LIB_IG: &str = "#![forbid(unsafe_code)]\n\n#[test]\n#[ignore]\nfn ig() {}\n";
const LIB_OK: &str = "#![forbid(unsafe_code)]\n\n#[test]\nfn ok() {}\n";
const DAG_REL: &str = "rewrite-plan/05-waves/task-dag.json";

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
fn vals<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}
fn targs(tier: &'static str, card: Option<&str>, milestone: Option<&str>) -> TierArgs {
    TierArgs {
        tier,
        card: card.map(str::to_owned),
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
fn rt(r: &Path, args: TierArgs) -> Result<(), String> {
    run_tier_with_ci(r, args, None)
}

#[test]
fn tier_t0_nonzero_test_enforcement_and_errors() -> Result<(), String> {
    let tmp = mk_tmp("t0")?;
    let r = &tmp.0;
    err_has(rt(r, targs("t0", None, None)), "--card")?;
    let ci = Some(OsStr::new("true"));
    err_has(
        run_tier_with_ci(r, targs("t1", Some("W0-A1"), None), ci),
        "--card",
    )?;
    err_has(rt(r, targs("t9", None, None)), "unknown tier")?;
    wr(r, "Cargo.toml", MINI_TOML)?;
    let dag = r#"{"cards":[{"id":"W0-A1","verify_t0":"cargo test -p mini"},{"id":"W0-A2","verify_t0":"cargo test -p mini ok"}]}"#;
    wr(r, DAG_REL, dag)?;
    err_has(rt(r, targs("t0", Some("NOPE"), None)), "NOPE")?;

    let t0 = |c| rt(r, targs("t0", Some(c), None));
    wr(r, "src/lib.rs", "#![forbid(unsafe_code)]\n")?;
    err_has(t0("W0-A1"), "0 tests passed")?;
    wr(r, "src/lib.rs", LIB_IG)?;
    err_has(t0("W0-A1"), "test fail/ignore")?;
    let ok2 = format!("{LIB_OK}#[test]\nfn other() {{}}\n");
    wr(r, "src/lib.rs", &ok2)?;
    for c in ["W0-A1", "W0-A2"] {
        let err = t0(c).err().ok_or("expected run_check failure")?;
        assert!(!err.contains("0 tests passed") && !err.contains("test fail/ignore"));
        assert!(err.contains("missing xtask/Cargo.toml"));
    }
    Ok(())
}

#[test]
fn check_dag_progressive_and_strict_rules() -> Result<(), String> {
    let root = ws_root()?;
    run_dag(root, Some("W0-B5"))?;
    run_dag(root, Some("W9-C1"))?;
    run_dag(root, None)?;
    err_has(run_dag(root, Some("BAD")), "unknown card")?;

    let tmp = mk_tmp("dag")?;
    let r = &tmp.0;
    let raw = fs::read_to_string(root.join(DAG_REL)).map_err(|e| format!("{e}"))?;
    wr(r, DAG_REL, &raw)?;
    let mut dag: Value = serde_json::from_str(&raw).map_err(|e| format!("{e}"))?;
    for card in dag.get("cards").and_then(Value::as_array).ok_or("cards")? {
        for rs in vals(card, "owns_rs") {
            if let Some(p) = rs.get("path").and_then(Value::as_str) {
                wr(r, p, "")?;
            }
        }
        for nr in vals(card, "owns_non_rust") {
            if let Some(p) = nr.as_str() {
                wr(r, p, "")?;
            }
        }
    }

    run_dag(r, Some("W8-B4"))?;
    run_dag(r, Some("W8-C1"))?;
    run_dag(r, None)?;

    wr(r, "crates/extra.rs", "")?;
    run_dag(r, Some("W8-B4"))?;
    err_has(run_dag(r, Some("W8-C1")), "rule 5")?;
    err_has(run_dag(r, None), "rule 5")?;
    fs::remove_file(r.join("crates/extra.rs")).map_err(|e| format!("{e}"))?;

    fs::remove_file(r.join("xtask/src/lexer.rs")).map_err(|e| format!("{e}"))?;
    err_has(run_dag(r, Some("W0-B1")), "rule 4")?;
    assert!(run_dag(r, Some("W8-C1")).is_err());
    err_has(run_dag(r, None), "rule 5")?;
    wr(r, "xtask/src/lexer.rs", "")?;

    let mut bad_tot = dag.clone();
    bad_tot
        .get_mut("totals")
        .and_then(Value::as_object_mut)
        .ok_or("totals")?
        .insert("cards".into(), Value::from(999));
    wr(r, DAG_REL, &bad_tot.to_string())?;
    err_has(run_dag(r, Some("W0-A1")), "rule 3")?;
    let cards = dag
        .get_mut("cards")
        .and_then(Value::as_array_mut)
        .ok_or("cards")?;
    let w0a1 = cards
        .iter_mut()
        .find(|c| c.get("id").and_then(Value::as_str) == Some("W0-A1"))
        .and_then(Value::as_object_mut)
        .ok_or("W0-A1")?;
    w0a1.insert(
        "depends_on".into(),
        Value::Array(vec![Value::from("W0-B1")]),
    );
    wr(r, DAG_REL, &dag.to_string())?;
    err_has(run_dag(r, Some("W0-A1")), "rule 1: cycle")?;
    Ok(())
}

#[test]
fn card_gating_t1_and_t2_milestones() -> Result<(), String> {
    let root = ws_root()?;
    let cr = |a, b| card_reached(root, a, b);
    assert!(cr(Some("W0-C1"), "W0-A1")? && cr(Some("W0-C1"), "W0-C1")? && cr(None, "W8-C1")?);
    assert!(!cr(Some("W0-C1"), "W1-A1")? && !cr(Some("W0-C1"), "W8-C1")?);
    assert!(cr(Some("BAD"), "W0-A1").is_err() && cr(Some("W0-C1"), "BAD").is_err());
    let tmp = mk_tmp("gate")?;
    let r = &tmp.0;
    err_has(rt(r, targs("t2", None, Some("w1"))), "matched 0 gates")?;
    err_has(rt(r, targs("t2", None, Some("w0"))), "tls_floor.rs")?;
    for ms in ["w2", "w3", "w4", "w5", "w6"] {
        err_has(rt(r, targs("t2", None, Some(ms))), "missing `crates/")?;
    }
    let raw = fs::read_to_string(root.join(DAG_REL)).map_err(|e| format!("{e}"))?;
    let mg = MINI_TOML.replace("\"mini\"", "\"mini-gating\"");
    wr(r, "Cargo.toml", &mg)?;
    wr(r, "xtask/Cargo.toml", XT_TOML)?;
    wr(r, "src/lib.rs", LIB_OK)?;
    wr(r, "rewrite-plan/a.md", "ok\n")?;
    wr(r, DAG_REL, &raw)?;
    let git = |args: &[&str]| -> Result<(), String> {
        let st = Command::new("git").arg("-C").arg(r).args(args).status();
        st.map_err(|e| format!("{e}"))?
            .success()
            .then_some(())
            .ok_or_else(|| format!("git {args:?}"))
    };
    git(&["init", "-q"])?;
    for f in "Cargo.toml xtask/Cargo.toml src/lib.rs rewrite-plan/a.md".split_whitespace() {
        git(&["add", f])?;
    }
    run_check(r)?;
    rt(r, targs("t1", Some("W0-B2"), None))?;
    err_has(rt(r, targs("t1", Some("W0-C1"), None)), "rule 4")?;
    Ok(())
}

#[test]
fn fail_closed_gates_and_card_gating() -> Result<(), String> {
    let ci = |v: &str| reject_card_in_ci(Some(OsStr::new(v)), Some("W0-A1")).is_ok();
    assert!(ci("") && ci("0") && ci("false") && ci("FALSE"));
    assert!(!ci("1") && !ci("true") && !ci("yes"));
    reject_card_in_ci(None, Some("W0-A1"))?;
    reject_card_in_ci(Some(OsStr::new("true")), None)?;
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
    assert!(
        card_reached(ws, Some("W0-B3"), "W0-B3")? && !card_reached(ws, Some("W0-B3"), "W0-B4")?
    );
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
