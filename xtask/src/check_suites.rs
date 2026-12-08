use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::{fs, io::ErrorKind, process::Command};

use serde_json::Value;

pub(crate) type TestBin = (PathBuf, PathBuf);
pub(crate) const MIN_CODEC_SUITES: u64 = 11;
pub(crate) const MIN_ENGINE_SUITES: u64 = 30;
pub(crate) const MIN_DAEMON_SUITES: u64 = 14;

pub(crate) fn reject_card_in_ci(ci: Option<&OsStr>, card: Option<&str>) -> Result<(), String> {
    let off = |v: &OsStr| {
        v.is_empty()
            || v.to_str()
                .is_some_and(|s| s == "0" || s.eq_ignore_ascii_case("false"))
    };
    (card.is_none() || ci.is_none_or(off))
        .then_some(())
        .ok_or_else(|| "--card is forbidden when CI is set".into())
}
pub(crate) fn discover_integration_suites(r: &Path, pkg: &str) -> Result<Vec<String>, String> {
    let dir = r.join(format!("crates/{pkg}/tests"));
    let entries = match fs::read_dir(&dir) {
        Ok(e) => e,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("{}: {e}", dir.display())),
    };
    let mut suites = Vec::new();
    for entry in entries {
        let p = entry.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        let stem = if p.is_file() && p.extension().is_some_and(|s| s == "rs") {
            p.file_stem()
        } else if p.is_dir() && p.join("main.rs").is_file() {
            p.file_name()
        } else {
            continue;
        };
        let name = stem
            .and_then(OsStr::to_str)
            .filter(|s| !s.is_empty() && !s.chars().any(char::is_whitespace))
            .ok_or_else(|| format!("invalid integration test name: {}", p.display()))?;
        suites.push(name.to_owned());
    }
    suites.sort();
    if let Some([a, _]) = suites.windows(2).find(|w| matches!(w, [a, b] if a == b)) {
        return Err(format!("{pkg}: duplicate integration suite `{a}`"));
    }
    Ok(suites)
}

pub(crate) fn check_suite_floor(r: &Path, pkg: &str, min: u64) -> Result<Vec<String>, String> {
    let suites = discover_integration_suites(r, pkg)?;
    let n = suites.len() as u64;
    (n >= min)
        .then_some(suites)
        .ok_or_else(|| format!("{pkg}: found {n} integration test suites, expected >= {min}"))
}
pub(crate) fn integration_test_cmd(pkg: &str, suites: &[String]) -> Result<String, String> {
    if suites.is_empty() {
        return Err(format!("{pkg}: 0 integration test suites discovered"));
    }
    let init = format!("test -p {pkg} --lib");
    Ok(suites.iter().fold(init, |c, s| format!("{c} --test {s}")))
}
pub(crate) fn expected_targets(with_lib: bool, suites: &[String]) -> Vec<String> {
    let mut out: Vec<_> = suites.iter().map(|s| format!("test:{s}")).collect();
    out.extend(with_lib.then(|| "lib".to_owned()));
    out.sort();
    out
}
pub(crate) fn check_t2_suites(r: &Path, pkg: &str, tests: &str) -> Result<Vec<String>, String> {
    let (mut it, mut out) = (tests.split_whitespace(), Vec::new());
    while let Some(tok) = it.next() {
        if tok == "--test" {
            let n = it.next().ok_or("bad T2 suites")?;
            let (f, d) = (
                format!("crates/{pkg}/tests/{n}.rs"),
                format!("crates/{pkg}/tests/{n}/main.rs"),
            );
            if !r.join(&f).is_file() && !r.join(d).is_file() {
                return Err(format!("missing `{f}`"));
            }
            out.push(n.to_owned());
        }
    }
    Ok(out)
}

pub(crate) fn count_test_results(stdout: &str, each_nonzero: bool) -> Result<(u64, u64), String> {
    let (mut suites, mut passed) = (0u64, 0u64);
    for l in stdout.lines() {
        let Some(rest) = l.trim_start().strip_prefix("test result:") else {
            continue;
        };
        suites += 1;
        let t: Vec<&str> = rest.split_whitespace().take(11).collect();
        let Some([st, p, "passed;", f, "failed;", ig, "ignored;"]) = t.get(..7) else {
            return Err(format!("bad test result: {rest}"));
        };
        let n = p
            .parse::<u64>()
            .map_err(|_| format!("bad test result: {rest}"))?;
        let flt = t.get(10) == Some(&"filtered") && t.get(9) != Some(&"0");
        if *st != "ok." || *f != "0" || *ig != "0" || flt {
            return Err(format!("test fail/ignore: {rest}"));
        }
        if each_nonzero && n == 0 {
            return Err(format!("0 tests passed in suite #{suites}: {rest}"));
        }
        passed += n;
    }
    Ok((suites, passed))
}

pub(crate) fn verify_suite_totals(suites: u64, passed: u64, min_suites: u64) -> Result<(), String> {
    let floor = min_suites.max(1);
    if suites == 0 || passed == 0 {
        return Err(format!("0 tests passed ({suites}/{passed})"));
    }
    (suites >= floor)
        .then_some(())
        .ok_or_else(|| format!("ran {suites} test suites, expected at least {floor}"))
}
pub(crate) fn verify_exact_suites(suites: u64, passed: u64, expected: u64) -> Result<(), String> {
    verify_suite_totals(suites, passed, expected)?;
    (suites == expected)
        .then_some(())
        .ok_or_else(|| format!("ran {suites} test suites, expected exactly {expected}"))
}
pub(crate) fn verify_target_set(mut actual: Vec<String>, exp: &[String]) -> Result<(), String> {
    let mut want = exp.to_vec();
    actual.sort();
    want.sort();
    (actual == want)
        .then_some(())
        .ok_or_else(|| format!("suite target mismatch: got {actual:?}, expected {want:?}"))
}

pub(crate) fn verify_running_targets(stderr: &str, expected: &[String]) -> Result<(), String> {
    let parse = |l: &str| {
        let r = l.trim_start().strip_prefix("Running ")?;
        let (h, _) = r.strip_suffix(')')?.split_once(" (")?;
        let n = h.replace('\\', "/");
        if n == "unittests src/lib.rs" {
            return Some("lib".into());
        }
        let stem = n
            .strip_prefix("tests/")
            .and_then(|x| x.strip_suffix("/main.rs").or_else(|| x.strip_suffix(".rs")))
            .filter(|s| !s.contains('/'));
        Some(stem.map(|s| format!("test:{s}")).unwrap_or_else(|| n))
    };
    verify_target_set(stderr.lines().filter_map(parse).collect(), expected)
}
pub(crate) fn verify_json_targets(stdout: &str, expected: &[String]) -> Result<(), String> {
    let parse = |l: &str| {
        let v: Value = serde_json::from_str(l).ok()?;
        let s = |p| v.pointer(p).and_then(Value::as_str);
        let ok = s("/reason") == Some("compiler-artifact")
            && v.pointer("/profile/test").and_then(Value::as_bool) == Some(true)
            && s("/executable").is_some_and(|e| !e.is_empty());
        ok.then(|| match (s("/target/kind/0"), s("/target/name")) {
            (Some("lib"), _) => "lib".into(),
            (Some("test"), Some(n)) => format!("test:{n}"),
            (k, n) => format!("{}:{}", k.unwrap_or(""), n.unwrap_or("")),
        })
    };
    verify_target_set(stdout.lines().filter_map(parse).collect(), expected)
}

pub(crate) fn run_test_bins(b: &[TestBin], each: bool, exp: u64, ex: bool) -> Result<(), String> {
    let (mut suites, mut passed) = (0u64, 0u64);
    for (exe, dir) in b {
        let mut cmd = Command::new(exe);
        let out = cmd.current_dir(dir).env("CARGO_MANIFEST_DIR", dir).output();
        let out = out.map_err(|e| format!("{}: {e}", exe.display()))?;
        let stdout = String::from_utf8_lossy(&out.stdout);
        print!("{stdout}");
        eprint!("{}", String::from_utf8_lossy(&out.stderr));
        if !out.status.success() {
            return Err(format!("test binary {} failed", exe.display()));
        }
        let (s, p) = count_test_results(&stdout, each)?;
        if each && (s == 0 || (ex && s != 1)) {
            return Err(format!("test binary {} ran {s} suites", exe.display()));
        }
        (suites, passed) = (suites + s, passed + p);
    }
    match ex {
        true => verify_exact_suites(suites, passed, exp),
        false => verify_suite_totals(suites, passed, exp),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{TmpDir, tmp_dir};
    fn wr(root: &Path, rel: &str, body: &str) -> Result<(), String> {
        let p = root.join(rel);
        if let Some(par) = p.parent() {
            fs::create_dir_all(par).map_err(|e| format!("{e}"))?;
        }
        fs::write(p, body).map_err(|e| format!("{e}"))
    }
    #[test]
    fn ci_card_rejection_and_suite_discovery() -> Result<(), String> {
        let ci = |v: &str| reject_card_in_ci(Some(OsStr::new(v)), Some("W0-A1")).is_ok();
        assert!(ci("") && ci("0") && ci("false") && ci("FALSE"));
        assert!(!ci("1") && !ci("true") && !ci("yes"));
        reject_card_in_ci(None, Some("W0-A1"))?;
        reject_card_in_ci(Some(OsStr::new("true")), None)?;
        let tmp = TmpDir(tmp_dir("xtask-suites"));
        let r = &tmp.0;
        wr(r, "crates/tr-engine/tests", "not-a-dir")?;
        assert!(discover_integration_suites(r, "tr-engine").is_err());
        fs::remove_file(r.join("crates/tr-engine/tests")).map_err(|e| format!("{e}"))?;
        for rel in ["sub/mod.rs", "z.rs", "a.rs", "nested/main.rs"] {
            wr(r, &format!("crates/tr-engine/tests/{rel}"), "")?;
        }
        let found = check_suite_floor(r, "tr-engine", 3)?;
        assert_eq!(found, vec!["a", "nested", "z"]);
        assert!(check_suite_floor(r, "tr-engine", 4).is_err());
        let exp = "test -p tr-engine --lib --test a --test nested --test z";
        assert_eq!(integration_test_cmd("tr-engine", &found)?, exp);
        assert!(integration_test_cmd("tr-engine", &[]).is_err());
        let got = check_t2_suites(r, "tr-engine", "--test a --test nested")?;
        assert_eq!(got, vec!["a", "nested"]);
        wr(r, "crates/tr-engine/tests/a/main.rs", "")?;
        assert!(discover_integration_suites(r, "tr-engine").is_err());
        let ws = Path::new(env!("CARGO_MANIFEST_DIR")).parent().ok_or("ws")?;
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
        Ok(())
    }
    #[test]
    fn per_suite_nonzero_exact_and_targets() -> Result<(), String> {
        let out = "test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured\n\
                   test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured\n";
        assert_eq!(count_test_results(out, false)?, (2, 3));
        assert!(count_test_results(out, true).is_err());
        for bad in [
            "test result: FAILED. 3 passed; 0 failed; 0 ignored; 0 measured\n",
            "test result: ok. 3 wrong; 0 failed; 0 ignored; 0 measured\n",
            "test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out\n",
        ] {
            assert!(count_test_results(bad, true).is_err(), "{bad}");
        }
        verify_suite_totals(11, 50, 11)?;
        assert!(verify_suite_totals(10, 50, 11).is_err() && verify_suite_totals(0, 0, 1).is_err());
        verify_exact_suites(15, 156, 15)?;
        for (s, p, e) in [(14, 60, 15), (16, 160, 15), (1, 5, 0), (0, 0, 0)] {
            assert!(verify_exact_suites(s, p, e).is_err());
        }
        let exp = expected_targets(true, &["a".into(), "nested".into()]);
        let r_ok = "     Running unittests src/lib.rs (/l)\nRunning tests/a.rs (/a)\nRunning tests/nested/main.rs (/n)\n";
        verify_running_targets(r_ok, &exp)?;
        let r_dup =
            "Running unittests src/lib.rs (/l)\nRunning tests/a.rs (/a)\nRunning tests/a.rs (/a)\n";
        assert!(verify_running_targets(r_dup, &exp).is_err());
        assert!(verify_running_targets("Running unittests src/main.rs (/m)\n", &exp).is_err());
        let pre = r#"{"reason":"compiler-artifact","profile":{"test":true},"executable":"/x","target":{"kind":["#;
        let j = |k, n| format!(r#"{pre}"{k}"],"name":"{n}"}}}}"#);
        let (jl, ja, jn) = (j("lib", "p"), j("test", "a"), j("test", "nested"));
        verify_json_targets(&format!("{jl}\n{ja}\n{jn}"), &exp)?;
        assert!(verify_json_targets(&format!("{jl}\n{ja}\n{ja}"), &exp).is_err());
        let tmp = TmpDir(tmp_dir("xtask-suites-bin"));
        let (r, ok_t) = (&tmp.0, "#![forbid(unsafe_code)]\n#[test]\nfn t() {}\n");
        let ws = "[workspace]\nresolver = \"2\"\nmembers = [\"crates/d\"]\n";
        let pk = "[package]\nname = \"d\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";
        let bn = "#![forbid(unsafe_code)]\nfn main() {}\n";
        wr(r, "Cargo.toml", ws)?;
        wr(r, "crates/d/Cargo.toml", pk)?;
        wr(r, "crates/d/src/main.rs", bn)?;
        for p in ["src/lib.rs", "tests/a.rs", "tests/nested/main.rs"] {
            wr(r, &format!("crates/d/{p}"), ok_t)?;
        }
        let suites = discover_integration_suites(r, "d")?;
        let run = || crate::check::run_pkg_integration_tests(r, "d", &suites, false);
        run()?;
        wr(r, "crates/d/src/lib.rs", "#![forbid(unsafe_code)]\n")?;
        assert!(run().is_err());
        wr(r, "crates/d/src/lib.rs", ok_t)?;
        wr(r, "crates/d/tests/a.rs", "#![forbid(unsafe_code)]\n")?;
        assert!(run().is_err());
        Ok(())
    }
}
