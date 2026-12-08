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
            let f = format!("crates/{pkg}/tests/{n}.rs");
            let d = format!("crates/{pkg}/tests/{n}/main.rs");
            if !r.join(&f).is_file() && !r.join(d).is_file() {
                return Err(format!("missing `{f}`"));
            }
            out.push(n.to_owned());
        }
    }
    Ok(out)
}

pub(crate) fn count_test_results(
    out: &str,
    each: bool,
    no_flt: bool,
) -> Result<(u64, u64), String> {
    let (mut suites, mut passed) = (0u64, 0u64);
    for l in out.lines() {
        let Some(rest) = l.trim_start().strip_prefix("test result:") else {
            continue;
        };
        suites += 1;
        let t: Vec<&str> = rest.split_whitespace().collect();
        let bad = || format!("bad test result: {rest}");
        let [st, p, l1, f, l2, ig, l3, m, l4, flt, l5, end, tail @ ..] = t.as_slice() else {
            return Err(bad());
        };
        let labels = (*l1, *l2, *l3, *l4, *l5)
            == ("passed;", "failed;", "ignored;", "measured;", "filtered");
        let dur = |s: &str| {
            s.bytes().all(|b| b.is_ascii_digit() || b == b'.') && s.parse::<f64>().is_ok()
        };
        let tail_ok = match (*end, tail) {
            ("out", []) => true,
            ("out;", ["finished", "in", d]) => d.strip_suffix('s').is_some_and(dur),
            _ => false,
        };
        let u = |x: &str| {
            (!x.starts_with('+'))
                .then(|| x.parse::<u64>().ok())
                .flatten()
                .ok_or_else(bad)
        };
        if !labels || !tail_ok {
            return Err(bad());
        }
        let (n, f, ig, _, flt) = (u(p)?, u(f)?, u(ig)?, u(m)?, u(flt)?);
        if *st != "ok." || f != 0 || ig != 0 || (no_flt && flt != 0) {
            return Err(format!("test fail/ignore: {rest}"));
        }
        if each && n == 0 {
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
fn pkg_from_id(id: &str) -> &str {
    if let Some((n, _)) = id.split_once(' ') {
        return n;
    }
    id.split_once('#').map_or(id, |(b, f)| {
        f.split_once('@')
            .map_or_else(|| b.rsplit('/').next().unwrap_or(b), |(n, _)| n)
    })
}
pub(crate) fn verify_json_targets(stdout: &str, pkg: &str, exp: &[String]) -> Result<(), String> {
    let lib_crate = pkg.replace('-', "_");
    let parse = |l: &str| {
        let v: Value = serde_json::from_str(l).ok()?;
        let s = |p| v.pointer(p).and_then(Value::as_str);
        let ok = s("/reason") == Some("compiler-artifact")
            && v.pointer("/profile/test").and_then(Value::as_bool) == Some(true)
            && s("/executable").is_some_and(|e| !e.is_empty());
        ok.then(|| {
            let pid = s("/package_id").map(pkg_from_id).unwrap_or("");
            let tgt = match (s("/target/kind/0"), s("/target/name")) {
                (Some("lib"), Some(n)) if n == lib_crate => "lib".into(),
                (Some("test"), Some(n)) => format!("test:{n}"),
                (k, n) => format!("{}:{}", k.unwrap_or(""), n.unwrap_or("")),
            };
            format!("{pid}:{tgt}")
        })
    };
    let want: Vec<String> = exp.iter().map(|t| format!("{pkg}:{t}")).collect();
    verify_target_set(stdout.lines().filter_map(parse).collect(), &want)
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
        let (s, p) = count_test_results(&stdout, each, true)?;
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
    #[test]
    fn per_suite_nonzero_exact_and_targets() -> Result<(), String> {
        let (p, ctr) = ("test result:", count_test_results);
        let out = format!(
            "{p} ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n\
             {p} ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s\n"
        );
        assert_eq!(ctr(&out, false, true)?, (2, 3));
        assert!(ctr(&out, true, true).is_err());
        let flt = format!("{p} ok. 3 passed; 0 failed; 0 ignored; 0 measured; 50 filtered out\n");
        assert!(ctr(&flt, false, false)? == (1, 3) && ctr(&flt, true, false)? == (1, 3));
        assert!(ctr(&flt, false, true).is_err() && ctr(&flt, true, true).is_err());
        for bad in [
            "FAILED. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out",
            "ok. 3 wrong; 0 failed; 0 ignored; 0 measured; 0 filtered out",
            "ok. 1 passed; 0 failed; 0 ignored; 2 filtered out",
            "ok. 1 passed; 0 failed; 0 ignored;",
            "ok. 3 passed; 0 failed; 0 ignored; 0 measured",
            "ok. 3 passed; 0 failed; 0 ignored; x measured; 0 filtered out",
            "ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; bad",
            "ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in .s",
        ] {
            let line = format!("{p} {bad}\n");
            assert!(
                ctr(&line, false, false).is_err() && ctr(&line, true, true).is_err(),
                "{bad}"
            );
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
        for bad_r in [
            "Running unittests src/lib.rs (/l)\nRunning tests/a.rs (/a)\nRunning tests/a.rs (/a)\n",
            "Running unittests src/main.rs (/m)\n",
            "\x1b[1mRunning\x1b[0m tests/a.rs (/a)\n",
        ] {
            assert!(verify_running_targets(bad_r, &exp).is_err());
        }
        let pre = r#"{"reason":"compiler-artifact","profile":{"test":true},"executable":"/x","#;
        let j = |id, k, n| {
            format!(r#"{pre}"package_id":"{id}","target":{{"kind":["{k}"],"name":"{n}"}}}}"#)
        };
        let id = "path+file:///ws/crates/tr-codec#0.1.0";
        let eng = "path+file:///ws/crates/tr-engine#0.1.0";
        let jl = j(id, "lib", "tr_codec");
        let (ja, jn) = (j(id, "test", "a"), j(id, "test", "nested"));
        verify_json_targets(&format!("{jl}\n{ja}\n{jn}"), "tr-codec", &exp)?;
        let a1 = j("path+file:///x#tr-codec@0.1.0", "lib", "tr_codec");
        let a2 = j("tr-codec 0.1.0 (path+file:///x)", "test", "a");
        verify_json_targets(&format!("{a1}\n{a2}\n{jn}"), "tr-codec", &exp)?;
        let no_pid = format!(r#"{pre}"target":{{"kind":["lib"],"name":"tr_codec"}}}}"#);
        for bad_j in [
            format!("{jl}\n{ja}\n{ja}"),
            format!("{}\n{ja}\n{jn}", j(eng, "lib", "tr_engine")),
            format!("{}\n{ja}\n{jn}", j(id, "lib", "other_lib")),
            format!("{jl}\n{}\n{jn}", j(eng, "test", "a")),
            format!("{no_pid}\n{ja}\n{jn}"),
        ] {
            assert!(verify_json_targets(&bad_j, "tr-codec", &exp).is_err());
        }
        Ok(())
    }
}
