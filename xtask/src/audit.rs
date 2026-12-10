use crate::sbom::se;
use crate::{TmpDir, temp_root::unique_temp_root};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::{fs, process::Command};
const ALLOW: &str = "adler2|base64|bytes|crypto-bigint|http|http-body-util|httparse|hyper|hyper-util|log|memoffset|miniz_oxide|nix|rustls|rustls-graviola|rustls-pki-types|rustls-webpki|serde|serde_json|sha1|sha2|subtle|thiserror|tokio|tokio-rustls|tr-codec|tr-engine|tr-harness|transmission-daemon";
fn mktmp() -> Result<TmpDir, String> {
    let p = unique_temp_root("xa");
    fs::create_dir(&p).map(|()| TmpDir(p)).map_err(se)
}
fn unq(s: &str) -> &str {
    s.trim().trim_matches(['"', '\''])
}
type DenyCheck<'a> = (&'a Path, Option<&'a Path>);
pub fn run(root: &Path) -> Result<(), String> {
    run_with_extra_deny(root, &[])
}
pub(crate) fn run_with_extra_deny(root: &Path, extra: &[DenyCheck<'_>]) -> Result<(), String> {
    let mut ps = vec![root.join("Cargo.toml"), root.join("xtask/Cargo.toml")];
    let cr = fs::read_dir(root.join("crates")).into_iter().flatten();
    ps.extend(cr.flatten().map(|e| e.path().join("Cargo.toml")));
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
    let root_deny = root.join("deny.toml");
    let mut batch = vec![(root_deny.as_path(), None)];
    batch.extend_from_slice(extra);
    run_deny_batch(root, &batch)?;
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
pub(crate) fn run_deny_batch(root: &Path, checks: &[DenyCheck<'_>]) -> Result<(), String> {
    let tmp = mktmp()?;
    let adv = tmp.0.join("advisory-db-3157b0e258782691");
    copy_skip_git(&root.join("tools/advisory-db"), &adv)?;
    let a = adv.to_str().ok_or("utf8")?;
    for c in "init|-q|-b|main;add|-A;-c|user.name=ci|-c|user.email=ci@localhost|commit|-qm|x;remote|add|origin|{};fetch|-q|origin|main".split(';') {
        sh(&adv, "git", c, a)?;
    }
    let flags = "--offline|--locked|check|advisories|bans|licenses|sources";
    for (idx, (deny_toml, mf)) in checks.iter().enumerate() {
        let deny = tmp.0.join(format!("deny-{idx}.toml"));
        let raw = fs::read_to_string(deny_toml).map_err(se)?;
        fs::write(&deny, rewrite_deny_db_path(&raw, &tmp.0)?).map_err(se)?;
        let mut c = Command::new("cargo");
        let a = mf.iter().flat_map(|&m| [Path::new("--manifest-path"), m]);
        let st = c.current_dir(root).arg("deny").args(a).arg("--config");
        let st = st.arg(deny).args(flags.split('|')).status().map_err(se)?;
        let err = || format!("cargo deny: {st}");
        st.success().then_some(()).ok_or_else(err)?;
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
    let (new, mut ok, mut out) = (format!("db-path = \"{esc}\""), false, String::new());
    for l in deny.lines() {
        let hit = l.split_once('=').map_or("", |x| x.0).trim() == "db-path";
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
    let rt_ks = "\"rt-multi-thread\"|'rt-multi-thread'|\"full\"|'full'";
    let rt_f = |v: &str| rt_ks.split('|').any(|f| v.contains(f));
    let tk_ks = "\"tokio/rt-multi-thread\"|'tokio/rt-multi-thread'|\"tokio/full\"|'tokio/full'";
    let ds = "dependencies|dev-dependencies|build-dependencies";
    let ks = ".dependencies|.dev-dependencies|.build-dependencies";
    for s in st.lines() {
        if tk_ks.split('|').any(|f| s.contains(f)) {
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
                let ip = (r.is_empty() && v.starts_with('{')).then(|| inline_table_pkg(v));
                let p = ip
                    .flatten()
                    .or_else(|| (unq(r) == "package").then(|| unq(v)));
                ok(p.unwrap_or(unq(a)), rt_f(v))?;
            }
        }
    }
    sub.map_or(Ok(()), |(p, rt)| ok(p, rt))
}
fn inline_table_pkg(v: &str) -> Option<&str> {
    let body = v.strip_prefix('{')?.strip_suffix('}')?;
    let (mut dep, mut q, mut esc, mut start) = (0usize, '\0', false, 0usize);
    let it = body.char_indices().chain([(body.len(), ',')]);
    for (i, c) in it {
        match (esc, q, c) {
            (true, _, _) => esc = false,
            (_, '"', '\\') => esc = true,
            (_, x, y) if x == y => q = '\0',
            (_, '\0', '"' | '\'') => q = c,
            (_, '\0', '[' | '{') => dep += 1,
            (_, '\0', ']' | '}') => dep = dep.saturating_sub(1),
            (_, '\0', ',') if dep == 0 => {
                let kv = body.get(start..i).unwrap_or("").split_once('=');
                if let Some((_, val)) = kv.filter(|(k, _)| unq(k) == "package") {
                    return Some(unq(val));
                }
                start = i + 1;
            }
            _ => {}
        }
    }
    None
}
fn arr<'a>(v: Option<&'a Value>, k: &str) -> Result<&'a Vec<Value>, String> {
    v.and_then(|x| x.get(k)?.as_array()).ok_or_else(|| k.into())
}
fn gs<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}
pub(crate) fn edge_active(p: &Value, n: &Value, dn: &str) -> bool {
    let mut ks = Vec::new();
    for x in arr(Some(p), "dependencies").into_iter().flatten() {
        if gs(x, "name") == dn && x.get("kind").is_some_and(|v| v.is_null() || v == "build") {
            if x.get("optional") != Some(&Value::Bool(true)) {
                return true;
            }
            ks.push(x.get("rename").and_then(Value::as_str).unwrap_or(dn));
        }
    }
    let fs = |v, k| arr(v, k).into_iter().flatten().filter_map(Value::as_str);
    let hit = |k: &str, t: &str| {
        t == k
            || t.strip_prefix("dep:") == Some(k)
            || t.strip_prefix(k).is_some_and(|r| r.starts_with('/'))
    };
    let act = |f| {
        ks.iter()
            .any(|&k| f == k || fs(p.get("features"), f).any(|t| hit(k, t)))
    };
    ks.is_empty() || fs(Some(n), "features").any(act)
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
                let mut fs = arr(nmap.get(id).copied(), "features").into_iter().flatten();
                let mt = k == "tokio" && fs.any(|f| f.as_str() == Some("rt-multi-thread"));
                if bad || mt || ban.split('|').any(|b| b == k) {
                    let sfx = if mt { " rt-multi-thread" } else { "" };
                    return Err(format!("audit({tgt}): `{k}`{sfx}"));
                }
                count += 1;
                let d = Path::new(gs(p, "manifest_path")).parent();
                dirs.extend(d.filter(|x| !x.as_os_str().is_empty()).map(PathBuf::from));
            }
            let pn = pmap.get(id).zip(nmap.get(id));
            for d in arr(nmap.get(id).copied(), "deps").into_iter().flatten() {
                let act = pn.is_none_or(|(p, n)| edge_active(p, n, nm(gs(d, "pkg"))));
                if act && arr(Some(d), "dep_kinds").is_ok_and(|ks| ks.iter().any(ok)) {
                    stack.extend(d.get("pkg").and_then(Value::as_str));
                }
            }
        }
    }
    let msg = || format!("audit({tgt}): {count} > 68");
    (count <= 68).then_some(dirs).ok_or_else(msg)
}
fn inventory_lock_windows_sys(lock: &str) -> Vec<String> {
    let hit = |b: &str| b.lines().any(|l| l.trim() == "name = \"windows-sys\"");
    lock.split("[[package]]")
        .filter(|b| hit(b))
        .filter_map(|b| b.lines().find_map(|l| l.trim().strip_prefix("version = ")))
        .map(|v| unq(v).into())
        .collect()
}
fn count_vendor_unsafe(dirs: &HashSet<PathBuf>) -> Result<usize, String> {
    let (mut tot, sep) = (0usize, |c: char| !c.is_ascii_alphanumeric() && c != '_');
    let has_u = |l: &str| l.split(sep).any(|t| t == "unsafe");
    let mut stack: Vec<PathBuf> = dirs.iter().filter(|d| d.is_dir()).cloned().collect();
    while let Some(dir) = stack.pop() {
        for e in fs::read_dir(&dir).map_err(se)? {
            let e = e.map_err(se)?;
            let (ft, p) = (e.file_type().map_err(se)?, e.path());
            let n = p.file_name().and_then(|x| x.to_str()).unwrap_or("");
            if ft.is_dir() && !matches!(n, "tests" | "benches" | "examples") {
                stack.push(p);
            } else if ft.is_file() && p.extension().is_some_and(|x| x == "rs") {
                let bytes = fs::read(&p).map_err(se)?;
                let raw = String::from_utf8_lossy(&bytes);
                let s = crate::lexer::strip_comments_and_strings(&raw);
                tot += s.lines().filter(|l| has_u(l)).count();
            }
        }
    }
    Ok(tot)
}
#[cfg(test)]
#[path = "audit_tests.rs"]
mod tests;
