#![forbid(unsafe_code)]

pub mod common;

use std::fs;
use std::io;
use std::os::unix::net::UnixStream;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use nix::sys::signal::Signal;
use serde_json::json;

use common::{Daemon, TestResult};

struct Reboot(Child);

impl Drop for Reboot {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

// Guards e155568d3: a socket file left by a SIGKILLed daemon must not block the next boot.
#[test]
fn persona_unix_socket_survives_sigkill_and_reboot() -> TestResult {
    let first = Daemon::start("persona-unix", &json!({}), true)?;
    let socket = first.directory.join("rpc");
    first.signal(Signal::SIGKILL)?;
    let deadline = Instant::now() + Duration::from_secs(5);
    while UnixStream::connect(&socket).is_ok() {
        if Instant::now() >= deadline {
            return Err(io::Error::other("killed daemon still accepts connections").into());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(
        fs::symlink_metadata(&socket).is_ok(),
        "SIGKILL should leave the stale socket file behind"
    );

    let mut second = Reboot(
        Command::new(env!("CARGO_BIN_EXE_transmission-daemon"))
            .env_clear()
            .args(["-f", "-g"])
            .arg(&first.directory)
            .arg("-x")
            .arg(first.directory.join("daemon2.pid"))
            .arg("--logfile")
            .arg(first.directory.join("daemon2.log"))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?,
    );
    let deadline = Instant::now() + Duration::from_secs(8);
    while UnixStream::connect(&socket).is_err() {
        if let Some(status) = second.0.try_wait()? {
            let log = fs::read_to_string(first.directory.join("daemon2.log")).unwrap_or_default();
            return Err(io::Error::other(format!("reboot exited {status}: {log}")).into());
        }
        if Instant::now() >= deadline {
            return Err(io::Error::other("rebooted daemon never listened").into());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let token = first.endpoint.session()?;
    let reply = first.endpoint.call(
        &token,
        &json!({"jsonrpc":"2.0","id":1,"method":"session_get","params":{"fields":["version"]}}),
    )?;
    assert_eq!(reply.status, 200);
    assert!(reply.json()?.pointer("/result/version").is_some());
    Ok(())
}
