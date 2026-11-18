// BUG-50b (D-1612) regression tests. Not translated from upstream.
// A CLI whose stdout write fails must exit non-zero (upstream: fmt::print throws).
use std::process::{Command, Stdio};

fn help_to_full_device(exe: &str) -> Option<std::process::ExitStatus> {
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .ok()?;
    Some(
        Command::new(exe)
            .arg("--help")
            .stdin(Stdio::null())
            .stdout(full)
            .stderr(Stdio::null())
            .status()
            .unwrap(),
    )
}

#[test]
fn help_to_full_device_fails() {
    for exe in [
        env!("CARGO_BIN_EXE_transmission-edit"),
        env!("CARGO_BIN_EXE_transmission-show"),
        env!("CARGO_BIN_EXE_transmission-create"),
        env!("CARGO_BIN_EXE_transmission-remote"),
    ] {
        let Some(st) = help_to_full_device(exe) else {
            return; // no /dev/full on this host
        };
        assert!(!st.success(), "{exe}: exit status {st:?}");
    }
}
