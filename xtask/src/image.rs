use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;
use std::{env, fs};

use serde_json::Value;

use crate::sbom::{self, DOC_DIR, dk, image_arch_and_debs, run_spec, se, sha256_hex};
use crate::{TmpDir, temp_root::unique_temp_root};

const MAX_BIN_BYTES: u64 = 9_961_472;
const MAX_IMAGE_BYTES: u64 = 96 * 1024 * 1024;
const LABELS: &str = "org.rusty-transmission.git-commit=|org.rusty-transmission.git-dirty=|\
org.rusty-transmission.source-hash-file=/usr/share/doc/transmission/source-hash.txt|\
org.rusty-transmission.sbom-file=/usr/share/doc/transmission/sbom.cdx.json|\
org.opencontainers.image.title=|org.opencontainers.image.description=|\
org.opencontainers.image.licenses=GPL-2.0-only OR GPL-3.0-only|org.opencontainers.image.revision=";

fn target_platform(val: Option<&str>) -> Result<&'static str, String> {
    match val.map(str::trim).filter(|v| !v.is_empty()) {
        None | Some("linux/amd64") => Ok("linux/amd64"),
        Some("linux/arm64") => Ok("linux/arm64"),
        Some(other) => Err(format!("invalid TR_IMAGE_PLATFORM `{other}`")),
    }
}
pub fn run(root: &Path, tag_opt: Option<&str>) -> Result<(), String> {
    let plat_name = match env::var("TR_IMAGE_PLATFORM") {
        Ok(v) => target_platform(Some(&v))?,
        Err(env::VarError::NotPresent) => target_platform(None)?,
        Err(_) => return Err("invalid TR_IMAGE_PLATFORM (non-UTF-8)".into()),
    };
    let plat = format!("--platform|{plat_name}");
    let (tag, (commit, dirty)) = (sbom::target_image(tag_opt), git_meta(root));
    eprintln!("image: building {tag} with TR_IMAGE_PLATFORM={plat_name}");
    let base = format!("{tag}-base");
    let ba = format!("--build-arg|GIT_COMMIT={commit}|--build-arg|GIT_DIRTY={dirty}");
    let b =
        format!("build|{plat}|--target|runtime-base|-f|docker/daemon/Dockerfile|{ba}|-t|{base}|.");
    dk(root, &b)?;
    let tmp = TmpDir(unique_temp_root("xtask-img"));
    fs::create_dir_all(&tmp.0).map_err(se)?;
    let bin = tmp.0.join("transmission-daemon");
    let cid = dk(root, &format!("create|{plat}|{base}"))?;
    let cid = cid.trim();
    let bd = bin.display();
    let c = format!("cp|{cid}:/usr/local/bin/transmission-daemon|{bd}");
    let cp = dk(root, &c);
    let _ = dk(root, &format!("rm|-f|{cid}"));
    cp?;
    let bin_bytes = fs::read(&bin).map_err(se)?;
    if bin_bytes.len() as u64 > MAX_BIN_BYTES {
        return Err(format!("bin {} > {MAX_BIN_BYTES}", bin_bytes.len()));
    }
    validate_needed_libs(&extract_elf_needed(&bin_bytes)?)?;
    crate::image_debug::export_and_check(root, plat_name, &ba, &bin)?;
    let (arch, debs) = image_arch_and_debs(root, &base)?;
    let sb = sbom::generate_for_arch(root, &debs, Some(arch.trim()))?;
    fs::write(tmp.0.join("source-hash.txt"), compute_source_hash(root)?).map_err(se)?;
    fs::write(tmp.0.join("sbom.cdx.json"), sb).map_err(se)?;
    let df = format!(
        "FROM {base}\nUSER 0:0\nCOPY --chmod=0644 source-hash.txt sbom.cdx.json {DOC_DIR}/\nUSER 1000:1000\n"
    );
    fs::write(tmp.0.join("Dockerfile"), df).map_err(se)?;
    dk(&tmp.0, &format!("build|{plat}|-f|Dockerfile|-t|{tag}|."))?;
    let _ = dk(root, &format!("rmi|{base}"));
    let ins_cmd = format!("image|inspect|{tag}|--format|{{{{json .}}}}");
    validate_image_inspect(&dk(root, &ins_cmd)?)?;
    let cmd = format!(
        "run|--rm|{plat}|--entrypoint|sh|{tag}|-ec|for f in COPYING PSL-LICENSE source-hash.txt sbom.cdx.json; do test -s {DOC_DIR}/\"$f\"; done"
    );
    dk(root, &cmd)?;
    println!(
        "image ok: {tag} (TR_IMAGE_PLATFORM={plat_name}, bin={}B)",
        bin_bytes.len()
    );
    Ok(())
}

pub(crate) fn compute_source_hash(root: &Path) -> Result<String, String> {
    let raw = fs::read_to_string(root.join("docker/daemon/copy-sources.txt")).map_err(se)?;
    let mut files = BTreeSet::new();
    for line in raw
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let target = root.join(line);
        if !target.exists() {
            return Err(format!("copy-sources.txt missing `{line}`"));
        }
        collect_files(root, &target, &mut files)?;
    }
    let mut manifest = String::new();
    for rel in files {
        let bytes = fs::read(root.join(&rel)).map_err(se)?;
        let _ = writeln!(manifest, "{}  {rel}", sha256_hex(&bytes));
    }
    Ok(format!("{}\n", sha256_hex(manifest.as_bytes())))
}

fn collect_files(root: &Path, path: &Path, out: &mut BTreeSet<String>) -> Result<(), String> {
    if path.is_file() {
        let p = path.strip_prefix(root).unwrap_or(path);
        let rel = p.to_string_lossy().replace('\\', "/");
        let h_ok = "crates/tr-harness/Cargo.toml|crates/tr-harness/src/main.rs|crates/tr-harness/src/lib.rs";
        if !rel.starts_with("crates/tr-harness/") || h_ok.split('|').any(|k| k == rel) {
            out.insert(rel);
        }
        return Ok(());
    }
    for ent in fs::read_dir(path).map_err(se)? {
        let ent = ent.map_err(se)?;
        if !matches!(
            ent.file_name().to_str(),
            Some(".git" | "target" | "__pycache__")
        ) {
            collect_files(root, &ent.path(), out)?;
        }
    }
    Ok(())
}

pub(crate) fn extract_elf_needed(b: &[u8]) -> Result<Vec<String>, String> {
    if b.get(..6) != Some(&[0x7f, b'E', b'L', b'F', 2, 1]) {
        return Err("not LE ELF64".into());
    }
    let u = |o: usize, n: usize| le(b, o, n).map(|x| x as usize);
    let (shoff, shent, shnum) = (u(0x28, 8)?, u(0x3a, 2)?, u(0x3c, 2)?);
    let mut out = Vec::new();
    for idx in 0..shnum {
        let off = shoff
            .checked_add(idx.checked_mul(shent).ok_or("sh")?)
            .ok_or("sh")?;
        if u(off + 4, 4)? != 6 {
            continue;
        }
        let (d_off, d_sz, link) = (u(off + 24, 8)?, u(off + 32, 8)?, u(off + 40, 4)?);
        let sh = shoff
            .checked_add(link.checked_mul(shent).ok_or("str")?)
            .ok_or("str")?;
        let (so, ss) = (u(sh + 24, 8)?, u(sh + 32, 8)?);
        let dynstr = b.get(so..so.saturating_add(ss)).ok_or("dynstr")?;
        for pos in (0..d_sz).step_by(16).take_while(|p| p + 16 <= d_sz) {
            let tag = u(d_off + pos, 8)?;
            if tag == 0 {
                break;
            }
            if tag == 1 {
                let tail = dynstr.get(u(d_off + pos + 8, 8)?..).ok_or("DT_NEEDED")?;
                let end = tail.iter().position(|&c| c == 0).ok_or("unterminated")?;
                out.push(
                    std::str::from_utf8(tail.get(..end).ok_or("dt")?)
                        .map_err(se)?
                        .to_owned(),
                );
            }
        }
    }
    Ok(out)
}

pub(crate) fn validate_needed_libs(libs: &[String]) -> Result<(), String> {
    if libs.is_empty() {
        return Err("no DT_NEEDED entries found".into());
    }
    for lib in libs {
        let ok = matches!(lib.as_str(), "libc.so.6" | "libm.so.6" | "libgcc_s.so.1")
            || (lib.starts_with("ld-linux-") && lib.contains(".so."));
        if !ok {
            return Err(format!("disallowed DT_NEEDED `{lib}`"));
        }
    }
    Ok(())
}

pub(crate) fn validate_image_inspect(raw: &str) -> Result<String, String> {
    let v: Value = serde_json::from_str(raw).map_err(se)?;
    let bytes = v.get("Size").and_then(Value::as_u64).ok_or("Size")?;
    if bytes > MAX_IMAGE_BYTES {
        return Err(format!("image > 96 MiB ({bytes} bytes)"));
    }
    if v.pointer("/Config/User").and_then(Value::as_str) != Some("1000:1000") {
        return Err("User != 1000:1000".into());
    }
    let labels = v
        .pointer("/Config/Labels")
        .and_then(Value::as_object)
        .ok_or("Labels")?;
    for req in LABELS.split('|') {
        let (k, want) = req.split_once('=').ok_or("label")?;
        let got = labels.get(k).and_then(Value::as_str).unwrap_or("");
        if got.is_empty() || (!want.is_empty() && got != want) {
            return Err(format!("bad label `{k}`"));
        }
    }
    let arch = v.get("Architecture").and_then(Value::as_str);
    Ok(arch.unwrap_or("amd64").to_owned())
}

fn le(b: &[u8], off: usize, n: usize) -> Result<u64, String> {
    let s = b.get(off..off + n).ok_or("elf oob")?;
    Ok(match n {
        2 => u64::from(u16::from_le_bytes(<[u8; 2]>::try_from(s).map_err(se)?)),
        4 => u64::from(u32::from_le_bytes(<[u8; 4]>::try_from(s).map_err(se)?)),
        _ => u64::from_le_bytes(<[u8; 8]>::try_from(s).map_err(se)?),
    })
}

fn git_meta(root: &Path) -> (String, &'static str) {
    let c = run_spec(root, "git", "rev-parse|HEAD")
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".into());
    let d = match run_spec(root, "git", "status|--porcelain") {
        Ok(s) if s.is_empty() => "false",
        Ok(_) => "true",
        Err(_) => "unknown",
    };
    (c, d)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn synth_elf(libs: &str) -> Vec<u8> {
        let (mut ds, mut dy) = (vec![0u8], Vec::new());
        for lib in libs.split('|').filter(|s| !s.is_empty()) {
            dy.extend_from_slice(&1u64.to_le_bytes());
            dy.extend_from_slice(&(ds.len() as u64).to_le_bytes());
            ds.extend_from_slice(lib.as_bytes());
            ds.push(0);
        }
        dy.extend_from_slice(&[0u8; 16]);
        let (doff, soff, sh) = (64usize, 64 + dy.len(), 64 + dy.len() + ds.len());
        let mut buf = vec![0u8; sh + 3 * 64];
        buf.splice(..6, [0x7f, b'E', b'L', b'F', 2, 1]);
        buf.splice(0x28..0x30, (sh as u64).to_le_bytes());
        buf.splice(0x3a..0x3c, 64u16.to_le_bytes());
        buf.splice(0x3c..0x3e, 3u16.to_le_bytes());
        buf.splice(doff..soff, dy);
        buf.splice(soff..sh, ds);
        let mut w = |o: usize, v: &[u8]| drop(buf.splice(o..o + v.len(), v.iter().copied()));
        w(sh + 68, &6u32.to_le_bytes());
        w(sh + 88, &(doff as u64).to_le_bytes());
        w(sh + 96, &((soff - doff) as u64).to_le_bytes());
        w(sh + 104, &2u32.to_le_bytes());
        w(sh + 132, &3u32.to_le_bytes());
        w(sh + 152, &(soff as u64).to_le_bytes());
        w(sh + 160, &((sh - soff) as u64).to_le_bytes());
        buf
    }

    #[test]
    fn copy_sources_elf_and_inspect_validation() -> Result<(), String> {
        let dir = env::temp_dir().join(format!("xtask_img_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let _g = TmpDir(dir.clone());
        let wr = |r: &str, s: &str| {
            let p = dir.join(r);
            fs::create_dir_all(p.parent().ok_or("p")?).map_err(se)?;
            fs::write(p, s).map_err(se)
        };
        for (r, s) in [
            ("Cargo.toml", "[workspace]\n"),
            ("crates/tr-harness/Cargo.toml", "ok\n"),
            ("crates/tr-harness/tests/skip.rs", "x\n"),
            (
                "docker/daemon/copy-sources.txt",
                "# c\nCargo.toml\ncrates\n",
            ),
        ] {
            wr(r, s)?;
        }
        let h1 = compute_source_hash(&dir)?;
        wr("crates/tr-harness/tests/skip.rs", "y\n")?;
        assert_eq!(h1, compute_source_hash(&dir)?);
        wr("Cargo.toml", "[workspace]\n# m\n")?;
        assert_ne!(h1, compute_source_hash(&dir)?);
        let ok_libs = "libc.so.6|libm.so.6|libgcc_s.so.1|ld-linux-x86-64.so.2";
        validate_needed_libs(&extract_elf_needed(&synth_elf(ok_libs))?)?;
        for bad in ["", "libssl.so.3", "libcurl.so.4", "libevent-2.1.so.7"] {
            assert!(validate_needed_libs(&extract_elf_needed(&synth_elf(bad))?).is_err());
        }
        let ok = r#"{"Size":90000000,"Architecture":"arm64","Config":{"User":"1000:1000","Labels":{"org.rusty-transmission.git-commit":"a","org.rusty-transmission.git-dirty":"false","org.rusty-transmission.source-hash-file":"/usr/share/doc/transmission/source-hash.txt","org.rusty-transmission.sbom-file":"/usr/share/doc/transmission/sbom.cdx.json","org.opencontainers.image.title":"t","org.opencontainers.image.description":"d","org.opencontainers.image.licenses":"GPL-2.0-only OR GPL-3.0-only","org.opencontainers.image.revision":"a"}}}"#;
        assert_eq!(validate_image_inspect(ok)?, "arm64");
        for (a, b) in [
            ("90000000", "101000000"),
            ("1000:1000", "0:0"),
            ("GPL-2.0-only OR GPL-3.0-only", "MIT"),
        ] {
            assert!(validate_image_inspect(&ok.replace(a, b)).is_err());
        }
        assert_eq!(target_platform(None)?, "linux/amd64");
        let arm = target_platform(Some("linux/arm64"))?;
        assert!(arm == "linux/arm64" && target_platform(Some("linux/386")).is_err());
        Ok(())
    }
}
