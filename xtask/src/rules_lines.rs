use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const MAX_RS_LINES: usize = 300;
const WARN_RS_LINES: usize = 260;
const MAX_MD_LINES: usize = 300;
const MAX_MD_WIDTH: usize = 120;

const IMMUTABLE_PREFIXES: &[&str] = &[
    "vendor/",
    "tools/advisory-db/",
    "upstream/",
    "rewrite-plan/",
    "crates/tr-codec/tests/fixtures/",
];

const ALLOWED_NON_RUST: &str = "\
Cargo.toml|xtask/Cargo.toml|crates/tr-codec/Cargo.toml|crates/tr-engine/Cargo.toml|\
crates/transmission-daemon/Cargo.toml|crates/tr-harness/Cargo.toml|Cargo.lock|fuzz/Cargo.lock|\
.cargo/config.toml|rustfmt.toml|clippy.toml|deny.toml|fuzz/Cargo.toml|fuzz/deny.toml|\
docker/reference/Dockerfile|docker/reference/Dockerfile.dockerignore|docker/daemon/Dockerfile|\
docker/daemon/Dockerfile.dockerignore|docker/daemon/compose.yaml|docker/daemon/compose.vpn.yaml|\
docker/daemon/copy-sources.txt|docker/swarm/compose.yaml|.gitignore|.gitmodules|\
.github/workflows/ci.yml|COPYING|crates/tr-codec/data/public_suffix_list.dat|\
crates/tr-codec/data/PSL-LICENSE|crates/tr-harness/data/rpc-corpus.jsonl|\
crates/tr-harness/data/normalise.json|crates/tr-harness/data/allowlist.json";

pub fn run(root: &Path) -> Result<(), String> {
    let mut errors = Vec::new();
    check_rs_trees(root, &mut errors)?;
    check_md_tree(root, &mut errors)?;
    check_non_rust_list(root, &mut errors)?;
    if errors.is_empty() {
        return Ok(());
    }
    Err(errors.join("\n"))
}

fn check_rs_trees(root: &Path, errors: &mut Vec<String>) -> Result<(), String> {
    for dir in ["crates", "xtask", "fuzz"] {
        let base = root.join(dir);
        if !base.is_dir() {
            continue;
        }
        for path in walk_files(&base, "rs")? {
            let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            let rel = rel_display(root, &path);
            let lines = text.lines().count();
            if lines > MAX_RS_LINES {
                errors.push(format!("lines-rs: {rel} has {lines}L (max {MAX_RS_LINES})"));
            } else if lines > WARN_RS_LINES {
                eprintln!("warning: {rel} has {lines} lines (warn > {WARN_RS_LINES})");
            }
        }
    }
    Ok(())
}

fn check_md_tree(root: &Path, errors: &mut Vec<String>) -> Result<(), String> {
    let base = root.join("rewrite-plan");
    if !base.is_dir() {
        return Ok(());
    }
    for path in walk_files(&base, "md")? {
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        validate_md_text(&rel_display(root, &path), &text, errors);
    }
    Ok(())
}

pub fn validate_md_text(rel: &str, text: &str, errors: &mut Vec<String>) {
    let mut count = 0usize;
    for (idx, line) in text.lines().enumerate() {
        count += 1;
        let w = line.chars().count();
        if w > MAX_MD_WIDTH {
            errors.push(format!(
                "lines-md: {rel}:{} is {w}c (max {MAX_MD_WIDTH})",
                idx + 1
            ));
        }
    }
    if count > MAX_MD_LINES {
        errors.push(format!("lines-md: {rel} has {count}L (max {MAX_MD_LINES})"));
    }
}

fn check_non_rust_list(root: &Path, errors: &mut Vec<String>) -> Result<(), String> {
    let mut c = Command::new("git");
    let out = c.arg("-C").arg(root).args(["ls-files", "-z"]).output();
    let out = out.map_err(|e| format!("git ls-files: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git ls-files: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    for raw in out.stdout.split(|b| *b == 0).filter(|r| !r.is_empty()) {
        let path = String::from_utf8_lossy(raw);
        if !is_allowed_tracked_path(&path) {
            errors.push(format!("non-rust-list: disallowed `{path}`"));
        }
    }
    Ok(())
}

pub fn is_allowed_tracked_path(path: &str) -> bool {
    path.ends_with(".rs")
        || path.ends_with(".md")
        || path == "upstream"
        || IMMUTABLE_PREFIXES.iter().any(|p| path.starts_with(p))
        || ALLOWED_NON_RUST.split('|').any(|p| p == path)
}

fn walk_files(dir: &Path, ext: &str) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(cur) = stack.pop() {
        for entry in fs::read_dir(&cur).map_err(|e| format!("{}: {e}", cur.display()))? {
            let entry = entry.map_err(|e| format!("entry: {e}"))?;
            let ft = entry.file_type().map_err(|e| format!("filetype: {e}"))?;
            let path = entry.path();
            if ft.is_dir() {
                let name = path.file_name().and_then(|n| n.to_str());
                if !matches!(name, Some("target" | "vendor")) {
                    stack.push(path);
                }
            } else if ft.is_file() && path.extension().and_then(|e| e.to_str()) == Some(ext) {
                out.push(path);
            }
        }
    }
    out.sort();
    Ok(out)
}

fn rel_display(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_and_path_allowlist() {
        assert_eq!(ALLOWED_NON_RUST.split('|').count(), 31);
        assert!(is_allowed_tracked_path("Cargo.toml"));
        assert!(is_allowed_tracked_path("xtask/src/main.rs"));
        assert!(is_allowed_tracked_path("rewrite-plan/00-index.md"));
        assert!(is_allowed_tracked_path("upstream"));
        assert!(is_allowed_tracked_path("tools/advisory-db/SNAPSHOT"));
        assert!(is_allowed_tracked_path("vendor/foo/src/lib.rs"));
        assert!(!is_allowed_tracked_path("scripts/ci.sh"));
        assert!(!is_allowed_tracked_path("rust-toolchain.toml"));
    }

    #[test]
    fn md_limits_reject_long_lines_and_files() {
        let mut errs = Vec::new();
        validate_md_text("doc.md", &"a".repeat(121), &mut errs);
        assert_eq!(errs.len(), 1);
        errs.clear();
        validate_md_text("tall.md", &"x\n".repeat(301), &mut errs);
        assert_eq!(errs.len(), 1);
    }
}
