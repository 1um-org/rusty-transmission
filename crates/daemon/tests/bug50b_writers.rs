// BUG-50b (D-1612) regression tests. Not translated from upstream.
// Upstream's fmt::print throws on a failed write, so the process ends non-zero; the daemon must
// not report success when its stdout is a full device.
use std::process::{Command, Stdio};

fn run_to_full_stdout(args: &[&str]) -> Option<std::process::ExitStatus> {
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .ok()?;
    Some(
        Command::new(env!("CARGO_BIN_EXE_transmission-daemon"))
            .args(args)
            .stdin(Stdio::null())
            .stdout(full)
            .stderr(Stdio::null())
            .status()
            .unwrap(),
    )
}

#[test]
fn dump_settings_to_full_device_fails() {
    let dir = format!(
        "{}/bug50b_daemon_{}",
        env!("CARGO_TARGET_TMPDIR"),
        std::process::id()
    );
    std::fs::create_dir_all(&dir).unwrap();
    let Some(st) = run_to_full_stdout(&["-d", "-g", &dir]) else {
        return; // no /dev/full on this host
    };
    let _ = std::fs::remove_dir_all(&dir);
    assert!(!st.success(), "exit status {st:?}");
}

#[test]
fn help_to_full_device_fails() {
    let Some(st) = run_to_full_stdout(&["--help"]) else {
        return;
    };
    assert!(!st.success(), "exit status {st:?}");
}
