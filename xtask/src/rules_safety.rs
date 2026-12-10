use std::fs;
use std::path::Path;

use crate::lexer::{self, Tok};

const ENG_T: &str = "log.rs|seams/mod.rs|disk/open_files.rs|net/tls.rs|seams/temp_root.rs";
const ENG_M: &str = "disk/lock.rs|disk/relocate.rs|spawner.rs";
const DMN_P: &str = "main.rs|cli.rs|entrypoint.rs|healthcheck.rs";
const STUBS: &str = concat!("phase-a|TO", "DO|FIX", "ME|todo", "!(|unimplemented", "!(");

pub fn run(root: &Path) -> Result<(), String> {
    let mut errs = Vec::new();
    for (rel, src) in walk_tree(root)? {
        if !rel.ends_with(".rs") {
            errs.extend(check_cargo_toml(&rel, &src).err());
            continue;
        }
        if is_forbid_root(&rel) {
            errs.extend(check_forbid_header(&rel, &src).err());
        }
        if rel.ends_with("/build.rs") {
            errs.push(format!("build-rs-ban: {rel} banned"));
        }
        let r = match rel.starts_with("fuzz/") {
            true => "fuzz-unsafe",
            false => "forbid-unsafe",
        };
        errs.extend(check_no_unsafe(r, &rel, &src).err());
        errs.extend(check_clippy_audit(&rel, &src).err());
        errs.extend(check_dead_code(&rel, &src).err());
        errs.extend(check_no_stubs(&rel, &src).err());
    }
    if root.join("build.rs").is_file() {
        errs.push("build-rs-ban: build.rs banned".into());
    }
    finish(errs)
}

pub fn check_forbid_header(rel: &str, src: &str) -> Result<(), String> {
    let top: String = src.lines().take(30).collect::<Vec<_>>().join("\n");
    if toks(&top).windows(6).any(|w| {
        matches!(w, [Tok::Pound, Tok::Other('!'), Tok::LBracket, Tok::Ident(a),
            Tok::Other('('), Tok::Ident(b)] if a == "forbid" && b == "unsafe_code")
    }) {
        return Ok(());
    }
    Err(format!("forbid-unsafe: {rel}: no #![forbid(unsafe_code)]"))
}

pub fn check_no_unsafe(rule: &str, rel: &str, src: &str) -> Result<(), String> {
    if toks(src).contains(&Tok::Ident("unsafe".into())) {
        return Err(format!("{rule}: {rel}: explicit `unsafe` banned"));
    }
    Ok(())
}

pub fn check_clippy_audit(rel: &str, src: &str) -> Result<(), String> {
    scan_attrs(rel, src, 1)
}

pub fn check_dead_code(rel: &str, src: &str) -> Result<(), String> {
    scan_attrs(rel, src, 2)
}

fn unq_key(s: &str) -> &str {
    s.trim().trim_matches(['"', '\''])
}

pub fn check_cargo_toml(rel: &str, src: &str) -> Result<(), String> {
    let (mut in_root, mut pkg, mut errs) = (true, false, Vec::new());
    for (idx, line) in src.lines().enumerate() {
        let s = line.split('#').next().unwrap_or("").trim();
        if s.starts_with('[') && s.ends_with(']') {
            in_root = false;
            let hdr = s.trim_matches(['[', ']', ' ']);
            pkg = !s.starts_with("[[") && unq_key(hdr) == "package";
        } else if let Some((lhs, _)) = s.split_once('=') {
            let parts: Vec<_> = lhs.split('.').map(unq_key).collect();
            let hit = (pkg && parts.as_slice() == ["build"])
                || (in_root && parts.as_slice() == ["package", "build"]);
            if hit {
                errs.push(format!("build-rs-ban: {rel}:{}: build= banned", idx + 1));
            }
        }
    }
    finish(errs)
}

pub fn check_no_stubs(rel: &str, src: &str) -> Result<(), String> {
    if rel != "xtask/src/rules_safety.rs"
        && let Some(x) = STUBS.split('|').find(|x| src.contains(x))
    {
        return Err(format!("no-stubs: {rel}: `{x}`"));
    }
    Ok(())
}

fn toks(src: &str) -> Vec<Tok> {
    lexer::tokenize(&lexer::strip_comments_and_strings(src))
}

fn is_forbid_root(rel: &str) -> bool {
    let mut s = rel.strip_prefix("crates/").unwrap_or("").split('/');
    let m = (s.next(), s.next(), s.next(), s.next());
    matches!(rel, "xtask/src/lib.rs" | "xtask/src/main.rs")
        || matches!(m, (Some(_), Some("src"), Some("lib.rs" | "main.rs"), None))
        || matches!(m, (Some(_), Some("tests"), Some(f), None) if f.ends_with(".rs"))
        || (matches!(m, (Some(_), Some("tests"), Some(_), Some("main.rs"))) && s.next().is_none())
        || rel
            .strip_prefix("fuzz/fuzz_targets/")
            .is_some_and(|f| f.ends_with(".rs") && !f.contains('/'))
}

fn scan_attrs(rel: &str, src: &str, mask: u8) -> Result<(), String> {
    let (t, mut errs) = (toks(src), Vec::new());
    let (mut bd, mut stk, mut allow, mut cfg) = (0usize, Vec::new(), false, false);
    let id = |x: &Tok, s: &str| matches!(x, Tok::Ident(v) if v == s);
    for (i, tok) in t.iter().enumerate() {
        let prev = t.get(i.wrapping_sub(1));
        if bd == 0 {
            let p2 = t.get(i.wrapping_sub(2)..i);
            let is_attr = prev == Some(&Tok::Pound) || p2 == Some(&[Tok::Pound, Tok::Other('!')]);
            if *tok == Tok::LBracket && is_attr {
                (bd, allow, cfg) = (1, false, false);
                stk.clear();
            } else if mask & 1 != 0 && id(tok, "mut") && prev.is_some_and(|x| id(x, "static")) {
                errs.push(format!("clippy-allow-audit: {rel}: `static mut` banned"));
            }
            continue;
        }
        match tok {
            Tok::LBracket => bd += 1,
            Tok::RBracket => bd -= 1,
            Tok::Other('(') => {
                stk.push((allow, cfg));
                allow |= prev.is_some_and(|x| id(x, "allow") || id(x, "expect"));
                cfg |= prev.is_some_and(|x| id(x, "cfg_attr"));
            }
            Tok::Other(')') => (allow, cfg) = stk.pop().unwrap_or((false, false)),
            Tok::ColonColon if mask & 1 != 0 && allow && prev.is_some_and(|x| id(x, "clippy")) => {
                if let Some(Tok::Ident(raw)) = t.get(i + 1) {
                    let l = raw.strip_prefix("r#").unwrap_or(raw);
                    if !is_allowed(l, rel) {
                        errs.push(format!("clippy-allow-audit: {rel}: `clippy::{l}` banned"));
                    }
                }
            }
            Tok::Ident(raw) if mask & 2 != 0 && (allow || cfg) => {
                let s = raw.strip_prefix("r#").unwrap_or(raw);
                if matches!(s, "dead_code" | "unused" | "warnings") {
                    errs.push(format!("dead-code-ban: {rel}: `{s}` banned"));
                }
            }
            _ => {}
        }
    }
    finish(errs)
}

fn is_allowed(lint: &str, rel: &str) -> bool {
    let h = rel.starts_with("crates/tr-harness/") && rel.ends_with(".rs");
    let xt = rel.starts_with("xtask/") && rel.ends_with(".rs");
    let has = |p, s: &str| {
        rel.strip_prefix(p)
            .is_some_and(|r| s.split('|').any(|x| x == r))
    };
    let (eng, dmn) = ("crates/tr-engine/src/", "crates/transmission-daemon/src/");
    match lint {
        "all" | "restriction" | "style" | "correctness" | "suspicious" | "complexity" | "perf"
        | "pedantic" | "nursery" | "cargo" | "unwrap_used" | "expect_used" | "panic"
        | "unreachable" | "todo" | "unimplemented" | "indexing_slicing" => false,
        "disallowed_types" => {
            h || has(eng, ENG_T)
                || has(dmn, "rpc/gate.rs|temp_root.rs")
                || rel == "xtask/src/temp_root.rs"
                || (rel.starts_with(eng) && rel.ends_with("_tests.rs"))
                || rel
                    .strip_prefix("crates/tr-engine/tests/")
                    .is_some_and(|r| r.ends_with(".rs") && !r.contains('/'))
        }
        "disallowed_methods" => h || has(eng, ENG_M) || has(dmn, "rpc/server.rs"),
        "print_stdout" | "print_stderr" => h || xt || has(dmn, DMN_P),
        l => !(l.starts_with("disallowed_") || l.starts_with("print_")),
    }
}

fn walk_tree(root: &Path) -> Result<Vec<(String, String)>, String> {
    let mut stack = vec![root.join("crates"), root.join("xtask"), root.join("fuzz")];
    let mut out = Vec::new();
    if let Ok(s) = fs::read_to_string(root.join("Cargo.toml")) {
        out.push(("Cargo.toml".into(), s));
    }
    while let Some(cur) = stack.pop() {
        if !cur.is_dir() {
            continue;
        }
        for e in fs::read_dir(&cur).map_err(|e| format!("{}: {e}", cur.display()))? {
            let p = e.map_err(|e| format!("entry: {e}"))?.path();
            let nm = p.file_name().and_then(|n| n.to_str());
            if p.is_dir() && !matches!(nm, Some("target" | "vendor")) {
                stack.push(p);
            } else if p.is_file() {
                let r = p.strip_prefix(root).unwrap_or(&p).to_string_lossy();
                let r = r.replace('\\', "/");
                let c = r.starts_with("crates/") && r.matches('/').count() == 2;
                let t = r.ends_with("/Cargo.toml")
                    && (c || r == "xtask/Cargo.toml" || r == "fuzz/Cargo.toml");
                if r.ends_with(".rs") || t {
                    let s = fs::read_to_string(&p).map_err(|e| format!("{r}: {e}"))?;
                    out.push((r, s));
                }
            }
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out)
}

fn finish(mut errs: Vec<String>) -> Result<(), String> {
    if errs.is_empty() {
        return Ok(());
    }
    errs.sort();
    Err(errs.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safety_rules_and_run() {
        let t30 = format!("{}\n#![forbid(unsafe_code)]", "\n".repeat(29));
        let (f, c, n) = (check_forbid_header, check_clippy_audit, check_no_stubs);
        assert!(f("a.rs", "#![forbid(unsafe_code)]\n").is_ok());
        assert!(f("a.rs", "// #![forbid(unsafe_code)]").is_err() && f("a.rs", &t30).is_err());
        assert!(check_no_unsafe("forbid-unsafe", "a.rs", "\"unsafe\" // unsafe").is_ok());
        assert!(check_no_unsafe("fuzz-unsafe", "fuzz/f.rs", "unsafe {}").is_err());
        let dt = "#[allow(clippy::disallowed_types)]";
        assert!(c("xtask/src/main.rs", "#![allow(clippy::print_stdout)]").is_ok());
        assert!(c("crates/tr-engine/src/log.rs", dt).is_ok());
        assert!(c("crates/tr-engine/src/x.rs", dt).is_err());
        assert!(c("crates/transmission-daemon/src/temp_root.rs", dt).is_ok());
        assert!(c("xtask/src/temp_root.rs", dt).is_ok() && c("xtask/src/x.rs", dt).is_err());
        assert!(c("a.rs", "#[allow(clippy::print_literal)]").is_err());
        assert!(c("a.rs", "#[allow(clippy::restriction)]").is_err());
        assert!(c("a.rs", "#[allow(clippy::style)]").is_err());
        assert!(c("a.rs", "#[allow(clippy::pedantic)]").is_err());
        assert!(c("a.rs", "#[cfg_attr(test, expect(clippy::unwrap_used))]").is_err());
        assert!(c("a.rs", "static mut X: u8 = 0;").is_err());
        assert!(check_dead_code("a.rs", "#[warn(dead_code)]").is_ok());
        assert!(check_dead_code("a.rs", "#![expect(dead_code)]").is_err());
        assert!(check_dead_code("a.rs", "#[allow(unused)]").is_err());
        assert!(check_dead_code("a.rs", "#[allow(warnings)]").is_err());
        assert!(check_dead_code("a.rs", "#[cfg_attr(unix, allow(dead_code))]").is_err());
        assert!(check_cargo_toml("Cargo.toml", "[package]\n[dependencies]\nbuild=\"1\"").is_ok());
        assert!(check_cargo_toml("Cargo.toml", "[package]\nbuild=\"b.rs\"").is_err());
        assert!(check_cargo_toml("Cargo.toml", "[package]\n\"build\"=\"b.rs\"").is_err());
        assert!(check_cargo_toml("Cargo.toml", "package.build=\"b.rs\"").is_err());
        assert!(check_cargo_toml("Cargo.toml", "\"package\".'build'=\"b.rs\"").is_err());
        assert!(n("xtask/src/rules_safety.rs", concat!("TO", "DO")).is_ok());
        assert!(n("a.rs", "phase-a").is_err() && n("a.rs", concat!("todo", "!(x)")).is_err());
        let tmp = crate::TmpDir(
            std::env::temp_dir().join(format!("xtask_safety_{}", std::process::id())),
        );
        let _ = fs::remove_dir_all(&tmp.0);
        assert!(fs::create_dir_all(tmp.0.join("crates/a/src")).is_ok());
        assert!(fs::create_dir_all(tmp.0.join("crates/a/tests/helper")).is_ok());
        assert!(fs::write(tmp.0.join("Cargo.toml"), "[package]\nname=\"a\"\n").is_ok());
        assert!(
            fs::write(
                tmp.0.join("crates/a/src/lib.rs"),
                "#![forbid(unsafe_code)]\n"
            )
            .is_ok()
        );
        assert!(
            fs::write(
                tmp.0.join("crates/a/tests/helper/mod.rs"),
                "pub fn h() {}\n"
            )
            .is_ok()
        );
        assert!(run(&tmp.0).is_ok());
        assert!(fs::write(tmp.0.join("crates/a/tests/integ.rs"), "fn t() {}\n").is_ok());
        assert!(run(&tmp.0).is_err());
        let _ = fs::remove_file(tmp.0.join("crates/a/tests/integ.rs"));
        assert!(fs::create_dir_all(tmp.0.join("fuzz/fuzz_targets")).is_ok());
        assert!(fs::write(tmp.0.join("fuzz/fuzz_targets/x.rs"), "fn f() {}\n").is_ok());
        assert!(run(&tmp.0).is_err());
    }
}
