// Shared helpers of the utils binary tests (RS-15). Included by `#[path = "common.rs"] mod common;`.
use std::process::Command;

/// Writes `torrent` to a temp file named after `prefix`/`name`, runs `transmission-edit <args> <file>` on it and
/// returns its stdout and the file bytes afterwards.
pub fn run_edit(prefix: &str, args: &[&str], torrent: &[u8], name: &str) -> (String, Vec<u8>) {
    let path = format!(
        "{}/{}_{}_{}.torrent",
        env!("CARGO_TARGET_TMPDIR"),
        prefix,
        name,
        std::process::id()
    );
    std::fs::write(&path, torrent).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_transmission-edit"))
        .args(args)
        .arg(&path)
        .output()
        .unwrap();
    let after = std::fs::read(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    (String::from_utf8_lossy(&out.stdout).into_owned(), after)
}
