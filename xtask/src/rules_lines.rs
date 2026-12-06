use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const MAX_RS_LINES: usize = 300;
const WARN_RS_LINES: usize = 260;
const MAX_MD_LINES: usize = 300;
const MAX_MD_WIDTH: usize = 120;

const IMMUTABLE: &str =
    "vendor/|tools/advisory-db/|upstream/|rewrite-plan/|crates/tr-codec/tests/fixtures/";

const ALLOWED_NON_RUST: &str = "\
Cargo.toml|xtask/Cargo.toml|crates/tr-codec/Cargo.toml|crates/tr-engine/Cargo.toml|\
crates/transmission-daemon/Cargo.toml|crates/tr-harness/Cargo.toml|Cargo.lock|fuzz/Cargo.lock|\
.cargo/config.toml|rustfmt.toml|clippy.toml|deny.toml|fuzz/Cargo.toml|fuzz/deny.toml|\
docker/reference/Dockerfile|docker/reference/Dockerfile.dockerignore|docker/daemon/Dockerfile|\
docker/daemon/Dockerfile.dockerignore|docker/daemon/compose.yaml|docker/daemon/compose.vpn.yaml|\
docker/daemon/copy-sources.txt|docker/swarm/compose.yaml|.gitignore|.gitmodules|\
.github/workflows/ci.yml|COPYING|crates/tr-codec/data/public_suffix_list.dat|\
crates/tr-codec/data/psl.bin|crates/tr-codec/data/PSL-LICENSE|\
crates/tr-harness/data/rpc-corpus.jsonl|crates/tr-harness/data/normalise.json|\
crates/tr-harness/data/allowlist.json";

pub fn run(root: &Path) -> Result<(), String> {
    if !root.join("xtask/Cargo.toml").is_file() {
        return Err("missing xtask/Cargo.toml".into());
    }
    let mut errs = Vec::new();
    let (rs, md) = (
        check_rs_trees(root, &mut errs)?,
        check_md_tree(root, &mut errs)?,
    );
    if md == 0 {
        return Err("lines-md: scanned 0 markdown files".into());
    }
    if rs + check_tracked_files(root, &mut errs)? == 0 {
        return Err("lines-rs: scanned 0 rust files".into());
    }
    errs.is_empty().then_some(()).ok_or_else(|| errs.join("\n"))
}

pub fn validate_rs_text(path: &str, text: &str, errors: &mut Vec<String>) -> Option<usize> {
    let n = text.lines().count();
    if n > MAX_RS_LINES {
        errors.push(format!("lines-rs: {path} has {n}L (max {MAX_RS_LINES})"));
        return None;
    }
    (n > WARN_RS_LINES).then_some(n)
}

fn check_rs_file(root: &Path, path: &Path, errs: &mut Vec<String>) -> Result<(), String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let rel = format!("{}", path.strip_prefix(root).unwrap_or(path).display());
    if let Some(n) = validate_rs_text(&rel, &text, errs) {
        eprintln!("warning: {rel} has {n} lines (warn > {WARN_RS_LINES})");
    }
    Ok(())
}

fn check_rs_trees(root: &Path, errs: &mut Vec<String>) -> Result<usize, String> {
    let mut n = 0usize;
    for dir in ["crates", "xtask", "fuzz"] {
        for p in walk_files(root, &root.join(dir), "rs")? {
            check_rs_file(root, &p, errs)?;
            n += 1;
        }
    }
    Ok(n)
}

fn check_md_tree(root: &Path, errs: &mut Vec<String>) -> Result<usize, String> {
    let files = walk_files(root, &root.join("rewrite-plan"), "md")?;
    for p in &files {
        let text = fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
        let rel = p.strip_prefix(root).unwrap_or(p).display().to_string();
        validate_md_text(&rel, &text, errs);
    }
    Ok(files.len())
}

pub fn validate_md_text(rel: &str, text: &str, errors: &mut Vec<String>) {
    let mut count = 0usize;
    for (idx, line) in text.lines().enumerate() {
        count += 1;
        let (w, ln) = (line.chars().count(), idx + 1);
        if w > MAX_MD_WIDTH {
            errors.push(format!("lines-md: {rel}:{ln} is {w}c (max {MAX_MD_WIDTH})"));
        }
    }
    if count > MAX_MD_LINES {
        errors.push(format!("lines-md: {rel} has {count}L (max {MAX_MD_LINES})"));
    }
}

fn check_tracked_files(root: &Path, errs: &mut Vec<String>) -> Result<usize, String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(root).args(["ls-files", "-z"]);
    let out = cmd.output().map_err(|e| format!("git ls-files: {e}"))?;
    if !out.status.success() {
        let e = String::from_utf8_lossy(&out.stderr);
        return Err(format!("git ls-files: {e}"));
    }
    let mut n = 0usize;
    for raw in out.stdout.split(|b| *b == 0).filter(|r| !r.is_empty()) {
        let path = String::from_utf8_lossy(raw);
        if !is_allowed_tracked_path(&path) {
            errs.push(format!("non-rust-list: disallowed `{path}`"));
        }
        let imm = IMMUTABLE.split('|').any(|x| path.starts_with(x));
        let own = ["crates/", "xtask/", "fuzz/"];
        if path.ends_with(".rs") && !imm && !own.iter().any(|x| path.starts_with(x)) {
            let p = root.join(path.as_ref());
            let m = fs::symlink_metadata(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            if m.file_type().is_symlink() {
                return Err(format!("symlink: {}", p.display()));
            }
            check_rs_file(root, &p, errs)?;
            n += 1;
        }
    }
    Ok(n)
}

pub fn is_allowed_tracked_path(path: &str) -> bool {
    path.ends_with(".rs")
        || path.ends_with(".md")
        || path == "upstream"
        || IMMUTABLE.split('|').any(|p| path.starts_with(p))
        || ALLOWED_NON_RUST.split('|').any(|p| p == path)
}

fn walk_files(root: &Path, start: &Path, ext: &str) -> Result<Vec<PathBuf>, String> {
    match fs::symlink_metadata(start) {
        Ok(m) if m.file_type().is_symlink() => return Err(format!("symlink: {}", start.display())),
        Ok(m) if m.is_dir() => {}
        Ok(_) => return Ok(Vec::new()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("{}: {e}", start.display())),
    }
    let (mut out, mut stack) = (Vec::new(), vec![start.to_path_buf()]);
    while let Some(cur) = stack.pop() {
        for entry in fs::read_dir(&cur).map_err(|e| format!("{}: {e}", cur.display()))? {
            let entry = entry.map_err(|e| format!("entry: {e}"))?;
            let ft = entry.file_type().map_err(|e| format!("filetype: {e}"))?;
            let path = entry.path();
            if ft.is_symlink() {
                return Err(format!("symlink: {}", path.display()));
            }
            let rel = path.strip_prefix(root).ok().and_then(|r| r.to_str());
            let skip = matches!(rel, Some("vendor" | "target" | "fuzz/target"));
            if ft.is_dir() && !skip {
                stack.push(path);
            } else if ft.is_file() && path.extension().and_then(|e| e.to_str()) == Some(ext) {
                out.push(path);
            }
        }
    }
    out.sort();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Temp(PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn wr(d: &Path, rel: &str, s: &str) -> Result<(), String> {
        let p = d.join(rel);
        let _ = p.parent().map(fs::create_dir_all);
        fs::write(&p, s).map_err(|e| format!("{e}"))
    }

    #[test]
    fn manifest_and_path_allowlist() {
        assert_eq!(ALLOWED_NON_RUST.split('|').count(), 32);
        let ok = "Cargo.toml|xtask/src/main.rs|rewrite-plan/00-index.md|upstream|\
            tools/advisory-db/SNAPSHOT|vendor/foo/src/lib.rs";
        assert!(ok.split('|').all(is_allowed_tracked_path));
        assert!(!is_allowed_tracked_path("scripts/ci.sh"));
        assert!(!is_allowed_tracked_path("rust-toolchain.toml"));
    }

    #[test]
    fn md_limits_reject_long_lines_and_files() {
        let mut errs = Vec::new();
        validate_md_text("doc.md", &"a".repeat(121), &mut errs);
        validate_md_text("tall.md", &"x\n".repeat(301), &mut errs);
        assert_eq!(errs.len(), 2);
    }

    #[test]
    fn rs_limits_validate_warn_ok_and_error() {
        let mut errs = Vec::new();
        for (n, want) in [(260, None), (261, Some(261)), (300, Some(300)), (301, None)] {
            errs.clear();
            assert_eq!(validate_rs_text("x.rs", &"x;\n".repeat(n), &mut errs), want);
            assert_eq!(errs.len(), usize::from(n > 300));
        }
    }

    #[test]
    fn walk_anchor_tracked_and_symlinks() -> Result<(), String> {
        let d = std::env::temp_dir().join(format!("1um_rl_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let _g = Temp(d.clone());
        assert!(run(&d).is_err());
        wr(&d, "xtask/Cargo.toml", "[package]\n")?;
        assert!(run(&d).is_err());
        wr(&d, "rewrite-plan/a.md", "ok\n")?;
        let git = |a: &[&str]| {
            let mut c = Command::new("git");
            c.arg("-C").arg(&d).args(a);
            c.status().map_err(|e| format!("{e}"))
        };
        assert!(git(&["init", "-q"])?.success());
        assert!(run(&d).is_err());
        let big = "let x = 1;\n".repeat(301);
        for r in "vendor/ok.rs|target/ok.rs|fuzz/target/ok.rs|crates/a/vendor/bad.rs".split('|') {
            wr(&d, r, &big)?;
        }
        let got = walk_files(&d, &d, "rs")?;
        assert_eq!(got, [d.join("crates/a/vendor/bad.rs")]);
        assert!(run(&d).is_err());
        wr(&d, "crates/a/vendor/bad.rs", "fn ok() {}\n")?;
        wr(&d, "extra.rs", &big)?;
        assert!(git(&["add", "extra.rs"])?.success());
        assert!(run(&d).is_err());
        wr(&d, "extra.rs", "fn ok() {}\n")?;
        run(&d)?;
        #[cfg(unix)]
        {
            let l = d.join("crates/a/link.rs");
            std::os::unix::fs::symlink(d.join("vendor/ok.rs"), l).map_err(|e| format!("{e}"))?;
            assert!(run(&d).is_err());
        }
        Ok(())
    }
}
