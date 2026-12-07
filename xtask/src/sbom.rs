use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;
use std::io::Read as _;
use std::path::Path;
use std::process::Command;
use std::{env, fs};

use serde_json::{Value, json};

pub(crate) const DOC_DIR: &str = "/usr/share/doc/transmission";
#[rustfmt::skip]
const INIT: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
#[rustfmt::skip]
const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub(crate) fn se(e: impl Display) -> String {
    e.to_string()
}
pub(crate) fn dk(dir: &Path, spec: &str) -> Result<String, String> {
    run_spec(dir, "docker", spec)
}

pub(crate) fn target_image(flag: Option<&str>) -> String {
    let e = env::var("TR_IMAGE").ok().filter(|s| !s.is_empty());
    let f = flag.filter(|s| !s.is_empty()).map(str::to_owned);
    let d = "rusty-transmission/transmission:latest";
    f.or(e).unwrap_or_else(|| d.into())
}

pub(crate) fn sha256_hex(data: &[u8]) -> String {
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&(data.len() as u64).wrapping_mul(8).to_be_bytes());
    let mut h = INIT;
    let (chunks, _) = msg.as_chunks::<64>();
    for chunk in chunks {
        let mut w = [0u32; 64];
        let (words, _) = chunk.as_chunks::<4>();
        for (d, &s) in w.iter_mut().zip(words) {
            *d = u32::from_be_bytes(s);
        }
        for i in 16..64usize {
            let g = |o: usize| w.get(i.wrapping_sub(o)).copied().unwrap_or(0);
            let s0 = g(15).rotate_right(7) ^ g(15).rotate_right(18) ^ (g(15) >> 3);
            let s1 = g(2).rotate_right(17) ^ g(2).rotate_right(19) ^ (g(2) >> 10);
            let val = g(16).wrapping_add(s0).wrapping_add(g(7)).wrapping_add(s1);
            if let Some(s) = w.get_mut(i) {
                *s = val;
            }
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for (&k, &wi) in K.iter().zip(w.iter()) {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(k);
            let t1 = t1.wrapping_add(wi);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let t2 = s0.wrapping_add((a & b) ^ (a & c) ^ (b & c));
            (hh, g, f, e, d, c, b, a) = (g, f, e, d.wrapping_add(t1), c, b, a, t1.wrapping_add(t2));
        }
        for (dst, add) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *dst = dst.wrapping_add(add);
        }
    }
    h.into_iter().map(|w| format!("{w:08x}")).collect()
}

const SBOM_SEP: &str = "__XTASK_SBOM__\n";
const HASH_SEP: &str = "__XTASK_HASH__\n";
pub fn run(root: &Path, mut args: impl Iterator<Item = String>) -> Result<(), String> {
    let (mut check, mut tag) = (false, None);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--check" if !check => check = true,
            "--tag" if tag.is_none() => tag = Some(args.next().ok_or("missing --tag")?),
            _ => return Err(format!("unexpected `{arg}`")),
        }
    }
    if check {
        let img = target_image(tag.as_deref());
        let sc = format!(
            "dpkg-query -W '-f=${{binary:Package}}\\t${{Version}}\\t${{Architecture}}\\n' && \
             printf '%s' '{SBOM_SEP}' && cat {DOC_DIR}/sbom.cdx.json && \
             printf '%s' '{HASH_SEP}' && cat {DOC_DIR}/source-hash.txt"
        );
        return std::thread::scope(|s| {
            let eh = s.spawn(|| crate::image::compute_source_hash(root));
            let sp = format!("image|inspect|{img}|--format|{{{{.Architecture}}}}");
            let arch = dk(root, &sp)?;
            let raw = dk(root, &format!("run|--rm|--entrypoint|sh|{img}|-ec|{sc}"))?;
            let (debs, as_, ah) = parse_image_bundle(&raw)?;
            let es = generate_for_arch(root, debs, Some(arch.trim()))?;
            let eh = eh.join().unwrap_or_else(|_| Err("hash panicked".into()))?;
            check_diff(&es, as_, &eh, ah)
        });
    }
    let mut debs = String::new();
    std::io::stdin().read_to_string(&mut debs).map_err(se)?;
    print!("{}", generate_for_arch(root, &debs, None)?);
    Ok(())
}
fn parse_image_bundle(raw: &str) -> Result<(&str, &str, &str), String> {
    let (debs, rest) = raw.split_once(SBOM_SEP).ok_or("sbom marker")?;
    let (sbom, hash) = rest.split_once(HASH_SEP).ok_or("hash marker")?;
    Ok((debs, sbom, hash))
}
pub(crate) fn image_arch_and_debs(root: &Path, img: &str) -> Result<(String, String), String> {
    let sp_a = format!("image|inspect|{img}|--format|{{{{.Architecture}}}}");
    let f = "-f=${binary:Package}\\t${Version}\\t${Architecture}\\n";
    let sp_d = format!("run|--rm|--entrypoint|dpkg-query|{img}|-W|{f}");
    Ok((dk(root, &sp_a)?, dk(root, &sp_d)?))
}
pub(crate) fn generate_for_arch(
    root: &Path,
    debs: &str,
    arch: Option<&str>,
) -> Result<String, String> {
    let mut da = debs.lines().filter_map(|l| l.split('\t').nth(2));
    let da = da.find(|a| matches!(*a, "amd64" | "arm64"));
    let tgt = match arch.or(da).unwrap_or(env::consts::ARCH) {
        "amd64" | "x86_64" => "x86_64-unknown-linux-gnu",
        "arm64" | "aarch64" => "aarch64-unknown-linux-gnu",
        other => return Err(format!("unsupported arch `{other}`")),
    };
    let sp = format!("metadata|--offline|--locked|--format-version|1|--filter-platform|{tgt}");
    let meta = run_spec(root, "cargo", &sp)?;
    let lock = fs::read_to_string(root.join("Cargo.lock")).map_err(se)?;
    build_sbom_json(&meta, &lock, debs)
}
pub(crate) fn check_diff(es: &str, as_: &str, eh: &str, ah: &str) -> Result<(), String> {
    (eh == ah).then_some(()).ok_or("source-hash.txt mismatch")?;
    (es == as_)
        .then_some(())
        .ok_or_else(|| "sbom.cdx.json mismatch".into())
}
pub(crate) fn run_spec(cwd: &Path, bin: &str, spec: &str) -> Result<String, String> {
    let mut c = Command::new(bin);
    let out = c.current_dir(cwd).args(spec.split('|')).output();
    let out = out.map_err(se)?;
    if !out.status.success() {
        let e = String::from_utf8_lossy(&out.stderr);
        return Err(format!("{bin} failed: {e}"));
    }
    String::from_utf8(out.stdout).map_err(se)
}
fn gs<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    v.get(k).and_then(Value::as_str)
}
fn ga<'a>(v: &'a Value, k: &str) -> Option<&'a Vec<Value>> {
    v.get(k).and_then(Value::as_array)
}
pub(crate) fn build_sbom_json(
    meta_json: &str,
    lock_text: &str,
    debs_tsv: &str,
) -> Result<String, String> {
    let meta: Value = serde_json::from_str(meta_json).map_err(se)?;
    let locks = parse_cargo_lock(lock_text);
    let ps = ga(&meta, "packages").ok_or("pkgs")?;
    let pkgs: BTreeMap<_, _> = ps.iter().filter_map(|p| Some((gs(p, "id")?, p))).collect();
    let mut deps: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let nodes = meta.pointer("/resolve/nodes").and_then(Value::as_array);
    for node in nodes.ok_or("nodes")? {
        let nid = gs(node, "id").ok_or("id")?;
        let pkg = pkgs.get(nid).copied();
        let is_norm = |k: &Value| k.get("kind").is_some_and(Value::is_null);
        let nm = |d: &Value| gs(d, "pkg").and_then(|i| gs(pkgs.get(i)?, "name"));
        let ok = |d: &Value| {
            let act = pkg.zip(nm(d));
            let act = act.is_none_or(|(p, n)| crate::audit::edge_active(p, node, n));
            act && ga(d, "dep_kinds").is_none_or(|k| k.is_empty() || k.iter().any(is_norm))
        };
        let ds = ga(node, "deps").into_iter().flatten();
        let set = ds.filter(|d| ok(d)).filter_map(|d| gs(d, "pkg")).collect();
        deps.insert(nid, set);
    }
    let is_root = |p: &Value| {
        gs(p, "name") == Some("transmission-daemon") && p.get("source").is_none_or(Value::is_null)
    };
    let roots: BTreeSet<_> = pkgs
        .iter()
        .filter_map(|(&i, p)| is_root(p).then_some(i))
        .collect();
    if roots.is_empty() {
        return Err("missing transmission-daemon root".into());
    }
    let (mut seen, mut stack) = (BTreeSet::new(), roots.iter().copied().collect::<Vec<_>>());
    while let Some(id) = stack.pop() {
        if seen.insert(id)
            && let Some(ds) = deps.get(id)
        {
            stack.extend(ds.iter().copied());
        }
    }
    let (mut comps, mut dep_list) = (Vec::new(), Vec::new());
    for &id in &seen {
        let p = pkgs.get(id).ok_or("pkg")?;
        let (nm, ver) = (gs(p, "name").ok_or("nm")?, gs(p, "version").ok_or("ver")?);
        let ty = if roots.contains(id) {
            "application"
        } else {
            "library"
        };
        let mut c = json!({ "type": ty, "bom-ref": id, "name": nm, "version": ver });
        if let Some(m) = c.as_object_mut() {
            if let Some(src) = gs(p, "source") {
                m.insert("purl".into(), json!(format!("pkg:cargo/{nm}@{ver}")));
                if let Some(h) = locks.get(&(nm, ver, src)) {
                    m.insert("hashes".into(), json!([{"alg":"SHA-256","content":h}]));
                }
            }
            if let Some(l) = gs(p, "license") {
                let ex = (!l.contains(' ') && l.contains('/')).then(|| l.replace('/', " OR "));
                let exp = ex.as_deref().unwrap_or(l);
                m.insert("licenses".into(), json!([{"expression": exp}]));
            }
        }
        comps.push(c);
        let ds = deps.get(id).into_iter().flatten().copied();
        let refs: Vec<_> = ds.filter(|d| seen.contains(d)).collect();
        dep_list.push(json!({ "ref": id, "dependsOn": refs }));
    }
    let mut debs = BTreeSet::new();
    for line in debs_tsv.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let mut c = line.split('\t');
        let (Some(nm), Some(ver), Some(arch), None) = (c.next(), c.next(), c.next(), c.next())
        else {
            return Err(format!("bad deb: `{line}`"));
        };
        debs.insert((nm, arch, ver));
    }
    for (nm, arch, ver) in debs {
        let bref = format!("deb:{nm}:{arch}");
        comps.push(json!({ "type": "library", "bom-ref": bref, "name": nm, "version": ver, "purl": format!("pkg:deb/debian/{nm}@{ver}?arch={arch}") }));
        dep_list.push(json!({ "ref": bref, "dependsOn": [] }));
    }
    let doc = json!({ "bomFormat": "CycloneDX", "specVersion": "1.5", "version": 1, "components": comps, "dependencies": dep_list });
    let json = serde_json::to_string_pretty(&doc).map_err(se)?;
    Ok(format!("{json}\n"))
}

fn parse_cargo_lock(lock: &str) -> BTreeMap<(&str, &str, &str), &str> {
    let mut map = BTreeMap::new();
    for blk in lock.split("[[package]]").skip(1) {
        let f = ["name", "version", "source", "checksum"].map(|k| {
            blk.lines().map(str::trim).find_map(|l| {
                let (lk, rv) = l.split_once('=')?;
                (lk.trim() == k).then(|| rv.trim().trim_matches('"'))
            })
        });
        if let [Some(n), Some(v), Some(s), Some(c)] = f {
            map.insert((n, v, s), c);
        }
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sha256_vectors_and_cyclonedx_determinism() -> Result<(), String> {
        let v0 = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        let v1 = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert!(sha256_hex(b"") == v0 && sha256_hex(b"abc") == v1);
        assert_eq!(sha256_hex(&[b'a'; 130]).len(), 64);
        let meta = r#"{"packages":[{"id":"d","name":"transmission-daemon","version":"0.1.0","source":null,"license":"GPL-2.0-only OR GPL-3.0-only"},{"id":"l","name":"log","version":"0.4.35","source":"r","license":"MIT/Apache-2.0","dependencies":[{"name":"ring","kind":null,"optional":true}],"features":{"alloc":["ring?/alloc"]}},{"id":"r","name":"ring","version":"0.17.14","source":"r","license":"ISC"},{"id":"x","name":"devonly","version":"1.0.0","source":"r","license":"MIT"}],"resolve":{"nodes":[{"id":"d","deps":[{"pkg":"l","dep_kinds":[{"kind":null}]},{"pkg":"x","dep_kinds":[{"kind":"dev"}]}]},{"id":"l","features":["alloc"],"deps":[{"pkg":"r","dep_kinds":[{"kind":null}]}]},{"id":"r","deps":[]},{"id":"x","deps":[]}]}}"#;
        let lock = "[[package]]\nname = \"log\"\nversion = \"0.4.35\"\nsource = \"r\"\nchecksum = \"deadbeef\"\n";
        let a = build_sbom_json(meta, lock, "tz\t1\tall\nlibc6\t2\tamd64\n")?;
        let b = build_sbom_json(meta, lock, "libc6\t2\tamd64\ntz\t1\tall\n")?;
        let v: Value = serde_json::from_str(&a).map_err(se)?;
        assert!(a == b && gs(&v, "bomFormat") == Some("CycloneDX"));
        assert!(gs(&v, "specVersion") == Some("1.5") && v.get("serialNumber").is_none());
        assert!(ga(&v, "components").map(Vec::len) == Some(4) && !a.contains("devonly"));
        assert!(!a.contains("\"ring\"") && a.contains("MIT OR Apache-2.0"));
        assert!(a.contains("deadbeef"));
        check_diff(&a, &b, "abc\n", "abc\n")?;
        assert!(check_diff(&a, &format!("{b} "), "abc\n", "abc\n").is_err());
        assert!(check_diff(&a, &b, "abc\n", "abd\n").is_err());
        let got = parse_image_bundle("d\n__XTASK_SBOM__\ns\n__XTASK_HASH__\nh\n")?;
        assert!(got == ("d\n", "s\n", "h\n") && parse_image_bundle("bad").is_err());
        Ok(())
    }
}
