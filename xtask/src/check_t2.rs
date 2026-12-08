use std::env::VarError;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use super::{
    MIN_DAEMON_SUITES, MIN_ENGINE_SUITES, SUITES, TestBin, check_suite_floor,
    check_t2_suites as check_suites, discover_integration_suites, expected_targets,
    integration_test_cmd, print_json_errors, run_self, run_test_bins, sh, sh_tests, spawn,
    verify_json_targets,
};
use crate::{join_workers, parse_cargo_artifacts, print_timings, timed};

pub(super) type PrebuiltT1 = (Vec<TestBin>, Vec<TestBin>, Option<PathBuf>);

pub(super) fn run(r: &Path, ms: Option<&str>, off: bool) -> Result<(), String> {
    let Some(tag) = ms else {
        return run_all(r, off);
    };
    let (start, mut timings) = (Instant::now(), Vec::new());
    let res = run_tagged(r, tag, off, &mut timings);
    print_timings("t2", start, &timings);
    res
}

fn run_tagged(
    r: &Path,
    tag: &str,
    off: bool,
    timings: &mut Vec<(&'static str, Duration)>,
) -> Result<(), String> {
    let mut ran = run_milestone(r, tag, off, timings)?;
    if tag == "w6" {
        let (im, sb) = ("xtask/src/image.rs", "xtask/src/sbom.rs");
        timed("image", timings, || run_self(r, im, "image"))?;
        timed("sbom-check", timings, || run_self(r, sb, "sbom --check"))?;
        ran += 2;
    }
    if tag == "w7" {
        run_w7(r, off, timings)?;
        ran += 5;
    }
    (ran != 0)
        .then_some(())
        .ok_or_else(|| format!("tier t2 matched 0 gates (milestone={:?})", Some(tag)))
}

pub(crate) fn check_t2_image_platform(val: Result<String, VarError>) -> Result<(), String> {
    match val {
        Err(VarError::NotPresent) => Ok(()),
        Err(VarError::NotUnicode(_)) => {
            Err("tier t2 requires TR_IMAGE_PLATFORM=linux/amd64 (got non-UTF-8)".into())
        }
        Ok(v) if matches!(v.trim(), "" | "linux/amd64") => Ok(()),
        Ok(v) => Err(format!(
            "tier t2 requires TR_IMAGE_PLATFORM=linux/amd64 (got `{}`); unset it or use standalone `cargo xtask image` for dev arm64 builds",
            v.trim()
        )),
    }
}

fn run_all(r: &Path, off: bool) -> Result<(), String> {
    check_t2_image_platform(std::env::var("TR_IMAGE_PLATFORM"))?;
    let (start, mut timings) = (Instant::now(), Vec::new());
    let res = run_all_stages(r, off, &mut timings);
    print_timings("t2", start, &timings);
    res
}

pub(crate) fn run_pkg_integration_tests(
    r: &Path,
    pkg: &str,
    suites: &[String],
    off: bool,
) -> Result<(), String> {
    let cmd = integration_test_cmd(pkg, suites)?;
    sh_tests(r, &cmd, off, &expected_targets(true, suites))
}

fn run_all_stages(
    r: &Path,
    off: bool,
    timings: &mut Vec<(&'static str, Duration)>,
) -> Result<(), String> {
    for &(_, pkg, tests) in &SUITES {
        check_suites(r, pkg, tests)?;
    }
    let engine_suites = check_suite_floor(r, "tr-engine", MIN_ENGINE_SUITES)?;
    let daemon_suites = check_suite_floor(r, "transmission-daemon", MIN_DAEMON_SUITES)?;
    let harness_suites = discover_integration_suites(r, "tr-harness")?;
    timed("phase1", timings, || {
        thread::scope(|s| {
            let workers = [
                s.spawn(|| run_self(r, "xtask/src/tls_floor.rs", "tls-floor --build-oracle")),
                s.spawn(|| run_pkg_integration_tests(r, "tr-engine", &engine_suites, off)),
                s.spawn(|| {
                    run_pkg_integration_tests(r, "transmission-daemon", &daemon_suites, off)?;
                    if !harness_suites.is_empty() {
                        run_pkg_integration_tests(r, "tr-harness", &harness_suites, off)?;
                    }
                    sh(r, "build -p tr-harness", off)
                }),
                s.spawn(|| {
                    run_self(r, "xtask/src/image.rs", "image")
                        .and_then(|()| run_self(r, "xtask/src/sbom.rs", "sbom --check"))
                }),
            ];
            join_workers(workers, "t2")
        })
    })?;
    run_w7(r, off, timings)
}

fn run_w7(r: &Path, off: bool, timings: &mut Vec<(&'static str, Duration)>) -> Result<(), String> {
    // Pre-exec tr-harness once serially so macOS AMFI/Gatekeeper validates the
    // freshly-linked Mach-O (and builds tr-harness under --milestone w7) first.
    timed("harness-help", timings, || {
        sh(r, "run -p tr-harness -- --help", off)
    })?;
    let run_h = |cmd: &'static str| {
        let t = Instant::now();
        let res = sh(r, &format!("run -p tr-harness -- {cmd}"), off);
        println!("t2 w7 {cmd}: {:.1}s", t.elapsed().as_secs_f64());
        res
    };
    let run_h = &run_h;
    let par = |cmds: &[&'static str]| {
        thread::scope(|s| {
            let w: Vec<_> = cmds.iter().map(|&c| s.spawn(move || run_h(c))).collect();
            join_workers(w, "w7")
        })
    };
    if std::env::var("TR_T2_STAGGER").ok().as_deref() == Some("1") {
        timed("w7-rpc+disk", timings, || {
            par(&["rpc-diff --profiles both", "disk-compat"])
        })?;
        timed("w7-netns+smoke", timings, || {
            par(&["privacy-netns", "docker-smoke"])
        })?;
    } else {
        let all = [
            "rpc-diff --profiles both",
            "disk-compat",
            "privacy-netns",
            "docker-smoke",
        ];
        timed("w7-4way", timings, || par(&all))?;
    }
    timed("swarm", timings, || run_h("swarm"))
}

fn run_milestone(
    r: &Path,
    tag: &str,
    off: bool,
    timings: &mut Vec<(&'static str, Duration)>,
) -> Result<usize, String> {
    let mut ran = 0;
    if tag == "w0" {
        timed("tls-floor", timings, || {
            run_self(r, "xtask/src/tls_floor.rs", "tls-floor --build-oracle")
        })?;
        ran += 1;
    }
    for &(gate, pkg, tests) in &SUITES {
        if tag == gate {
            let exp = expected_targets(false, &check_suites(r, pkg, tests)?);
            timed(gate, timings, || {
                sh_tests(r, &format!("test -p {pkg} {tests}"), off, &exp)
            })?;
            ran += 1;
        }
    }
    Ok(ran)
}

pub(super) fn prebuild_t1(
    r: &Path,
    tc: &str,
    codec_suites: &[String],
    harness: bool,
    off: bool,
) -> Result<PrebuiltT1, String> {
    let unit = build_test_bins(r, tc, None, off)?;
    let c = if codec_suites.is_empty() {
        Vec::new()
    } else {
        let cmd = integration_test_cmd("tr-codec", codec_suites)?;
        let exp = expected_targets(true, codec_suites);
        build_test_bins(r, &cmd, Some(("tr-codec", &exp)), off)?
    };
    let h = harness
        .then(|| build_bin(r, "build -p tr-harness", "tr-harness", off))
        .transpose()?;
    Ok((unit, c, h))
}

pub(crate) fn verify_inject_diff(code: Option<i32>, stderr: &str) -> Result<(), String> {
    let ok = code == Some(1)
        && stderr.contains("RPC difference gate: 1 differing requests")
        && stderr.contains("/body/result/fixture");
    ok.then_some(())
        .ok_or_else(|| format!("unexpected inject-diff ({code:?}): {}", stderr.trim()))
}

pub(super) fn run_codec_and_inject(
    r: &Path,
    codec_bins: &[TestBin],
    expected_codec: u64,
    harness_exe: Option<&Path>,
) -> Result<(), String> {
    if expected_codec > 0 {
        run_test_bins(codec_bins, true, expected_codec, true)?;
    }
    if let Some(exe) = harness_exe {
        let out = Command::new(exe)
            .current_dir(r)
            .args(["rpc-diff", "--inject-diff"])
            .output()
            .map_err(|e| format!("{e}"))?;
        verify_inject_diff(out.status.code(), &String::from_utf8_lossy(&out.stderr))?;
    }
    Ok(())
}

pub(super) fn run_exe(r: &Path, exe: &Path, args: &[&str]) -> Result<(), String> {
    let out = Command::new(exe)
        .current_dir(r)
        .args(args)
        .output()
        .map_err(|e| format!("{e}"))?;
    print!("{}", String::from_utf8_lossy(&out.stdout));
    eprint!("{}", String::from_utf8_lossy(&out.stderr));
    out.status
        .success()
        .then_some(())
        .ok_or_else(|| format!("{} {} failed", exe.display(), args.join(" ")))
}

fn build_test_bins(
    r: &Path,
    cmd: &str,
    expected: Option<(&str, &[String])>,
    off: bool,
) -> Result<Vec<TestBin>, String> {
    let out = spawn(r, &format!("{cmd} --no-run --message-format=json"), off)?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    if !out.status.success() {
        print_json_errors(&stdout, &out.stderr);
        return Err(format!("cargo {cmd} --no-run failed"));
    }
    if let Some((pkg, exp)) = expected {
        verify_json_targets(&stdout, pkg, exp)?;
    }
    parse_cargo_artifacts(&stdout, true, None)
}

fn build_bin(r: &Path, cmd: &str, name: &str, off: bool) -> Result<PathBuf, String> {
    let out = spawn(r, &format!("{cmd} --message-format=json"), off)?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    if !out.status.success() {
        print_json_errors(&stdout, &out.stderr);
        return Err(format!("cargo {cmd} failed"));
    }
    parse_cargo_artifacts(&stdout, false, Some(name))?
        .into_iter()
        .next()
        .map(|(e, _)| e)
        .ok_or_else(|| format!("missing `{name}` executable from `cargo {cmd}`"))
}

pub(super) fn run_t1_audit_fuzz(r: &Path, audit: bool, fuzz: bool) -> Result<(), String> {
    let (fd, fm) = (r.join("fuzz/deny.toml"), Some(Path::new("fuzz/Cargo.toml")));
    if audit {
        let ex: &[(&Path, Option<&Path>)] = if fuzz { &[(fd.as_path(), fm)] } else { &[] };
        crate::audit::run_with_extra_deny(r, ex)?;
    }
    if fuzz {
        let dir = crate::tier_t3::fuzz_cache_dir().join("check-target");
        std::fs::create_dir_all(&dir).map_err(|e| format!("{e}"))?;
        let out = Command::new("cargo")
            .current_dir(r)
            .args("check --locked --offline --manifest-path fuzz/Cargo.toml".split_whitespace())
            .env("CARGO_TARGET_DIR", &dir)
            .output()
            .map_err(|e| format!("{e}"))?;
        print!("{}", String::from_utf8_lossy(&out.stdout));
        eprint!("{}", String::from_utf8_lossy(&out.stderr));
        if !out.status.success() {
            return Err("cargo check --manifest-path fuzz/Cargo.toml failed".into());
        }
    }
    Ok(())
}
