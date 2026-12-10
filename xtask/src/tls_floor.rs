use std::path::Path;
use std::process::Command;
use std::{env, fs};

use crate::sbom::se;
use crate::{TmpDir, cache_root, docker_build_stdin, join_workers, temp_root::unique_temp_root};

#[path = "tls_floor_probe.rs"]
mod probe;

const REF_IMG: &str = "rusty-transmission/reference:4.1.4";
const PORT_IMG: &str = "rusty-transmission/port:ab9000611";
const PORT_REV: &str = "ab90006112d72e49cbbc2ffedbdd89f549486b93";
const REV_FMT: &str = "{{index .Config.Labels \"org.opencontainers.image.revision\"}}";

type Ctx<'a> = (&'a Path, &'a Path, &'a Path, &'a str, bool, bool);

pub fn run(root: &Path, build_oracle: bool) -> Result<(), String> {
    let dir = TmpDir(unique_temp_root("tr-tls-floor"));
    std::thread::scope(|s| {
        let p = s.spawn(|| probe_all(root, &dir.0));
        if build_oracle {
            join_workers([s.spawn(|| ensure_oracles(root)), p], "tls-floor")
        } else {
            join_workers([p], "tls-floor")
        }
    })
}

fn ensure_oracles(root: &Path) -> Result<(), String> {
    let up = root.join("upstream/CMakeLists.txt").is_file();
    std::thread::scope(|s| {
        let r = s.spawn(|| {
            if sh(root, &format!("docker image inspect {REF_IMG}")).is_err() {
                let df = "docker/reference/Dockerfile";
                if !(up && root.join(df).is_file()) {
                    return Err(format!("missing {REF_IMG}"));
                }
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
            let args = ["image", "inspect", PORT_IMG, "--format", REV_FMT];
            validate_oci_revision(&sv(root, "docker", &args)?)
        });
        join_workers([r, p], "oracle")
    })
}

fn build_port_worktree(root: &Path) -> Result<(), String> {
    let wt = unique_temp_root("tr-port-wt");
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
    let has = |b: &str| {
        env::var_os("PATH").is_some_and(|p| env::split_paths(&p).any(|d| d.join(b).is_file()))
    };
    let vendor = root.join("vendor");
    let host = probe::select_backend(has("qemu-x86_64"), has("qemu-aarch64")) == "host-qemu";
    let mut k = format!(
        "{}\n{}\n{}\n",
        probe::BUILDER,
        probe::probe_toml(Path::new("/repo/crates/tr-engine")),
        probe::PROBE_SRC
    )
    .into_bytes();
    k.extend(fs::read(root.join("Cargo.lock")).unwrap_or_default());
    let hex = crate::sbom::sha256_hex(&k);
    let key = hex.get(..16).unwrap_or(&hex);
    let ctx: Ctx<'_> = (root, dir, &vendor, key, host, vendor.is_dir());
    let [s0, s1] = probe::SPECS;
    std::thread::scope(|s| {
        let w = [
            s.spawn(|| probe_one(ctx, s0)),
            s.spawn(|| probe_one(ctx, s1)),
        ];
        join_workers(w, "tls-floor-probe")
    })
}

fn probe_one((root, dir, vendor, key, host, off): Ctx<'_>, spec: &str) -> Result<(), String> {
    let p: Vec<_> = spec.split('|').collect();
    let [tr, plat, qemu, at, lo] = *p.as_slice() else {
        return Ok(());
    };
    let sub = dir.join(tr);
    let wr = |rel: &str, s: &str| fs::write(sub.join(rel), s).map_err(se);
    fs::create_dir_all(sub.join("src")).map_err(se)?;
    let eng_host = root.join("crates/tr-engine");
    let eng = if host {
        eng_host.as_path()
    } else {
        Path::new("/repo/crates/tr-engine")
    };
    wr("Cargo.toml", &probe::probe_toml(eng))?;
    wr("src/main.rs", probe::PROBE_SRC)?;
    let lock = root.join("Cargo.lock");
    if lock.is_file() {
        fs::copy(&lock, sub.join("Cargo.lock")).map_err(se)?;
    }
    let vp = if host { vendor } else { Path::new("/vendor") };
    if let Some(cfg) = probe::probe_cargo_config(off.then_some(vp)) {
        fs::create_dir_all(sub.join(".cargo")).map_err(se)?;
        wr(".cargo/config.toml", &cfg)?;
    }
    let cache = cache_root().join(format!("tls-floor/target-{tr}-{key}"));
    fs::create_dir_all(&cache).map_err(se)?;
    let of = if off { " --offline" } else { "" };
    if host {
        let cmd = format!(
            "cargo build --target {tr} --target-dir {}{of}",
            cache.display()
        );
        sh(&sub, &cmd)?;
        let bin = cache.join(format!("{tr}/debug/tls-floor-probe"));
        for (below, cpu) in [(false, at), (true, lo)] {
            let ev = (below && qemu == "qemu-aarch64").then_some(("TR_MASK_ARM64_CRYPTO", "1"));
            let (c, s, out) = raw(&sub, qemu, &["-cpu", cpu, &bin.to_string_lossy()], ev)?;
            probe::eval_outcome(below, c, s, &out)?;
            println!("{tr} {cpu}: {}", out.trim());
        }
        return Ok(());
    }
    let arch = plat.strip_prefix("linux/").unwrap_or(plat);
    let img = format!("rusty-transmission/tls-floor-qemu:{arch}");
    if sh(root, &format!("docker image inspect {img}")).is_err() {
        let df = format!(
            "FROM {}\nRUN apt-get update -qq && apt-get install -y -qq --no-install-recommends qemu-user && apt-get clean\n",
            probe::BUILDER
        );
        docker_build_stdin(root, plat, &img, &df)?;
    }
    let dm = format!("{}:/probe", sub.display());
    let tm = format!("{}:/probe/target-{tr}", cache.display());
    let rm = format!("{}:/repo:ro", root.display());
    let vm = format!("{}:/vendor:ro", vendor.display());
    let script = probe::docker_probe_script(tr, of, qemu, at, lo);
    let base = format!("run|--rm|--platform|{plat}|-v|{dm}|-v|{tm}|-v|{rm}|-w|/probe");
    let mut args: Vec<&str> = base.split('|').collect();
    args.extend(off.then_some(["-v", vm.as_str()]).into_iter().flatten());
    args.extend([img.as_str(), "sh", "-c", &script]);
    let (c, s, out) = raw(&sub, "docker", &args, None)?;
    if c == Some(132) || s == Some(4) {
        return Err("SIGILL (exit 132) during tls-floor probe".into());
    }
    if c != Some(0) {
        return Err(format!("docker-qemu-user {tr} failed ({c:?}): {out}"));
    }
    let [(ac, ao), (lc, lo_out)] = probe::parse_docker_qemu_output(&out)?;
    probe::eval_outcome(false, Some(ac), None, ao)?;
    probe::eval_outcome(true, Some(lc), None, lo_out)?;
    println!("{tr} {at}: {}\n{tr} {lo}: {}", ao.trim(), lo_out.trim());
    Ok(())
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

type RawOut = Result<(Option<i32>, Option<i32>, String), String>;

fn raw(dir: &Path, bin: &str, args: &[&str], ev: Option<(&str, &str)>) -> RawOut {
    let mut c = Command::new(bin);
    c.current_dir(dir).args(args).envs(ev);
    let o = c.output().map_err(|e| format!("{bin}: {e}"))?;
    #[cfg(unix)]
    let sig = std::os::unix::process::ExitStatusExt::signal(&o.status);
    #[cfg(not(unix))]
    let sig = None;
    let out = String::from_utf8_lossy(&o.stdout);
    let err = String::from_utf8_lossy(&o.stderr);
    Ok((o.status.code(), sig, format!("{out}\n{err}")))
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
        let (ev, rv, ov) = (
            probe::eval_outcome,
            validate_ref_version,
            validate_oci_revision,
        );
        let ok = |b, c, s, o| ev(b, c, s, o).is_ok();
        assert!(ok(false, Some(0), None, "TLS_FLOOR_OK\n") && !ok(false, Some(1), None, ""));
        assert!(ok(true, Some(1), None, "TlsCpuFloor\n") && !ok(true, None, Some(4), ""));
        assert!(!ok(true, Some(132), None, "TlsCpuFloor"));
        assert!(rv("transmission-daemon 4.1.4").is_ok() && rv("4.0.6").is_err());
        assert!(ov(&format!("{PORT_REV}\n")).is_ok() && ov("0000").is_err());
    }
}
