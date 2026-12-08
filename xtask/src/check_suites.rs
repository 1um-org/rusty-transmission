use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

pub(crate) type TestBin = (PathBuf, PathBuf);

pub(crate) const MIN_CODEC_SUITES: u64 = 11;
pub(crate) const MIN_ENGINE_SUITES: u64 = 30;
pub(crate) const MIN_DAEMON_SUITES: u64 = 14;

pub(crate) fn reject_card_in_ci(ci: Option<&OsStr>, card: Option<&str>) -> Result<(), String> {
    let in_ci = ci.is_some_and(|v| {
        !v.is_empty()
            && !v
                .to_str()
                .is_some_and(|s| s == "0" || s.eq_ignore_ascii_case("false"))
    });
    if in_ci && card.is_some() {
        return Err("--card is forbidden when CI is set".into());
    }
    Ok(())
}

pub(crate) fn discover_integration_suites(r: &Path, pkg: &str) -> Result<Vec<String>, String> {
    let dir = r.join(format!("crates/{pkg}/tests"));
    let entries = match fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("{}: {e}", dir.display())),
    };
    let mut suites = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let p = entry.path();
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
    for pair in suites.windows(2) {
        if let [a, b] = pair
            && a == b
        {
            return Err(format!("{pkg}: duplicate integration suite `{a}`"));
        }
    }
    Ok(suites)
}

pub(crate) fn check_suite_floor(r: &Path, pkg: &str, min: u64) -> Result<Vec<String>, String> {
    let suites = discover_integration_suites(r, pkg)?;
    let found = suites.len() as u64;
    if found < min {
        return Err(format!(
            "{pkg}: found {found} integration test suites, expected at least {min}"
        ));
    }
    Ok(suites)
}

pub(crate) fn integration_test_cmd(pkg: &str, suites: &[String]) -> Result<String, String> {
    if suites.is_empty() {
        return Err(format!("{pkg}: 0 integration test suites discovered"));
    }
    let mut cmd = format!("test -p {pkg}");
    for stem in suites {
        cmd.push_str(" --test ");
        cmd.push_str(stem);
    }
    Ok(cmd)
}

pub(crate) fn check_t2_suites(r: &Path, pkg: &str, tests: &str) -> Result<u64, String> {
    let mut it = tests.split_whitespace();
    let mut count = 0u64;
    while let Some(tok) = it.next() {
        if tok == "--test" {
            let name = it.next().ok_or("bad T2 suites")?;
            let path = format!("crates/{pkg}/tests/{name}.rs");
            let dir_main = r.join(format!("crates/{pkg}/tests/{name}/main.rs"));
            if !r.join(&path).is_file() && !dir_main.is_file() {
                return Err(format!("missing `{path}`"));
            }
            count += 1;
        }
    }
    Ok(count)
}

pub(crate) fn count_test_results(stdout: &str, each_nonzero: bool) -> Result<(u64, u64), String> {
    let (mut suites, mut passed) = (0u64, 0u64);
    for l in stdout.lines() {
        if let Some(rest) = l.trim_start().strip_prefix("test result:") {
            suites += 1;
            let mut it = rest.split_whitespace().skip(1);
            let suite_passed = it
                .next()
                .and_then(|x| x.parse::<u64>().ok())
                .ok_or_else(|| format!("bad test result: {rest}"))?;
            if it.nth(1) != Some("0") || it.nth(1) != Some("0") {
                return Err(format!("test fail/ignore: {rest}"));
            }
            if each_nonzero && suite_passed == 0 {
                return Err(format!("0 tests passed in suite #{suites}: {rest}"));
            }
            passed += suite_passed;
        }
    }
    Ok((suites, passed))
}

pub(crate) fn verify_suite_totals(suites: u64, passed: u64, min_suites: u64) -> Result<(), String> {
    let floor = min_suites.max(1);
    if suites == 0 || passed == 0 {
        return Err(format!("0 tests passed ({suites}/{passed})"));
    }
    if suites < floor {
        return Err(format!(
            "ran {suites} test suites, expected at least {floor}"
        ));
    }
    Ok(())
}

pub(crate) fn verify_exact_suites(suites: u64, passed: u64, expected: u64) -> Result<(), String> {
    verify_suite_totals(suites, passed, expected)?;
    if suites != expected {
        return Err(format!(
            "ran {suites} integration suites, expected exactly {expected}"
        ));
    }
    Ok(())
}

pub(crate) fn run_test_bins(
    bins: &[TestBin],
    each_nonzero: bool,
    expected_suites: u64,
    exact: bool,
) -> Result<(), String> {
    let (mut suites, mut passed) = (0u64, 0u64);
    for (exe, dir) in bins {
        let out = Command::new(exe)
            .current_dir(dir)
            .env("CARGO_MANIFEST_DIR", dir)
            .output()
            .map_err(|e| format!("{}: {e}", exe.display()))?;
        let stdout = String::from_utf8_lossy(&out.stdout);
        print!("{stdout}");
        eprint!("{}", String::from_utf8_lossy(&out.stderr));
        if !out.status.success() {
            return Err(format!("test binary {} failed", exe.display()));
        }
        let (s, p) = count_test_results(&stdout, each_nonzero)?;
        if each_nonzero && s == 0 {
            return Err(format!("test binary {} ran 0 suites", exe.display()));
        }
        (suites, passed) = (suites + s, passed + p);
    }
    if exact {
        verify_exact_suites(suites, passed, expected_suites)
    } else {
        verify_suite_totals(suites, passed, expected_suites)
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
        for v in ["", "0", "false", "FALSE"] {
            reject_card_in_ci(Some(OsStr::new(v)), Some("W0-A1"))?;
        }
        reject_card_in_ci(None, Some("W0-A1"))?;
        reject_card_in_ci(Some(OsStr::new("true")), None)?;
        for v in ["1", "true", "yes"] {
            let err = reject_card_in_ci(Some(OsStr::new(v)), Some("W0-A1"))
                .err()
                .ok_or("expected CI --card err")?;
            assert!(err.contains("--card") && err.contains("CI"));
        }

        let tmp = TmpDir(tmp_dir("xtask-suites"));
        let r = &tmp.0;
        assert!(discover_integration_suites(r, "tr-engine")?.is_empty());
        wr(r, "crates/tr-engine/tests", "not-a-dir")?;
        assert!(discover_integration_suites(r, "tr-engine").is_err());
        fs::remove_file(r.join("crates/tr-engine/tests")).map_err(|e| format!("{e}"))?;

        wr(r, "crates/tr-engine/tests/sub/mod.rs", "")?;
        assert!(discover_integration_suites(r, "tr-engine")?.is_empty());
        wr(r, "crates/tr-engine/tests/z.rs", "")?;
        wr(r, "crates/tr-engine/tests/a.rs", "")?;
        wr(r, "crates/tr-engine/tests/nested/main.rs", "")?;
        let found = check_suite_floor(r, "tr-engine", 3)?;
        assert_eq!(found, vec!["a", "nested", "z"]);
        assert!(check_suite_floor(r, "tr-engine", 4).is_err());
        assert_eq!(
            integration_test_cmd("tr-engine", &found)?,
            "test -p tr-engine --test a --test nested --test z"
        );
        assert!(integration_test_cmd("tr-engine", &[]).is_err());
        assert_eq!(
            check_t2_suites(r, "tr-engine", "--test a --test nested")?,
            2
        );
        wr(r, "crates/tr-engine/tests/a/main.rs", "")?;
        assert!(discover_integration_suites(r, "tr-engine").is_err());

        let ws = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .ok_or("workspace root")?;
        for (pkg, floor, min_actual) in [
            ("tr-codec", MIN_CODEC_SUITES, 12usize),
            ("tr-engine", MIN_ENGINE_SUITES, 31usize),
            ("transmission-daemon", MIN_DAEMON_SUITES, 14usize),
        ] {
            let suites = check_suite_floor(ws, pkg, floor)?;
            assert!(suites.len() >= min_actual, "{pkg}: {}", suites.len());
            assert!(suites.windows(2).all(|w| matches!(w, [a, b] if a < b)));
            let cmd = integration_test_cmd(pkg, &suites)?;
            assert!(!cmd.contains("--tests") && cmd.contains(&format!("test -p {pkg} --test ")));
        }
        assert!(discover_integration_suites(ws, "tr-harness")?.is_empty());
        Ok(())
    }

    #[test]
    fn per_suite_nonzero_exact_and_zero_test_bin() -> Result<(), String> {
        let out = "test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured\n\
                   test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured\n";
        assert_eq!(count_test_results(out, false)?, (2, 3));
        let err = count_test_results(out, true)
            .err()
            .ok_or("expected empty suite error")?;
        assert!(err.contains("suite #2"), "{err}");

        let ok = "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured\n\
                  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured\n";
        assert_eq!(count_test_results(ok, true)?, (2, 3));
        verify_suite_totals(11, 50, 11)?;
        assert!(verify_suite_totals(10, 50, 11).is_err() && verify_suite_totals(0, 0, 1).is_err());
        verify_exact_suites(14, 64, 14)?;
        for (s, p, e) in [(13, 60, 14), (15, 156, 14), (1, 5, 0), (0, 0, 0)] {
            assert!(verify_exact_suites(s, p, e).is_err());
        }

        let tmp = TmpDir(tmp_dir("xtask-suites-bin"));
        let (r, ok_test) = (&tmp.0, "#![forbid(unsafe_code)]\n#[test]\nfn t() {}\n");
        let pkg = "[package]\nname = \"demo_it\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";
        let ws = "[workspace]\nresolver = \"2\"\nmembers = [\"crates/demo_it\"]\n";
        let bin = "#![forbid(unsafe_code)]\nfn main() {}\n";
        for (rel, body) in [
            ("Cargo.toml", ws),
            ("crates/demo_it/Cargo.toml", pkg),
            ("crates/demo_it/src/lib.rs", ok_test),
            ("crates/demo_it/src/main.rs", bin),
            ("crates/demo_it/tests/a.rs", ok_test),
            ("crates/demo_it/tests/nested/main.rs", ok_test),
        ] {
            wr(r, rel, body)?;
        }
        let suites = discover_integration_suites(r, "demo_it")?;
        assert_eq!(suites, vec!["a", "nested"]);
        crate::check::run_pkg_integration_tests(r, "demo_it", &suites, false)?;
        wr(r, "crates/demo_it/tests/a.rs", "#![forbid(unsafe_code)]\n")?;
        let err = crate::check::run_pkg_integration_tests(r, "demo_it", &suites, false)
            .err()
            .ok_or("expected 0-test suite err")?;
        assert!(err.contains("0 tests passed in suite #1"), "{err}");
        Ok(())
    }
}
