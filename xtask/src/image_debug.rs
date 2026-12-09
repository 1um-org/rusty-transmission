//! Exports the daemon's `.debug` file from the image build and proves it matches the shipped binary.

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::sbom::{dk, se};

/// Same toolchain image as the Dockerfile builder: it ships `readelf`, `nm` and `addr2line`.
const TOOLS_IMAGE: &str = "rust:1.100.0-trixie";
const DEBUG_FILE: &str = "transmission-daemon.debug";
/// Build-ID match, `.eh_frame` present (unwinding under `panic = "abort"`), and one known
/// daemon symbol resolved to a real `file.rs:line` through the `.debug` file.
const ROUND_TRIP: &str = r#"
bid() { readelf -n "$1" | sed -n 's/.*Build ID: *//p'; }
want=$(bid /img/transmission-daemon); got=$(bid /check/transmission-daemon.debug)
[ -n "$want" ] && [ "$want" = "$got" ] || { echo "build-id: image=$want debug=$got" >&2; exit 1; }
readelf -SW /img/transmission-daemon | grep -q ' \.eh_frame ' \
  || { echo "shipped binary has no .eh_frame" >&2; exit 1; }
sym=$(nm -C --defined-only /check/transmission-daemon.debug \
  | grep -m1 -E '^[0-9a-f]+ [Tt] transmission_daemon(\[[0-9a-f]+\])?::') \
  || { echo "no transmission_daemon symbol in .debug" >&2; exit 1; }
addr=${sym%% *}
loc=$(addr2line -f -C -i -e /check/transmission-daemon.debug "0x$addr")
echo "$loc" | grep -qE '\.rs:[1-9][0-9]*' || { echo "addr2line failed: $loc" >&2; exit 1; }
echo "build-id=$want 0x$addr -> $(echo "$loc" | grep -m1 -E '\.rs:[1-9]')"
"#;

/// Exports `target/debuginfo/<arch>/transmission-daemon.debug` from the cached builder layer
/// (same platform and build args, so no second Rust build) and checks it against `bin`.
pub(crate) fn export_and_check(
    root: &Path,
    plat: &str,
    build_args: &str,
    bin: &Path,
) -> Result<(), String> {
    let arch = plat.rsplit('/').next().unwrap_or(plat);
    let dest = root.join("target/debuginfo").join(arch);
    fs::create_dir_all(&dest).map_err(se)?;
    let out = format!("type=local,dest={}", dest.display());
    let spec = format!(
        "build|--platform|{plat}|--target|debuginfo|-f|docker/daemon/Dockerfile|{build_args}|--output|{out}|."
    );
    dk(root, &spec)?;
    let debug = dest.join(DEBUG_FILE);
    if !debug.is_file() {
        return Err(format!("debuginfo export missing {}", debug.display()));
    }
    let img_dir = bin.parent().ok_or("binary has no parent dir")?;
    let out = Command::new("docker")
        .current_dir(root)
        .args(["run", "--rm", "--platform", plat, "-v"])
        .arg(format!("{}:/img:ro", img_dir.display()))
        .arg("-v")
        .arg(format!("{}:/check:ro", dest.display()))
        .args([TOOLS_IMAGE, "sh", "-ec", ROUND_TRIP])
        .output()
        .map_err(se)?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("debuginfo round trip failed: {err}"));
    }
    let proof = String::from_utf8_lossy(&out.stdout);
    eprintln!("image: debuginfo {} ok: {}", debug.display(), proof.trim());
    Ok(())
}
