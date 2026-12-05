use super::{run_self, sh};
use std::path::Path;

const SUITES: [(&str, &str, &str); 5] = [
    ("w2", "tr-engine", "--test disk_cross_open"),
    (
        "w3",
        "tr-engine",
        "--test tracker_local --test dht_local --test portmap_ssrf --test webseed_redirect",
    ),
    (
        "w4",
        "tr-engine",
        "--test peer_handshake_mse --test utp_loopback",
    ),
    (
        "w5",
        "tr-engine",
        "--test verify_resume --test shutdown_barrier --test privacy_profiles",
    ),
    (
        "w6",
        "transmission-daemon",
        "--test cli_flags --test entrypoint --test healthcheck --test rpc_compat --test rpc_security --test signals",
    ),
];

pub(crate) fn run(r: &Path, ms: Option<&str>, off: bool) -> Result<(), String> {
    if ms.is_none() {
        for (_, pkg, tests) in SUITES {
            check_suites(r, pkg, tests)?;
        }
        let engine = SUITES
            .iter()
            .filter(|x| x.1 == "tr-engine")
            .map(|x| x.2)
            .collect::<Vec<_>>()
            .join(" ");
        let daemon = SUITES
            .iter()
            .filter(|x| x.1 == "transmission-daemon")
            .map(|x| x.2)
            .collect::<Vec<_>>()
            .join(" ");
        std::thread::scope(|scope| {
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
            let mut error = None;
            for worker in workers {
                if let Err(e) = worker
                    .join()
                    .unwrap_or_else(|_| Err("t2 worker panicked".into()))
                {
                    error.get_or_insert(e);
                }
            }
            error.map_or(Ok(()), Err)
        })?;
        let workers = std::thread::scope(|scope| {
            [
                scope.spawn(|| {
                    sh(
                        r,
                        "run -p tr-harness -- rpc-diff --profiles both",
                        off,
                        false,
                    )
                }),
                scope.spawn(|| sh(r, "run -p tr-harness -- disk-compat", off, false)),
            ]
        });
        let mut error = None;
        for worker in workers {
            if let Err(e) = worker
                .join()
                .unwrap_or_else(|_| Err("w7 worker panicked".into()))
            {
                error.get_or_insert(e);
            }
        }
        error.map_or(Ok(()), Err)?;
        for cmd in ["privacy-netns", "docker-smoke", "swarm"] {
            sh(r, &format!("run -p tr-harness -- {cmd}"), off, false)?;
        }
        return Ok(());
    }
    let tag = ms.unwrap();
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

fn check_suites(r: &Path, pkg: &str, tests: &str) -> Result<(), String> {
    let mut it = tests.split_whitespace();
    while let Some(tok) = it.next() {
        if tok == "--test" {
            let name = it.next().ok_or("bad T2 suites")?;
            let path = format!("crates/{pkg}/tests/{name}.rs");
            if !r.join(&path).is_file() {
                return Err(format!("missing `{path}`"));
            }
        }
    }
    Ok(())
}
