use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

const REF_IMG: &str = "rusty-transmission/reference:4.1.4";
const PORT_IMG: &str = "rusty-transmission/port:ab9000611";
const PORT_REV: &str = "ab90006112d72e49cbbc2ffedbdd89f549486b93";
const REV_FMT: &str = "{{index .Config.Labels \"org.opencontainers.image.revision\"}}";
const BUILDER: &str = "rust:1.100.0-trixie";
const SPECS: [&str; 2] = [
    "x86_64-unknown-linux-gnu|linux/amd64|qemu-x86_64|Broadwell|qemu64",
    "aarch64-unknown-linux-gnu|linux/arm64|qemu-aarch64|max|cortex-a53",
];
const PROBE_TOML: &str = "\
[package]\nname = \"tls-floor-probe\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n\
[workspace]\n\n[dependencies]\n\
rustls = { version = \"0.23.46\", default-features = false, features = [\"std\", \"tls12\", \"logging\"] }\n\
rustls-graviola = \"0.4.0\"\n";
const PROBE_SRC: &str = r#"#![forbid(unsafe_code)]
use rustls::crypto::cipher::{AeadKey, Iv, OutboundChunks, OutboundPlainMessage};
use rustls::{ContentType, NamedGroup, ProtocolVersion, SupportedCipherSuite};
#[cfg(target_arch = "x86_64")]
fn ok() -> bool { use std::arch::is_x86_feature_detected as f; f!("aes") && f!("ssse3") && f!("avx") && f!("avx2") && f!("adx") && f!("bmi1") && f!("bmi2") && f!("pclmulqdq") }
#[cfg(target_arch = "aarch64")]
fn ok() -> bool { use std::arch::is_aarch64_feature_detected as f; std::env::var_os("TR_MASK_ARM64_CRYPTO").is_none() && f!("aes") && f!("sha2") && f!("pmull") && f!("neon") }
fn run_crypto() -> Result<(), rustls::Error> {
    let p = rustls_graviola::default_provider(); p.secure_random.fill(&mut [0u8; 16])?;
    for g in &p.kx_groups { let a = g.start()?; if matches!(g.name(), NamedGroup::X25519 | NamedGroup::secp256r1) { let _ = a.complete(g.start()?.pub_key())?; } }
    for s in &p.cipher_suites { if let SupportedCipherSuite::Tls13(c) = s && c.aead_alg.key_len() == 32 {
        let h = c.common.hash_provider.hash(b"tls-floor"); let mut enc = c.aead_alg.encrypter(AeadKey::from([0x11; 32]), Iv::from([0x22; 12]));
        let _ = enc.encrypt(OutboundPlainMessage { typ: ContentType::ApplicationData, version: ProtocolVersion::TLSv1_3, payload: OutboundChunks::Single(h.as_ref()) }, 0)?;
    } } Ok(())
}
fn main() -> std::process::ExitCode { if !ok() { println!("TlsCpuFloor"); return std::process::ExitCode::FAILURE; } if run_crypto().is_err() { return std::process::ExitCode::FAILURE; } println!("TLS_FLOOR_OK"); std::process::ExitCode::SUCCESS }"#;
pub fn run(root: &Path, build_oracle: bool) -> Result<(), String> {
    let dir = tmp_dir("tr-tls-floor");
    let res = if build_oracle {
        std::thread::scope(|s| {
            let (o, p) = (
                s.spawn(|| ensure_oracles(root)),
                s.spawn(|| probe_all(root, &dir)),
            );
            let a = o
                .join()
                .unwrap_or_else(|_| Err("oracle worker panicked".into()));
            let b = p
                .join()
                .unwrap_or_else(|_| Err("probe worker panicked".into()));
            a.and(b).map(|_| ())
        })
    } else {
        probe_all(root, &dir)
    };
    let _ = fs::remove_dir_all(&dir);
    res
}
fn ensure_oracles(root: &Path) -> Result<(), String> {
    let up = root.join("upstream/CMakeLists.txt").is_file();
    std::thread::scope(|s| {
        let r = s.spawn(|| {
            if sh(root, &format!("docker image inspect {REF_IMG}")).is_err() {
                let df = "docker/reference/Dockerfile";
                (up && root.join(df).is_file())
                    .then_some(())
                    .ok_or_else(|| format!("missing {REF_IMG}"))?;
                sh(root, &format!("docker build -f {df} -t {REF_IMG} ."))?;
            }
            validate_ref_version(&sh(root, &format!("docker run --rm {REF_IMG} --version"))?)
        });
        let p = s.spawn(|| {
            if sh(root, &format!("docker image inspect {PORT_IMG}")).is_err() {
                up.then_some(())
                    .ok_or_else(|| format!("missing {PORT_IMG} and upstream"))?;
                build_port_worktree(root)?;
            }
            validate_oci_revision(&sv(
                root,
                "docker",
                &["image", "inspect", PORT_IMG, "--format", REV_FMT],
            )?)
        });
        let a = r
            .join()
            .unwrap_or_else(|_| Err("reference worker panicked".into()));
        let b = p
            .join()
            .unwrap_or_else(|_| Err("port worker panicked".into()));
        a.and(b).map(|_| ())
    })
}
fn build_port_worktree(root: &Path) -> Result<(), String> {
    let wt = tmp_dir("tr-port-wt");
    let ws = wt.to_string_lossy();
    sh(root, &format!("git worktree add --detach {ws} {PORT_REV}"))?;
    let res = {
        if !wt.join("upstream/CMakeLists.txt").is_file() {
            let _ = sh(&wt, "git submodule update --init --depth 1 upstream");
        }
        let f = "docker/daemon/Dockerfile";
        let args = format!("--build-arg GIT_COMMIT={PORT_REV} --build-arg GIT_DIRTY=false -f {f}");
        sh(&wt, &format!("docker build {args} -t {PORT_IMG} .")).map(|_| ())
    };
    let _ = sh(root, &format!("git worktree remove --force {ws}"));
    let _ = fs::remove_dir_all(&wt);
    res
}
fn probe_all(root: &Path, dir: &Path) -> Result<(), String> {
    let wr = |p: &str, s: &str| fs::write(dir.join(p), s).map_err(|e| e.to_string());
    fs::create_dir_all(dir.join("src")).map_err(|e| e.to_string())?;
    wr("Cargo.toml", PROBE_TOML)?;
    wr("src/main.rs", PROBE_SRC)?;
    let has = |b: &str| {
        env::var_os("PATH").is_some_and(|p| env::split_paths(&p).any(|d| d.join(b).is_file()))
    };
    let (v, dk) = (root.join("vendor"), Path::new("/vendor"));
    let host = select_backend(has("qemu-x86_64"), has("qemu-aarch64")) == "host-qemu";
    let off = v.is_dir();
    if let Some(cfg) = probe_cargo_config(off.then_some(if host { v.as_path() } else { dk })) {
        fs::create_dir_all(dir.join(".cargo")).map_err(|e| e.to_string())?;
        wr(".cargo/config.toml", &cfg)?;
    }
    let of = if off { " --offline" } else { "" };
    for spec in SPECS {
        let p: Vec<_> = spec.split('|').collect();
        let [tr, plat, qemu, at, lo] = *p.as_slice() else {
            continue;
        };
        if host {
            sh(dir, &format!("cargo build --target {tr}{of}"))?;
            let bin = dir.join(format!("target/{tr}/debug/tls-floor-probe"));
            for (below, cpu) in [(false, at), (true, lo)] {
                let ev = (below && qemu == "qemu-aarch64").then_some(("TR_MASK_ARM64_CRYPTO", "1"));
                let (c, s, out) = raw(dir, qemu, &["-cpu", cpu, &bin.to_string_lossy()], ev)?;
                eval_outcome(below, c, s, &out)?;
                println!("{tr} {cpu}: {}", out.trim());
            }
            continue;
        }
        let (dm, vm) = (
            format!("{}:/probe", dir.display()),
            format!("{}:/vendor:ro", v.display()),
        );
        let script = docker_probe_script(tr, of, qemu, at, lo);
        let mut args = vec!["run", "--rm", "--platform", plat, "-v", &dm, "-w", "/probe"];
        args.extend(off.then_some(["-v", vm.as_str()]).into_iter().flatten());
        args.extend([BUILDER, "sh", "-c", &script]);
        let (c, s, out) = raw(dir, "docker", &args, None)?;
        if c == Some(132) || s == Some(4) {
            return Err("SIGILL (exit 132) during tls-floor probe".into());
        }
        if c != Some(0) {
            return Err(format!("docker-qemu-user {tr} failed ({c:?}): {out}"));
        }
        let [(ac, ao), (lc, lo_out)] = parse_docker_qemu_output(&out)?;
        eval_outcome(false, Some(ac), None, ao)?;
        eval_outcome(true, Some(lc), None, lo_out)?;
        println!("{tr} {at}: {}\n{tr} {lo}: {}", ao.trim(), lo_out.trim());
    }
    Ok(())
}
fn docker_probe_script(tr: &str, of: &str, qemu: &str, at: &str, lo: &str) -> String {
    let ev = if qemu == "qemu-aarch64" {
        "TR_MASK_ARM64_CRYPTO=1 "
    } else {
        ""
    };
    format!(
        "cargo build --target-dir target-{tr}{of} && (command -v {qemu} >/dev/null || \
         (apt-get update -qq && apt-get install -y -qq --no-install-recommends qemu-user)) && \
         {{ b=target-{tr}/debug/tls-floor-probe; a=$({qemu} -cpu {at} \"$b\" 2>&1); ac=$?; \
         l=$({ev}{qemu} -cpu {lo} \"$b\" 2>&1); lc=$?; \
         printf '__AT__:%s\\n%s\\n__LO__:%s\\n%s\\n' \"$ac\" \"$a\" \"$lc\" \"$l\"; }}"
    )
}
fn parse_docker_qemu_output(out: &str) -> Result<[(i32, &str); 2], String> {
    fn split<'a>(s: &'a str, tag: &str) -> Result<(i32, &'a str, &'a str), String> {
        let (h, t) = s.rsplit_once(tag).ok_or_else(|| format!("missing {tag}"))?;
        let (rc, body) = t.split_once('\n').ok_or_else(|| format!("bad {tag}"))?;
        let code = rc.trim().parse().map_err(|_| format!("bad {tag}"))?;
        Ok((code, h, body))
    }
    let (lc, pre, lo) = split(out, "__LO__:")?;
    let (ac, _, ao) = split(pre, "__AT__:")?;
    Ok([(ac, ao), (lc, lo)])
}
fn eval_outcome(below: bool, code: Option<i32>, sig: Option<i32>, out: &str) -> Result<(), String> {
    if code == Some(132) || sig == Some(4) {
        return Err("SIGILL (exit 132) during tls-floor probe".into());
    }
    match (below, code == Some(0)) {
        (false, true) if out.contains("TLS_FLOOR_OK") => Ok(()),
        (true, false) if out.contains("TlsCpuFloor") => Ok(()),
        _ => Err(format!("bad probe {below}/{code:?}/{sig:?}: {out}")),
    }
}
fn validate_ref_version(out: &str) -> Result<(), String> {
    out.contains("4.1.4")
        .then_some(())
        .ok_or_else(|| format!("{REF_IMG} missing 4.1.4"))
}
fn validate_oci_revision(rev: &str) -> Result<(), String> {
    (rev.trim() == PORT_REV)
        .then_some(())
        .ok_or_else(|| format!("{PORT_IMG} rev != {PORT_REV}"))
}
fn select_backend(amd64: bool, arm64: bool) -> &'static str {
    if amd64 && arm64 {
        "host-qemu"
    } else {
        "docker-qemu-user"
    }
}
fn probe_cargo_config(vendor: Option<&Path>) -> Option<String> {
    vendor.map(|p| format!("[source.crates-io]\nreplace-with = \"vendored-sources\"\n\n[source.vendored-sources]\ndirectory = \"{}\"\n", p.display()))
}
fn tmp_dir(prefix: &str) -> PathBuf {
    let ns = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    std::env::temp_dir().join(format!("{prefix}-{}-{ns}", std::process::id()))
}
type RawOut = Result<(Option<i32>, Option<i32>, String), String>;
fn raw(dir: &Path, bin: &str, args: &[&str], ev: Option<(&str, &str)>) -> RawOut {
    let o = Command::new(bin)
        .current_dir(dir)
        .args(args)
        .envs(ev)
        .output()
        .map_err(|e| format!("{bin}: {e}"))?;
    #[cfg(unix)]
    let sig = std::os::unix::process::ExitStatusExt::signal(&o.status);
    #[cfg(not(unix))]
    let sig = None;
    let txt = [o.stdout, o.stderr]
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .join("\n");
    Ok((o.status.code(), sig, txt))
}
fn sv(dir: &Path, bin: &str, args: &[&str]) -> Result<String, String> {
    let (c, _, out) = raw(dir, bin, args, None)?;
    (c == Some(0))
        .then_some(out)
        .ok_or_else(|| format!("{bin} {args:?} failed"))
}
fn sh(dir: &Path, cmd: &str) -> Result<String, String> {
    let p: Vec<&str> = cmd.split_whitespace().collect();
    let (bin, args) = p.split_first().ok_or("empty cmd")?;
    sv(dir, bin, args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_outcome_and_validation() {
        let (ev, rv, ov) = (eval_outcome, validate_ref_version, validate_oci_revision);
        let ok = |b, c, s, o| ev(b, c, s, o).is_ok();
        assert!(ok(false, Some(0), None, "TLS_FLOOR_OK\n") && !ok(false, Some(1), None, ""));
        assert!(ok(true, Some(1), None, "TlsCpuFloor\n") && !ok(true, None, Some(4), ""));
        assert!(!ok(true, Some(132), None, "TlsCpuFloor"));
        assert!(rv("transmission-daemon 4.1.4").is_ok() && rv("4.0.6").is_err());
        assert!(ov(&format!("{PORT_REV}\n")).is_ok() && ov("0000").is_err());
    }

    #[test]
    fn backend_and_docker_qemu_probe() {
        let sb = select_backend;
        assert!(sb(true, true) == "host-qemu" && sb(true, false) == "docker-qemu-user");
        assert_eq!(sb(false, true), "docker-qemu-user");
        let off = probe_cargo_config(Some(Path::new("/repo/vendor")));
        assert!(PROBE_TOML.contains("rustls =") && PROBE_TOML.contains("rustls-graviola"));
        assert!(probe_cargo_config(None).is_none());
        assert!(off.is_some_and(|s| s.contains("vendored-sources") && s.contains("/repo/vendor")));
        let k = "default_provider|kx_groups|aead_alg|hash_provider|encrypt|pclmulqdq|pmull|TR_MASK_ARM64_CRYPTO|TlsCpuFloor|TLS_FLOOR_OK";
        assert!(
            k.split('|').all(|t| PROBE_SRC.contains(t))
                && !PROBE_SRC.contains("--simulate-below-floor")
        );
        let sp = SPECS.join("\n");
        assert!(sp.contains("Broadwell|qemu64") && sp.contains("max|cortex-a53"));
        let x86 = docker_probe_script("x86_64", " --offline", "qemu-x86_64", "Broadwell", "qemu64");
        let dk = "--target-dir target-x86_64 --offline|qemu-user|-cpu Broadwell|-cpu qemu64";
        assert!(dk.split('|').all(|t| x86.contains(t)) && !x86.contains("TR_MASK_ARM64_CRYPTO"));
        let arm = docker_probe_script("aarch64", "", "qemu-aarch64", "max", "cortex-a53");
        let lo_arm = "TR_MASK_ARM64_CRYPTO=1 qemu-aarch64 -cpu cortex-a53";
        assert!(arm.contains("$(qemu-aarch64 -cpu max ") && arm.contains(lo_arm));
        let is_ok = |b, c, o| eval_outcome(b, Some(c), None, o).is_ok();
        let ok = parse_docker_qemu_output("ok\n__AT__:0\nTLS_FLOOR_OK\n__LO__:1\nTlsCpuFloor\n");
        assert!(ok.is_ok_and(|[(a, ao), (l, lo)]| is_ok(false, a, ao) && is_ok(true, l, lo)));
        let sig = parse_docker_qemu_output("__AT__:0\nTLS_FLOOR_OK\n__LO__:132\n");
        assert!(
            sig.is_ok_and(|[_, (l, lo)]| !is_ok(true, l, lo))
                && parse_docker_qemu_output("x").is_err()
        );
    }
}
