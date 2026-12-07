use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::{TmpDir, check, lexer, rules_dag as dag, rules_lines as lines, rules_safety as safety};

fn wr(root: &Path, rel: &str, text: &str) -> Result<(), String> {
    let p = root.join(rel);
    if let Some(par) = p.parent() {
        fs::create_dir_all(par).map_err(|e| format!("mkdir {}: {e}", par.display()))?;
    }
    fs::write(&p, text).map_err(|e| format!("write {rel}: {e}"))
}

fn git(r: &Path, a: &[&str]) -> Result<(), String> {
    let mut c = Command::new("git");
    c.arg("-C").arg(r).args(a);
    let st = c.status().map_err(|e| format!("{e}"))?;
    st.success()
        .then_some(())
        .ok_or_else(|| "git failed".into())
}

fn must_err<T>(r: Result<T, String>, pat: &str) {
    assert!(r.err().is_some_and(|e| e.contains(pat)), "want `{pat}`");
}

fn tbl(f: fn(&str, &str) -> Result<(), String>, rows: &str) {
    for row in rows.lines() {
        let mut p = row.split('|');
        if let (Some(a), Some(b), Some(y)) = (p.next(), p.next(), p.next()) {
            assert_eq!(f(a, b).is_ok(), y == "1", "{a}: {b}");
        }
    }
}

fn ws(tag: &str) -> Result<TmpDir, String> {
    let ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!("xtask_rt_{}_{ns}_{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let tmp = TmpDir(dir);
    let files = "Cargo.toml|[workspace]\n~xtask/Cargo.toml|[package]\nname=\"a\"\n~\
        crates/tr-engine/Cargo.toml|[package]\nname=\"a\"\n~\
        crates/tr-codec/Cargo.toml|[package]\nname=\"a\"\n~\
        crates/tr-harness/Cargo.toml|[package]\nname=\"a\"\n~\
        rewrite-plan/00-index.md|# Index\n~\
        xtask/src/main.rs|#![forbid(unsafe_code)]\nfn main() {}\n~\
        crates/tr-engine/src/lib.rs|#![forbid(unsafe_code)]\n#[doc(hidden)]\npub mod disk;\n~\
        crates/tr-engine/src/disk.rs|use crate::seams::S;\n~\
        crates/tr-codec/src/lib.rs|#![forbid(unsafe_code)]\nuse std::io;\n~\
        crates/tr-harness/src/lib.rs|#![forbid(unsafe_code)]\nuse tr_engine::Engine;\n";
    for row in files.split('~') {
        if let Some((rel, body)) = row.split_once('|') {
            wr(&tmp.0, rel, body)?;
        }
    }
    git(&tmp.0, &["init", "-q"])?;
    git(&tmp.0, &["add", "."])?;
    Ok(tmp)
}

#[test]
fn lines_md_and_non_rust_rules() -> Result<(), String> {
    let (mut errs, vr, vm) = (Vec::new(), lines::validate_rs_text, lines::validate_md_text);
    for (n, w) in [(260, None), (261, Some(261)), (300, Some(300)), (301, None)] {
        errs.clear();
        assert_eq!(vr("a.rs", &"x;\n".repeat(n), &mut errs), w);
        assert_eq!(!errs.is_empty(), n > 300);
    }
    errs.clear();
    vm("ok.md", &format!("{}\n", "a".repeat(120)), &mut errs);
    vm("ok300.md", &"a\n".repeat(300), &mut errs);
    assert!(errs.is_empty());
    vm("wide.md", &"a".repeat(121), &mut errs);
    vm("tall.md", &"a\n".repeat(301), &mut errs);
    assert_eq!(errs.len(), 2);
    let ok = lines::is_allowed_tracked_path;
    let allow32 = "Cargo.toml|xtask/Cargo.toml|crates/tr-codec/Cargo.toml|\
        crates/tr-engine/Cargo.toml|crates/transmission-daemon/Cargo.toml|\
        crates/tr-harness/Cargo.toml|Cargo.lock|fuzz/Cargo.lock|.cargo/config.toml|\
        rustfmt.toml|clippy.toml|deny.toml|fuzz/Cargo.toml|fuzz/deny.toml|\
        docker/reference/Dockerfile|docker/reference/Dockerfile.dockerignore|\
        docker/daemon/Dockerfile|docker/daemon/Dockerfile.dockerignore|\
        docker/daemon/compose.yaml|docker/daemon/compose.vpn.yaml|\
        docker/daemon/copy-sources.txt|docker/swarm/compose.yaml|.gitignore|\
        .gitmodules|.github/workflows/ci.yml|COPYING|\
        crates/tr-codec/data/public_suffix_list.dat|crates/tr-codec/data/psl.bin|\
        crates/tr-codec/data/PSL-LICENSE|crates/tr-harness/data/rpc-corpus.jsonl|\
        crates/tr-harness/data/normalise.json|crates/tr-harness/data/allowlist.json";
    assert_eq!(allow32.split('|').count(), 32);
    assert!(allow32.split('|').all(ok));
    let imm = "vendor/a.c|tools/advisory-db/a.toml|upstream|upstream/lib.c|\
        rewrite-plan/00.md|crates/tr-codec/tests/fixtures/a.bin|crates/tr-codec/src/lib.rs";
    assert!(imm.split('|').all(ok));
    for bad in "scripts/bad.sh|tools/gen.py|hack/f.jq|rust-toolchain.toml".split('|') {
        assert!(!ok(bad), "{bad}");
    }
    let tmp = ws("lines")?;
    wr(&tmp.0, "scripts/bad.sh", "echo nope\n")?;
    git(&tmp.0, &["add", "scripts/bad.sh"])?;
    must_err(lines::run(&tmp.0), "non-rust-list");
    git(&tmp.0, &["rm", "-f", "-q", "scripts/bad.sh"])?;
    let big = "let x = 1;\n".repeat(301);
    wr(&tmp.0, "crates/tr-engine/src/disk.rs", &big)?;
    must_err(lines::run(&tmp.0), "lines-rs");
    Ok(())
}

#[test]
fn safety_rules() -> Result<(), String> {
    let (cf, nu) = (safety::check_forbid_header, safety::check_no_unsafe);
    let (fu, fz, fp) = ("forbid-unsafe", "fuzz-unsafe", "fuzz/fuzz_targets/a.rs");
    let hdr = "#![forbid(unsafe_code)]";
    let (on30, on31) = ("\n".repeat(29) + hdr, "\n".repeat(30) + hdr);
    assert!(cf("a.rs", hdr).is_ok() && cf("a.rs", &on30).is_ok());
    assert!(cf("a.rs", &on31).is_err() && cf("a.rs", "// #![forbid(unsafe_code)]").is_err());
    assert!(cf("a.rs", "fn f() {}").is_err());
    assert!(nu(fu, "a.rs", "\"unsafe {}\" // unsafe\n").is_ok() && nu(fz, fp, "fn f() {}").is_ok());
    must_err(nu(fu, "a.rs", "fn f() { unsafe {} }"), fu);
    must_err(nu(fz, fp, "unsafe {}"), fz);
    let audit = "\
        crates/tr-engine/src/log.rs|#[allow(clippy::disallowed_types)]|1\n\
        crates/tr-engine/src/spawner.rs|#[allow(clippy::disallowed_methods)]|1\n\
        xtask/src/main.rs|#![allow(clippy::print_stdout)]|1\n\
        crates/tr-harness/src/lib.rs|#[allow(clippy::disallowed_types)]|1\n\
        crates/a/src/lib.rs|#[allow(clippy::unwrap_used)]|0\n\
        crates/a/src/lib.rs|#[cfg_attr(test, expect(clippy::expect_used))]|0\n\
        crates/tr-codec/src/lib.rs|#[allow(clippy::print_stdout)]|0\n\
        crates/a/src/lib.rs|#[allow(clippy::restriction)]|0\n\
        crates/a/src/lib.rs|#[allow(clippy::style)]|0\n\
        crates/a/src/lib.rs|static mut X: u8 = 0;|0";
    tbl(safety::check_clippy_audit, audit);
    let ct = safety::check_cargo_toml;
    assert!(ct("Cargo.toml", "[package]\n[dependencies]\nbuild=\"1\"\n").is_ok());
    assert!(ct("Cargo.toml", "[package]\nbuild=\"b.rs\"\n").is_err());
    assert!(ct("Cargo.toml", "package.build=\"b.rs\"\n").is_err());
    assert!(ct("fuzz/Cargo.toml", "[package]\n\"build\"=\"b.rs\"\n").is_err());
    let dc = "a.rs|#[warn(dead_code)]|1\na.rs|#[allow(dead_code)]|0\n\
        a.rs|#[allow(unused)]|0\na.rs|#[allow(warnings)]|0\n\
        a.rs|#[cfg_attr(test, allow(dead_code))]|0\na.rs|#![expect(dead_code)]|0";
    tbl(safety::check_dead_code, dc);
    let ns = safety::check_no_stubs;
    for m in [
        concat!("phase", "-a"),
        concat!("TO", "DO"),
        concat!("FIX", "ME"),
        concat!("to", "do!("),
        concat!("unimp", "lemented!("),
    ] {
        assert!(ns("crates/a/src/lib.rs", m).is_err());
        assert!(ns("xtask/src/rules_tests.rs", m).is_err());
        assert!(ns("xtask/src/rules_safety.rs", m).is_ok());
        assert!(ns("xtask/src/check_tests.rs", m).is_err());
    }
    let tmp = ws("safety")?;
    let integ = "crates/tr-engine/tests/integ.rs";
    let bm = "#![forbid(unsafe_code)]\nfn main() {}\n";
    wr(&tmp.0, integ, "fn t() {}\n")?;
    must_err(safety::run(&tmp.0), fu);
    wr(&tmp.0, integ, bm)?;
    wr(&tmp.0, fp, "fn f() {}\n")?;
    must_err(safety::run(&tmp.0), fu);
    wr(&tmp.0, fp, "fn f() { unsafe {} }\n")?;
    must_err(safety::run(&tmp.0), fz);
    let _ = fs::remove_file(tmp.0.join(fp));
    wr(&tmp.0, "build.rs", bm)?;
    must_err(safety::run(&tmp.0), "build-rs-ban");
    let _ = fs::remove_file(tmp.0.join("build.rs"));
    wr(&tmp.0, "crates/tr-engine/build.rs", bm)?;
    must_err(safety::run(&tmp.0), "build-rs-ban");
    Ok(())
}

#[test]
fn engine_dag_codec_purity_and_lexer() {
    let lex_src = "// crate::session::x\nextern crate serde;\n\
        let r = r#\"crate::session::x\"#;\nuse crate::{seams::S, net::N};\n";
    assert!(!lexer::strip_comments_and_strings(lex_src).contains("session"));
    assert!(lexer::tokenize("use crate::seams;").contains(&lexer::Tok::ColonColon));
    let paths = lexer::extract_paths(lex_src);
    assert_eq!(paths, ["serde", "crate::seams::S", "crate::net::N"]);
    let dag_cases = "\
        error/mod.rs|use crate::seams::S;|0\nlog.rs|use crate::error::E;|1\n\
        seams/mod.rs|use crate::stats::S;|0\nstats.rs|use crate::seams::S;|1\n\
        spawner.rs|use crate::seams::S;|1\ndisk/io.rs|use crate::{seams::S, stats::T, spawner::P};|1\n\
        disk/io.rs|use crate::net::N;|0\nnet/mux.rs|use crate::{seams::S, spawner::P};|1\n\
        bandwidth.rs|use crate::{seams::S, stats::T};|1\n\
        torrent.rs|use crate::{seams::S, stats::T, disk::D, bandwidth::B};|1\n\
        discovery/dht.rs|use crate::{seams::S, stats::T, spawner::P, disk::D, net::N};|1\n\
        peer/mgr.rs|use crate::{seams::S, stats::T, spawner::P, disk::D, net::N, bandwidth::B, torrent::R, discovery::blocklist::L};|1\n\
        peer/mgr.rs|use crate::discovery::dht::D;|0\n\
        peer/utp/conn.rs|use crate::{seams::S, net::N, error::E, log::L, peer::utp::pkt};|1\n\
        peer/utp/conn.rs|use crate::peer::mgr::P;|0\npeer/utp/mod.rs|use super::mgr::P;|0\n\
        view.rs|use crate::{seams::S, stats::T, bandwidth::B, torrent::R, discovery::D, peer::P};|1\n\
        session.rs|use crate::{view::V, net::N};|1\ndisk/disk_tests.rs|use super::super::net::N;|0";
    tbl(dag::check_engine_source, dag_cases);
    let el = dag::check_engine_lib;
    assert!(el("#![forbid(unsafe_code)]\n#[doc(hidden)]\npub mod disk;\n").is_ok());
    assert!(el("pub fn f() {}\n").is_err() && el("pub mod disk;\n").is_err());
    let codec_cases = "\
        a.rs|use std::io; let s = \"tokio::spawn\"; // std::fs|1\n\
        a.rs|tokio::spawn(async {});|0\na.rs|use std::fs::File;|0\n\
        a.rs|use std::net::TcpStream;|0\na.rs|use std::process::Command;|0\n\
        a.rs|use nix::unistd::Pid;|0";
    tbl(dag::check_codec_purity, codec_cases);
}

#[test]
fn engine_boundary_and_run_check_smoke() -> Result<(), String> {
    let m = "error|log|seams|stats|spawner|disk|net|bandwidth|torrent|discovery|peer|view|session";
    let h: Vec<String> = m.split('|').map(str::to_owned).collect();
    let eb = dag::check_engine_boundary;
    assert!(eb("a.rs", "use tr_engine::Engine;", &h).is_ok());
    assert!(eb("a.rs", "fn f() { tr_engine::disk::open(); }", &h).is_err());
    assert!(eb("a.rs", "use tr_engine::seams::S;", &h).is_err());
    check::run_check(&ws("smoke")?.0)
}
