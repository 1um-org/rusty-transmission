use std::path::Path;
use std::thread;

use super::{
    SUITES, check_t2_suite_args as suite_args, check_t2_suites as check_suites, run_self, sh,
};

pub(super) fn run(r: &Path, ms: Option<&str>, off: bool) -> Result<(), String> {
    let Some(tag) = ms else {
        return run_all(r, off);
    };
    let mut ran = run_milestone(r, tag, off)?;
    if tag == "w6" {
        run_self(r, "xtask/src/image.rs", "image")?;
        run_self(r, "xtask/src/sbom.rs", "sbom --check")?;
        ran += 2;
    }
    if tag == "w7" {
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
    (ran != 0)
        .then_some(())
        .ok_or_else(|| format!("tier t2 matched 0 gates (milestone={ms:?})"))
}

fn run_all(r: &Path, off: bool) -> Result<(), String> {
    for &(_, pkg, tests) in &SUITES {
        check_suites(r, pkg, tests)?;
    }
    let engine = suite_args("tr-engine");
    let daemon = suite_args("transmission-daemon");
    thread::scope(|scope| {
        let workers = [
            scope.spawn(|| run_self(r, "xtask/src/tls_floor.rs", "tls-floor --build-oracle")),
            scope.spawn(|| sh(r, &format!("test -p tr-engine {engine}"), off, true)),
            scope.spawn(|| {
                sh(
                    r,
                    &format!("test -p transmission-daemon {daemon}"),
                    off,
                    true,
                )
                .and_then(|()| sh(r, "build -p tr-harness", off, false))
            }),
            scope.spawn(|| {
                run_self(r, "xtask/src/image.rs", "image")
                    .and_then(|()| run_self(r, "xtask/src/sbom.rs", "sbom --check"))
            }),
        ];
        join_workers(workers, "t2")
    })?;
    // Pre-exec tr-harness once serially so macOS AMFI/Gatekeeper validates the
    // freshly-linked Mach-O before parallel rpc-diff || disk-compat spawns.
    sh(r, "run -p tr-harness -- --help", off, false)?;
    thread::scope(|scope| {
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
        join_workers(workers, "w7")
    })?;
    for cmd in ["privacy-netns", "docker-smoke", "swarm"] {
        sh(r, &format!("run -p tr-harness -- {cmd}"), off, false)?;
    }
    Ok(())
}

fn run_milestone(r: &Path, tag: &str, off: bool) -> Result<usize, String> {
    let mut ran = 0;
    if tag == "w0" {
        run_self(r, "xtask/src/tls_floor.rs", "tls-floor --build-oracle")?;
        ran += 1;
    }
    for &(gate, pkg, tests) in &SUITES {
        if tag == gate {
            check_suites(r, pkg, tests)?;
            sh(r, &format!("test -p {pkg} {tests}"), off, true)?;
            ran += 1;
        }
    }
    Ok(ran)
}

fn join_workers<'a>(
    workers: impl IntoIterator<Item = thread::ScopedJoinHandle<'a, Result<(), String>>>,
    label: &str,
) -> Result<(), String> {
    let mut error = None;
    for worker in workers {
        match worker.join() {
            Ok(Ok(())) => {}
            Ok(Err(err)) => {
                error.get_or_insert(err);
            }
            Err(_) => {
                error.get_or_insert_with(|| format!("{label} worker panicked"));
            }
        }
    }
    error.map_or(Ok(()), Err)
}
