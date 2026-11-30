use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::{fmt::Display, fs, process::Command};
const ALLOW: &str = "adler2|base64|bytes|crypto-bigint|http|http-body-util|httparse|hyper|hyper-util|log|memoffset|miniz_oxide|nix|rustls|rustls-graviola|rustls-pki-types|rustls-webpki|serde|serde_json|sha1|sha2|subtle|thiserror|tokio|tokio-rustls|tr-codec|tr-engine|tr-harness|transmission-daemon";
struct Tmp(PathBuf);
impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn mktmp() -> Result<Tmp, String> {
    let t = std::time::UNIX_EPOCH.elapsed().map_or(0, |x| x.as_nanos());
    let p = std::env::temp_dir().join(format!("xa-{}-{t}", std::process::id()));
    fs::create_dir(&p).map(|()| Tmp(p)).map_err(se)
}
fn se(e: impl Display) -> String {
    e.to_string()
}
fn unq(s: &str) -> &str {
    s.trim().trim_matches(['"', '\''])
}
pub fn run(root: &Path) -> Result<(), String> {
    let mut ps = vec![root.join("Cargo.toml"), root.join("xtask/Cargo.toml")];
    if let Ok(es) = fs::read_dir(root.join("crates")) {
        ps.extend(es.flatten().map(|e| e.path().join("Cargo.toml")));
    }
    ps.sort();
    for p in ps.into_iter().filter(|p| p.is_file()) {
        let r = p.strip_prefix(root).unwrap_or(&p).to_string_lossy();
        check_manifest_str(&r, &fs::read_to_string(&p).map_err(se)?)?;
    }
    let cfg = fs::read_to_string(root.join(".cargo/config.toml"));
    if !(root.join("Cargo.lock").exists() && cfg.is_ok_and(|s| s.contains("vendored-sources"))) {
        println!("audit: pre-lock manifests ok");
        return Ok(());
    }
    let tmp = mktmp()?;
    let adv = tmp.0.join("advisory-db-3157b0e258782691");
    copy_skip_git(&root.join("tools/advisory-db"), &adv)?;
    let a = adv.to_str().ok_or("utf8")?;
    for c in "init|-q|-b|main;add|-A;-c|user.name=ci|-c|user.email=ci@localhost|commit|-qm|x;remote|add|origin|{};fetch|-q|origin|main".split(';') {
        sh(&adv, "git", c, a)?;
    }
    let deny = tmp.0.join("deny.toml");
    let raw = fs::read_to_string(root.join("deny.toml")).map_err(se)?;
    fs::write(&deny, rewrite_deny_db_path(&raw, &tmp.0)?).map_err(se)?;
    let dc = "deny|--config|{}|--offline|--locked|check|advisories|bans|licenses";
    sh(root, "cargo", dc, deny.to_str().ok_or("utf8")?)?;
    let mc = "metadata|--format-version|1|--locked|--offline|--filter-platform|{}";
    let mut dirs = HashSet::new();
    for t in "x86_64-unknown-linux-gnu|aarch64-unknown-linux-gnu".split('|') {
        let js: Value = serde_json::from_str(&sh(root, "cargo", mc, t)?).map_err(se)?;
        dirs.extend(check_metadata_json(&js, t)?);
    }
    let w = inventory_lock_windows_sys(&fs::read_to_string(root.join("Cargo.lock")).map_err(se)?);
    println!("audit: Cargo.lock windows-sys = {w:?}");
    if root.join("vendor").is_dir() && count_vendor_unsafe(&dirs)? > 5500 {
        return Err("vendor unsafe > 5500".into());
    }
    Ok(())
}
fn sh(dir: &Path, p: &str, spec: &str, arg: &str) -> Result<String, String> {
    let args = spec.split('|').map(|s| if s == "{}" { arg } else { s });
    let mut c = Command::new(p);
    c.current_dir(dir).args(args);
    let o = c.output().map_err(se)?;
    if o.status.success() {
        return Ok(String::from_utf8_lossy(&o.stdout).into());
    }
    Err(format!("{p}: {}", String::from_utf8_lossy(&o.stderr)))
}
fn copy_skip_git(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(se)?;
    for e in fs::read_dir(src).map_err(se)? {
        let e = e.map_err(se)?;
        let (ft, to) = (e.file_type().map_err(se)?, dst.join(e.file_name()));
        match (e.file_name() == ".git", ft.is_dir(), ft.is_file()) {
            (false, true, _) => copy_skip_git(&e.path(), &to)?,
            (false, false, true) => drop(fs::copy(e.path(), &to).map_err(se)?),
            _ => {}
        }
    }
    Ok(())
}
fn rewrite_deny_db_path(deny: &str, tmp: &Path) -> Result<String, String> {
    let esc = tmp.display().to_string().replace('\\', "\\\\");
    let new = format!("db-path = \"{esc}\"");
    let (mut ok, mut out) = (false, String::new());
    for l in deny.lines() {
        let (k, _) = l.split_once('=').unwrap_or(("", ""));
        let hit = k.trim() == "db-path";
        ok |= hit;
        out.push_str(&format!("{}\n", if hit { &new } else { l }));
    }
    ok.then_some(out)
        .ok_or_else(|| "deny.toml missing db-path".into())
}
fn check_manifest_str(rel: &str, text: &str) -> Result<(), String> {
    let (mut st, mut dep) = (String::new(), 0i32);
    for l in text.lines() {
        let (mut d, mut q, mut esc, mut end) = (0i32, '\0', false, l.len());
        for (i, c) in l.char_indices() {
            match (esc, q, c) {
                (true, _, _) => esc = false,
                (_, '"', '\\') => esc = true,
                (_, x, y) if x == y => q = '\0',
                (_, '\0', '#') if end == l.len() => end = i,
                (_, '\0', '"' | '\'') if end == l.len() => q = c,
                (_, '\0', '[' | '{') if end == l.len() => d += 1,
                (_, '\0', ']' | '}') if end == l.len() => d -= 1,
                _ => {}
            }
        }
        let t = l.get(..end).unwrap_or(l).trim();
        if !t.is_empty() {
            st.push_str(&format!("{}{t}", if dep > 0 { " " } else { "\n" }));
            dep = (dep + d).max(0);
        }
    }
    let (mut in_d, mut sub) = (false, None);
    let ok = |p: &str, rt: bool| match (ALLOW.split('|').any(|a| a == p), p == "tokio" && rt) {
        (false, _) => Err(format!("{rel}: disallowed `{p}`")),
        (_, true) => Err(format!("{rel}: tokio rt-multi-thread")),
        _ => Ok(()),
    };
    let rt_f = |v: &str| v.contains("\"rt-multi-thread\"") || v.contains("'rt-multi-thread'");
    let ds = "dependencies|dev-dependencies|build-dependencies";
    let ks = ".dependencies|.dev-dependencies|.build-dependencies";
    for s in st.lines() {
        if s.contains("\"tokio/rt-multi-thread\"") || s.contains("'tokio/rt-multi-thread'") {
            return Err(format!("{rel}: tokio/rt-multi-thread"));
        }
        if let Some(h) = s.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
            sub.take().map_or(Ok(()), |(p, rt)| ok(p, rt))?;
            let mut t = h.trim().strip_prefix("workspace.").unwrap_or(h.trim());
            if let Some(r) = t.strip_prefix("target.") {
                let f = |d| r.get(r.find(d)? + 1..);
                t = ks.split('|').find_map(f).unwrap_or("");
            }
            let (sec, k) = t.split_once('.').unwrap_or((t, ""));
            let d = ds.split('|').any(|x| x == sec);
            in_d = d && k.is_empty();
            sub = (d && !k.is_empty() && !k.contains('.')).then(|| (unq(k), false));
        } else if let Some((lhs, rhs)) = s.split_once('=') {
            let (k, v) = (lhs.trim(), rhs.trim());
            if let Some((pkg, rt)) = &mut sub {
                *pkg = if unq(k) == "package" { unq(v) } else { *pkg };
                *rt |= unq(k) == "features" && rt_f(v);
            } else if in_d {
                let (a, r) = k.split_once('.').unwrap_or((k, ""));
                let mut p = (unq(r) == "package").then(|| unq(v));
                if r.is_empty() && v.starts_with('{') {
                    let tail = v.split("package").nth(1);
                    let eq = tail.and_then(|x| x.trim_start().strip_prefix('='));
                    p = eq.and_then(|x| x.split([',', '}']).next()).map(unq);
                }
                ok(p.unwrap_or(unq(a)), rt_f(v))?;
            }
        }
    }
    sub.map_or(Ok(()), |(p, rt)| ok(p, rt))
}
fn arr<'a>(v: Option<&'a Value>, k: &str) -> Result<&'a Vec<Value>, String> {
    v.and_then(|x| x.get(k)?.as_array()).ok_or_else(|| k.into())
}
fn gs<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}
fn check_metadata_json(val: &Value, tgt: &str) -> Result<HashSet<PathBuf>, String> {
    let pkgs = arr(Some(val), "packages")?;
    let mems = arr(Some(val), "workspace_members")?;
    let nodes = arr(val.get("resolve"), "nodes")?;
    let pmap: HashMap<_, _> = pkgs.iter().map(|p| (gs(p, "id"), p)).collect();
    let nmap: HashMap<_, _> = nodes.iter().map(|n| (gs(n, "id"), n)).collect();
    let ext = |p: &Value| p.get("source").is_some_and(|s| !s.is_null());
    let ban = "cc|cmake|pkg-config|bindgen|aws-lc-rs|ring";
    let mut stack: Vec<&str> = mems.iter().filter_map(Value::as_str).collect();
    let nm = |id: &str| pmap.get(id).map_or("", |p| gs(p, "name"));
    let keep = |id: &&str| !matches!(nm(id), "xtask" | "tr-harness");
    if stack.iter().any(keep) {
        stack.retain(keep);
    }
    let ok = |k: &Value| k.get("kind").is_some_and(|v| v.is_null() || v == "build");
    let (mut seen, mut count, mut dirs) = (HashSet::new(), 0usize, HashSet::new());
    while let Some(id) = stack.pop() {
        if seen.insert(id) {
            if let Some(p) = pmap.get(id).copied().filter(|p| ext(p)) {
                let k = gs(p, "name");
                let bad = k == "windows-sys" || k.ends_with("-sys") || !gs(p, "links").is_empty();
                if bad || ban.split('|').any(|b| b == k) {
                    return Err(format!("audit({tgt}): `{k}`"));
                }
                count += 1;
                let mp = Path::new(gs(p, "manifest_path"));
                if let Some(d) = mp.parent().filter(|x| !x.as_os_str().is_empty()) {
                    dirs.insert(d.to_path_buf());
                }
            }
            for d in arr(nmap.get(id).copied(), "deps").into_iter().flatten() {
                if arr(Some(d), "dep_kinds").is_ok_and(|ks| ks.iter().any(ok)) {
                    stack.extend(d.get("pkg").and_then(Value::as_str));
                }
            }
        }
    }
    (count <= 68)
        .then_some(dirs)
        .ok_or_else(|| format!("audit({tgt}): {count} > 68"))
}
fn inventory_lock_windows_sys(lock: &str) -> Vec<String> {
    lock.split("[[package]]")
        .filter(|b| b.lines().any(|l| l.trim() == "name = \"windows-sys\""))
        .filter_map(|b| b.lines().find_map(|l| l.trim().strip_prefix("version = ")))
        .map(|v| unq(v).into())
        .collect()
}
fn count_vendor_unsafe(dirs: &HashSet<PathBuf>) -> Result<usize, String> {
    let (mut tot, sep) = (0usize, |c: char| !c.is_ascii_alphanumeric() && c != '_');
    let mut stack: Vec<PathBuf> = dirs.iter().filter(|d| d.is_dir()).cloned().collect();
    while let Some(dir) = stack.pop() {
        for e in fs::read_dir(&dir).map_err(se)? {
            let e = e.map_err(se)?;
            let (ft, p) = (e.file_type().map_err(se)?, e.path());
            let n = p.file_name().and_then(|x| x.to_str()).unwrap_or("");
            if ft.is_dir() && !matches!(n, "tests" | "benches" | "examples") {
                stack.push(p);
            } else if ft.is_file() && p.extension().is_some_and(|x| x == "rs") {
                let mut blk = 0usize;
                for l in String::from_utf8_lossy(&fs::read(&p).map_err(se)?).lines() {
                    let (mut code, mut it) = (String::new(), l.chars().peekable());
                    while let Some(c) = it.next() {
                        match (blk > 0, c) {
                            (true, '/') if it.next_if_eq(&'*').is_some() => blk += 1,
                            (true, '*') if it.next_if_eq(&'/').is_some() => blk -= 1,
                            (true, _) => {}
                            (false, '/') if it.peek() == Some(&'/') => break,
                            (false, '/') if it.next_if_eq(&'*').is_some() => blk += 1,
                            _ => code.push(c),
                        }
                    }
                    tot += usize::from(code.split(sep).any(|t| t == "unsafe"));
                }
            }
        }
    }
    Ok(tot)
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audit_checks() -> Result<(), String> {
        let ok = "[dependencies]\nserde=\"1\"\ntokio={features=[\"rt\"]}\n[target.'cfg(unix)'.dependencies]\nnix=\"0.31\"\n[dependencies.j]\npackage=\"serde_json\"\n";
        assert!(check_manifest_str("ok", ok).is_ok());
        for b in "[dependencies]\nchrono=\"0.4\"|[dependencies]\ntokio={features=[\"rt-multi-thread\"]}|[dependencies.tokio]\nfeatures=[\"rt-multi-thread\"]|[workspace.dependencies.tokio]\nfeatures=[\"rt-multi-thread\"]|[features]\nmt=[\"tokio/rt-multi-thread\"]".split('|') {
            assert!(check_manifest_str("bad", b).is_err());
        }
        let j = |nm: &str, lnk: &str, k: &str| -> Result<HashSet<PathBuf>, String> {
            let v: Value = serde_json::from_str(&format!(r#"{{"packages":[{{"id":"a","name":"tr-engine"}},{{"id":"d","name":"{nm}","source":"r","links":{lnk},"manifest_path":"/v/{nm}/C"}}],"workspace_members":["a"],"resolve":{{"nodes":[{{"id":"a","deps":[{{"pkg":"d","dep_kinds":[{{"kind":{k}}}]}}]}}]}}}}"#)).map_err(se)?;
            check_metadata_json(&v, "x")
        };
        assert!(j("serde", "null", "null")?.contains(Path::new("/v/serde")));
        assert!(j("ring", "null", "\"dev\"")?.is_empty());
        assert!(j("cc", "null", "\"build\"").is_err() && j("foo-sys", "null", "null").is_err());
        assert!(j("windows-sys", "null", "null").is_err() && j("foo", "\"ssl\"", "null").is_err());
        let u: Value = serde_json::from_str(r#"{"packages":[{"id":"a","name":"tr-engine"},{"id":"z","name":"ring","source":"r"}],"workspace_members":["a"],"resolve":{"nodes":[{"id":"a","deps":[]},{"id":"z","deps":[]}]}}"#).map_err(se)?;
        assert!(check_metadata_json(&u, "x")?.is_empty());
        let big = |n: usize| -> Result<Value, String> {
            let (mut ps, mut ds) = (String::new(), String::new());
            for i in 0..n {
                let c = if i > 0 { "," } else { "" };
                ps += &format!(r#",{{"id":"d{i}","name":"d{i}","source":"r"}}"#);
                ds += &format!(r#"{c}{{"pkg":"d{i}","dep_kinds":[{{"kind":null}}]}}"#);
            }
            serde_json::from_str(&format!(r#"{{"packages":[{{"id":"a","name":"tr-engine"}}{ps}],"workspace_members":["a"],"resolve":{{"nodes":[{{"id":"a","deps":[{ds}]}}]}}}}"#)).map_err(se)
        };
        assert!(check_metadata_json(&big(68)?, "x").is_ok());
        assert!(check_metadata_json(&big(69)?, "x").is_err());
        let lk = "[[package]]\nname = \"windows-sys\"\nversion = \"0.59.0\"\n";
        assert_eq!(inventory_lock_windows_sys(lk), ["0.59.0"]);
        let tmp = mktmp()?;
        for x in "ok/src|// unsafe\n/* unsafe */\nlet unsafe_var = 1;\nunsafe { }\n@inactive/src|unsafe {}\n@ok/tests|unsafe {}\n".split('@') {
            if let Some((d, b)) = x.split_once('|') { fs::create_dir_all(tmp.0.join(d)).map_err(se)?; fs::write(tmp.0.join(d).join("lib.rs"), b).map_err(se)?; }
        }
        let dirs = HashSet::from([tmp.0.join("ok"), tmp.0.join("missing")]);
        assert_eq!(count_vendor_unsafe(&dirs)?, 1);
        let rw = rewrite_deny_db_path("db-path = \"x\"\n", Path::new("C:\\tmp\\d"))?;
        assert_eq!(rw, "db-path = \"C:\\\\tmp\\\\d\"\n");
        Ok(())
    }
}
