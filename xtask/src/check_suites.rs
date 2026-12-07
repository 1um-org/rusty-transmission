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

pub(crate) fn count_integration_suites(r: &Path, pkg: &str) -> Result<u64, String> {
    let dir = r.join(format!("crates/{pkg}/tests"));
    let entries = match fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(0),
        Err(e) => return Err(format!("{}: {e}", dir.display())),
    };
    let mut count = 0u64;
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let p = entry.path();
        let is_top = p.is_file() && p.extension().is_some_and(|s| s == "rs");
        let is_dir_main = p.is_dir() && p.join("main.rs").is_file();
        if is_top || is_dir_main {
            count += 1;
        }
    }
    Ok(count)
}

pub(crate) fn has_integration_tests(r: &Path, pkg: &str) -> Result<bool, String> {
    count_integration_suites(r, pkg).map(|n| n > 0)
}

pub(crate) fn check_suite_floor(r: &Path, pkg: &str, min: u64) -> Result<(), String> {
    let found = count_integration_suites(r, pkg)?;
    if found < min {
        return Err(format!(
            "{pkg}: found {found} integration test suites, expected at least {min}"
        ));
    }
    Ok(())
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

pub(crate) fn run_test_bins(
    bins: &[TestBin],
    each_nonzero: bool,
    min_suites: u64,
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
    verify_suite_totals(suites, passed, min_suites)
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
        assert_eq!(count_integration_suites(r, "tr-engine")?, 0);
        assert!(!has_integration_tests(r, "tr-engine")?);
        wr(r, "crates/tr-engine/tests", "not-a-dir")?;
        assert!(count_integration_suites(r, "tr-engine").is_err());
        assert!(has_integration_tests(r, "tr-engine").is_err());
        fs::remove_file(r.join("crates/tr-engine/tests")).map_err(|e| format!("{e}"))?;

        wr(r, "crates/tr-engine/tests/sub/mod.rs", "")?;
        assert_eq!(count_integration_suites(r, "tr-engine")?, 0);
        wr(r, "crates/tr-engine/tests/a.rs", "")?;
        wr(r, "crates/tr-engine/tests/nested/main.rs", "")?;
        assert_eq!(count_integration_suites(r, "tr-engine")?, 2);
        assert!(has_integration_tests(r, "tr-engine")?);
        check_suite_floor(r, "tr-engine", 2)?;
        assert!(check_suite_floor(r, "tr-engine", 3).is_err());
        assert_eq!(
            check_t2_suites(r, "tr-engine", "--test a --test nested")?,
            2
        );

        let ws = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .ok_or("workspace root")?;
        check_suite_floor(ws, "tr-codec", MIN_CODEC_SUITES)?;
        check_suite_floor(ws, "tr-engine", MIN_ENGINE_SUITES)?;
        check_suite_floor(ws, "transmission-daemon", MIN_DAEMON_SUITES)?;
        Ok(())
    }

    #[test]
    fn per_suite_nonzero_and_floor_totals() -> Result<(), String> {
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
        assert!(verify_suite_totals(10, 50, 11).is_err());
        assert!(verify_suite_totals(0, 0, 1).is_err());
        Ok(())
    }
}
