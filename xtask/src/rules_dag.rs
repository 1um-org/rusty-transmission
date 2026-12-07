use std::fs;
use std::path::Path;

use crate::lexer::{self, Tok};

const DAG: &str = "error:|log:|seams:|stats:seams|spawner:seams|disk:seams,stats,spawner|\
net:seams,spawner|bandwidth:seams,stats|torrent:seams,stats,disk,bandwidth|\
discovery:seams,stats,spawner,disk,net|peer:seams,stats,spawner,disk,net,bandwidth,torrent,discovery|\
view:seams,stats,bandwidth,torrent,discovery,peer|session:*";
const BANNED_CODEC: &str = "tokio|nix|std::fs|std::net|std::process|std::thread|std::os::unix::net|std::os::unix::fs|std::os::fd";
const BAD_LIB: &str = "fn|struct|enum|trait|impl|static";

fn rule_for(o: &str) -> Option<&'static str> {
    DAG.split('|')
        .find_map(|e| e.split_once(':').filter(|x| x.0 == o).map(|x| x.1))
}

fn has_pfx(p: &str, b: &str) -> bool {
    p == b || p.strip_prefix(b).is_some_and(|r| r.starts_with("::"))
}

pub fn run(root: &Path) -> Result<(), String> {
    let (mut errs, h) = (Vec::new(), collect_hidden_mods(root)?);
    for (r, s) in walk_rs(root, "crates/tr-engine/src", "")? {
        errs.extend(check_engine_source(&r, &s).err());
    }
    let mut bd = walk_rs(root, "crates", "tr-engine,tr-harness")?;
    bd.extend(walk_rs(root, "xtask", "")?);
    bd.extend(walk_rs(root, "fuzz", "")?);
    for (r, s) in bd {
        errs.extend(check_engine_boundary(&r, &s, &h).err());
    }
    for (r, s) in walk_rs(root, "crates/tr-codec/src", "")? {
        errs.extend(check_codec_purity(&r, &s).err());
    }
    finish(errs)
}

pub fn check_engine_source(rel: &str, src: &str) -> Result<(), String> {
    let ((paths, aliases), mut errs) = (lexer::extract_paths_and_aliases(src), Vec::new());
    for a in &aliases {
        if matches!(a.as_str(), "crate" | "super" | "tr_engine") {
            errs.push(format!("dag: {rel}: aliasing `{a}` banned"));
        }
    }
    if paths.iter().any(|p| p.contains("super::super")) {
        errs.push(format!("dag: {rel}: `super::super::` banned"));
    }
    let inner = rel.rsplit("src/").next().unwrap_or(rel);
    if inner == "lib.rs" {
        errs.extend(check_engine_lib(src).err());
        return finish(errs);
    }
    if inner.ends_with("_tests.rs") {
        return finish(errs);
    }
    let owner = inner
        .split('/')
        .next()
        .unwrap_or(inner)
        .trim_end_matches(".rs");
    let Some(allowed) = rule_for(owner) else {
        errs.push(format!("dag: {rel}: unknown `{owner}`"));
        return finish(errs);
    };
    let is_utp = inner.starts_with("peer/utp/");
    let is_root = inner == format!("{owner}.rs") || inner == format!("{owner}/mod.rs");
    for p in &paths {
        if inner == "peer/utp/mod.rs" && has_pfx(p, "super") {
            errs.push(format!("dag: {rel}: peer/utp/mod.rs forbids `super::`"));
        }
        let a = p
            .strip_prefix("crate::")
            .or_else(|| p.strip_prefix("tr_engine::"));
        let sup = is_root.then(|| p.strip_prefix("super::")).flatten();
        let Some(after) = a.or(sup) else { continue };
        let t = after.split("::").next().unwrap_or("");
        let ok = if is_utp {
            matches!(t, "seams" | "net" | "error" | "log") || has_pfx(after, "peer::utp")
        } else if t == owner || matches!(t, "error" | "log" | "self") {
            true
        } else {
            (allowed == "*" || allowed.split(',').any(|x| x == t))
                && !(owner == "peer" && t == "discovery" && !has_pfx(after, "discovery::blocklist"))
        };
        if !ok {
            errs.push(format!("dag: {rel}: `{owner}` forbids `{after}`"));
        }
    }
    finish(errs)
}

pub fn check_engine_lib(src: &str) -> Result<(), String> {
    finish(scan_lib(src).1)
}

pub fn check_engine_boundary(rel: &str, src: &str, hidden: &[String]) -> Result<(), String> {
    let ((paths, aliases), mut errs) = (lexer::extract_paths_and_aliases(src), Vec::new());
    if aliases.iter().any(|a| a == "tr_engine") {
        errs.push(format!("boundary: {rel}: aliasing `tr_engine` banned"));
    }
    for p in paths {
        if let Some(r) = p.strip_prefix("tr_engine::") {
            let seg = r.split("::").next().unwrap_or("");
            if hidden.iter().any(|m| m == seg) {
                errs.push(format!("boundary: {rel}: `{p}`"));
            }
        }
    }
    finish(errs)
}

pub fn check_codec_purity(rel: &str, src: &str) -> Result<(), String> {
    let ((paths, aliases), mut errs) = (lexer::extract_paths_and_aliases(src), Vec::new());
    for a in aliases {
        let bad = BANNED_CODEC.split('|').any(|b| {
            has_pfx(&a, b)
                || b.strip_prefix(a.as_str())
                    .is_some_and(|r| r.starts_with("::"))
        });
        if bad {
            errs.push(format!("codec: {rel}: aliasing `{a}` banned"));
        }
    }
    for p in paths {
        if BANNED_CODEC.split('|').any(|b| has_pfx(&p, b)) {
            errs.push(format!("codec: {rel}: `{p}`"));
        }
    }
    finish(errs)
}

fn collect_hidden_mods(root: &Path) -> Result<Vec<String>, String> {
    let mut mods = Vec::new();
    for e in DAG.split('|') {
        mods.extend(e.split(':').next().map(str::to_owned));
    }
    let lib = root.join("crates/tr-engine/src/lib.rs");
    if lib.is_file() {
        let src = fs::read_to_string(&lib).map_err(|e| format!("{}: {e}", lib.display()))?;
        mods.extend(scan_lib(&src).0);
    }
    Ok(mods)
}

fn scan_lib(src: &str) -> (Vec<String>, Vec<String>) {
    use Tok::*;
    let toks = lexer::tokenize(&lexer::strip_comments_and_strings(src));
    let (mut hid, mut errs, mut i, mut d, mut doc, mut cfg, mut pb) =
        (Vec::new(), Vec::new(), 0, 0usize, false, false, false);
    while let Some(tok) = toks.get(i) {
        d += usize::from(*tok == LBrace);
        if *tok == RBrace {
            d = d.saturating_sub(1);
        }
        i += 1;
        if d > 0 {
            continue;
        }
        if matches!(tok, RBrace | Semi) {
            (doc, cfg, pb) = (false, false, false);
        } else if *tok == Pound && toks.get(i) == Some(&LBracket) {
            let end = i
                + 1
                + toks
                    .get(i + 1..)
                    .and_then(|s| s.iter().position(|t| *t == RBracket))
                    .unwrap_or(0);
            for w in toks.get(i + 1..end).unwrap_or(&[]).windows(4) {
                if let [Ident(a), Other('('), Ident(b), Other(')')] = w {
                    doc |= a == "doc" && b == "hidden";
                    cfg |= a == "cfg" && b == "test";
                }
            }
            i = end + 1;
        } else if let Ident(id) = tok {
            if id == "pub" {
                pb = true;
            } else if id == "mod" && !cfg {
                let mut n = "";
                if let Some(Ident(x)) = toks.get(i) {
                    n = x.strip_prefix("r#").unwrap_or(x);
                }
                if pb && doc && rule_for(n).is_some() {
                    hid.push(n.to_owned());
                } else {
                    errs.push(format!("dag: lib: bad `mod {n}`"));
                }
            } else if !cfg && BAD_LIB.split('|').any(|k| k == id) {
                errs.push(format!("dag: lib: `{id}`"));
            }
        }
    }
    (hid, errs)
}

fn walk_rs(root: &Path, sub: &str, skip: &str) -> Result<Vec<(String, String)>, String> {
    let base = root.join(sub);
    if !base.is_dir() {
        return Ok(Vec::new());
    }
    let (mut stack, mut out) = (vec![base.clone()], Vec::new());
    while let Some(cur) = stack.pop() {
        for e in fs::read_dir(&cur).map_err(|e| format!("{}: {e}", cur.display()))? {
            let p = e.map_err(|e| format!("entry: {e}"))?.path();
            let n = p.file_name().and_then(|s| s.to_str());
            if p.is_dir() {
                let is_skip = cur == base && n.is_some_and(|s| skip.split(',').any(|k| k == s));
                if !(matches!(n, Some("target" | "vendor")) || is_skip) {
                    stack.push(p);
                }
            } else if p.extension().is_some_and(|x| x == "rs") {
                let r = p.strip_prefix(root).unwrap_or(&p);
                let rel = r.to_string_lossy().replace('\\', "/");
                let src = fs::read_to_string(&p).map_err(|e| format!("{rel}: {e}"))?;
                out.push((rel, src));
            }
        }
    }
    Ok(out)
}

fn finish(mut e: Vec<String>) -> Result<(), String> {
    if !e.is_empty() {
        e.sort();
        return Err(e.join("\n"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lexer_dag_boundary_and_codec() {
        let src = "// crate::session::bad\n/* /* crate::session::bad */ */\nlet (a, b) = (\"\\\"// crate::session::bad\", r#\"/* crate::session::bad */\"#);\nlet (r#match, q) = ('a', '\\''); fn life<'a>(_x: &'a str) {}\nuse crate::seams::PrivacyProfile;";
        let s = lexer::strip_comments_and_strings(src);
        assert!(s.contains("r#match") && s.contains("'a") && !s.contains("session"));
        assert_eq!(lexer::strip_comments_and_strings("\"a\\"), "   ");
        assert_eq!(lexer::extract_paths(src), ["crate::seams::PrivacyProfile"]);
        let cases = "disk/lock.rs|use crate::{seams::S, stats::T, spawner::P};|1\ndisk/lock.rs|use crate::net::bind;|0\npeer/mgr.rs|use crate::discovery::blocklist::lookup;|1\npeer/mgr.rs|use crate::discovery::dht::start;|0\npeer/utp/conn.rs|use crate::{seams::S, net::mux, peer::utp::pkt};|1\npeer/utp/conn.rs|use crate::peer::mgr::Peer;|0\npeer/utp/mod.rs|use super::mgr;|0\ndisk/disk_tests.rs|use crate::session::Engine;|1\ndisk/disk_tests.rs|use super::super::net;|0";
        for l in cases.lines() {
            let mut p = l.split('|');
            let (Some(r), Some(s)) = (p.next(), p.next()) else {
                continue;
            };
            assert_eq!(
                check_engine_source(r, s).is_ok(),
                p.next() == Some("1"),
                "{r}: {s}"
            );
        }
        assert!(check_engine_lib("#![forbid(unsafe_code)]\n#[doc(hidden)]\npub mod error;\npub use error::E;\npub const V: &str = \"1\";\n#[cfg(test)]\nmod tests { fn f() {} }").is_ok());
        for b in "pub mod error;|#[doc(hidden)] pub mod x;|pub fn f() {}".split('|') {
            assert!(check_engine_lib(b).is_err(), "{b}");
        }
        let h = collect_hidden_mods(Path::new(".")).unwrap_or_default();
        assert!(check_engine_boundary("a.rs", "use tr_engine::Engine;", &h).is_ok());
        assert!(
            check_engine_boundary("a.rs", "fn f() { tr_engine::Engine::start(); }", &h).is_ok()
        );
        assert!(check_engine_boundary("a.rs", "fn f() { tr_engine::disk::open(); }", &h).is_err());
        assert!(check_engine_boundary("a.rs", "use tr_engine::seams;", &h).is_err());
        assert!(check_codec_purity("a.rs", "use std::{io, collections::Map};").is_ok());
        assert!(check_codec_purity("a.rs", "let s = \"tokio::spawn\"; // std::fs").is_ok());
        assert!(check_codec_purity("a.rs", "fn f() { tokio::spawn(async {}); }").is_err());
        assert!(check_codec_purity("a.rs", "use std::{io, fs};").is_err());
        assert!(
            check_codec_purity(
                "a.rs",
                "fn f<'a>() -> impl Sized + use<'a> { std::fs::read(\"x\"); }"
            )
            .is_err()
        );
        assert!(check_codec_purity("a.rs", "use std::r#fs::File;").is_err());
        assert!(check_codec_purity("a.rs", "use std as s;").is_err());
        assert!(check_codec_purity("a.rs", "use std::os as o;").is_err());
        assert!(check_engine_boundary("a.rs", "use tr_engine::r#disk::open;", &h).is_err());
        assert!(check_engine_boundary("a.rs", "use tr_engine as e;", &h).is_err());
        assert!(check_engine_source("disk/lock.rs", "use crate as c;").is_err());
        assert!(check_engine_source("disk/lock.rs", "use super as s;").is_err());
        let utf8_char = "let c = 'é'; let s = \"std::fs\"; std::fs::read(\"x\");";
        assert!(check_codec_purity("a.rs", utf8_char).is_err());
        let ok_utf8 = "let c = 'é'; let s = \"std::fs\";";
        assert!(check_codec_purity("a.rs", ok_utf8).is_ok());
    }
}
