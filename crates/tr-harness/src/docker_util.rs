//! Shared Docker process, readiness and Linux worker validation helpers.
use std::io::{self, Read};
use std::path::Path;
use std::process::{Command, Output};
use std::thread;
use std::time::{Duration, Instant};

use crate::HarnessError;

pub(crate) type Result<T> = std::result::Result<T, HarnessError>;

pub(crate) fn fail(message: impl Into<String>) -> HarnessError {
    HarnessError::Argument(message.into())
}

pub(crate) fn run(mut command: Command) -> Result<Output> {
    Ok(command.output()?)
}

pub(crate) fn raw(args: &[&str]) -> Result<Output> {
    let mut command = Command::new("docker");
    command.args(args);
    run(command)
}

pub(crate) fn docker_text(args: &[&str]) -> Result<String> {
    let output = raw(args)?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().into())
    } else {
        Err(fail(format!(
            "Docker {} failed: {}",
            args.first().copied().unwrap_or("command"),
            String::from_utf8_lossy(&output.stderr).trim()
        )))
    }
}

pub(crate) fn docker_utf8(args: &[&str]) -> Result<String> {
    let mut command = Command::new("docker");
    command.args(args);
    output_text(command)
}

pub(crate) fn output_text(mut command: Command) -> Result<String> {
    let output = command.output()?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() {
        return Err(fail(format!(
            "Docker exited {}: {}",
            output.status,
            stderr.trim()
        )));
    }
    String::from_utf8(output.stdout)
        .map(|stdout| stdout.trim().to_owned())
        .map_err(|error| io::Error::other(error).into())
}

pub(crate) fn wait_for(
    duration: Duration,
    interval: Duration,
    timeout_message: &str,
    mut poll: impl FnMut() -> Result<bool>,
) -> Result<()> {
    let started = Instant::now();
    loop {
        if poll()? {
            return Ok(());
        }
        if started.elapsed() >= duration {
            return Err(fail(timeout_message));
        }
        thread::sleep(interval);
    }
}

pub(crate) fn validate_linux_elf(path: &Path, expected: Option<&str>) -> Result<&'static str> {
    let mut header = [0; 20];
    std::fs::File::open(path)?.read_exact(&mut header)?;
    if !header.starts_with(b"\x7fELF\x02\x01") {
        return Err(fail("worker must be a 64-bit little-endian Linux ELF"));
    }
    let actual = match header.get(18..) {
        Some([62, 0]) => "linux/amd64",
        Some([183, 0]) => "linux/arm64",
        _ => return Err(fail("unsupported Linux worker architecture")),
    };
    if let Some(expected) = expected
        && expected != actual
    {
        return Err(fail(format!("worker is {actual}, expected {expected}")));
    }
    Ok(actual)
}
