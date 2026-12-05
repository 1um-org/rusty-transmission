//! Docker command and helper binary validation utilities.
use super::{Result, ensure, fail};
use std::ffi::OsStr;
use std::fs;
use std::io::{self, Read};
use std::path::Path;
use std::process::{Command, Output};

pub(super) const WORKER: &str = "/tmp/tr-harness";

pub(super) fn copy(source: impl AsRef<OsStr>, destination: impl AsRef<OsStr>) -> Result<()> {
    let mut cmd = Command::new("docker");
    cmd.arg("cp").arg(source).arg(destination);
    checked("docker cp", cmd.output()?)?;
    Ok(())
}

pub(super) fn docker(args: &[&str]) -> Result<Vec<u8>> {
    checked("docker", Command::new("docker").args(args).output()?)
}

pub(super) fn checked(action: &str, output: Output) -> Result<Vec<u8>> {
    ensure(
        output.status.success(),
        format!("{action}: {}", String::from_utf8_lossy(&output.stderr)),
    )?;
    Ok(output.stdout)
}

pub(super) fn as_text(output: Vec<u8>) -> Result<String> {
    Ok(String::from_utf8(output)
        .map_err(io::Error::other)?
        .trim()
        .to_owned())
}

pub(super) fn subnet_string(subnet: u8) -> String {
    subnet.to_string()
}

pub(super) fn validate_worker(path: &Path, platform: &str) -> Result<()> {
    let machine = match platform {
        "linux/arm64" => 183u16,
        "linux/amd64" => 62,
        _ => {
            return Err(fail(
                "TR_SWARM_HELPER_PLATFORM must be linux/arm64 or linux/amd64",
            ));
        }
    };
    let mut header = [0; 20];
    fs::File::open(path)?.read_exact(&mut header)?;
    ensure(
        header.starts_with(b"\x7fELF\x02\x01")
            && header.get(18..20) == Some(machine.to_le_bytes().as_slice()),
        "TR_HARNESS_LINUX must point to a Linux ELF tr-harness for the selected helper platform",
    )
}
