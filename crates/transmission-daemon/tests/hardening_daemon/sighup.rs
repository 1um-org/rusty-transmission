//! SIGHUP hardening: torn settings and in-place peer port rebind.

use std::fs;
use std::io;
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::time::{Duration, Instant};

use nix::sys::signal::Signal;
use serde_json::{Value, json};

use crate::common::{BIND_ATTEMPTS, Daemon, TestResult, pick_test_addr};
use crate::support::{rpc, torrent_count, wait_until};

const HASH: &str = "abcdefabcdefabcdefabcdefabcdefabcdefabcd";

fn log_contains(daemon: &Daemon, needle: &str) -> bool {
    fs::read_to_string(daemon.directory.join("daemon.log")).is_ok_and(|log| log.contains(needle))
}

fn session_value(daemon: &Daemon, token: &str, field: &str) -> TestResult<Value> {
    let reply = rpc(
        &daemon.endpoint,
        token,
        "session_get",
        json!({"fields":[field]}),
    )?;
    Ok(reply
        .pointer(&format!("/result/{field}"))
        .cloned()
        .unwrap_or(Value::Null))
}

#[test]
fn sighup_with_zero_byte_settings_keeps_running_config() -> TestResult {
    let mut daemon = Daemon::start("hd-empty", &json!({"speed_limit_down": 17}), false)?;
    let token = daemon.endpoint.session()?;
    assert_eq!(
        session_value(&daemon, &token, "speed_limit_down")?,
        json!(17)
    );
    fs::write(daemon.directory.join("settings.json"), b"")?;
    daemon.signal(Signal::SIGHUP)?;
    wait_until("reload outcome logged", 8, || {
        Ok(log_contains(&daemon, "Settings reload failed")
            || log_contains(&daemon, "Settings reload complete"))
    })?;
    // Either the backup was recovered (17) or the reload was rejected (17); never defaults.
    assert_eq!(
        session_value(&daemon, &token, "speed_limit_down")?,
        json!(17)
    );
    let settings = fs::read(daemon.directory.join("settings.json"))?;
    let kept = settings.is_empty() || serde_json::from_slice::<Value>(&settings).is_ok();
    assert!(kept);
    daemon.signal(Signal::SIGTERM)?;
    daemon.wait(Instant::now() + Duration::from_secs(8))
}

#[test]
fn sighup_peer_port_change_rebinds_and_keeps_torrents() -> TestResult {
    let mut daemon = Daemon::start("hd-rebind", &json!({}), false)?;
    let token = daemon.endpoint.session()?;
    let added = rpc(
        &daemon.endpoint,
        &token,
        "torrent_add",
        json!({"filename": format!("magnet:?xt=urn:btih:{HASH}"), "paused": true}),
    )?;
    assert!(added.pointer("/result/torrent_added").is_some(), "{added}");
    let port = (0..BIND_ATTEMPTS)
        .find_map(|_| {
            let p = pick_test_addr(false).ok()?.port();
            UdpSocket::bind(("127.0.0.1", p)).ok()?;
            TcpListener::bind(("::1", p)).ok()?;
            UdpSocket::bind(("::1", p)).ok()?;
            Some(p)
        })
        .ok_or_else(|| io::Error::other("no free dual-stack peer port"))?;
    let settings = daemon.directory.join("settings.json");
    let mut next: Value = serde_json::from_slice(&fs::read(&settings)?)?;
    if let Some(map) = next.as_object_mut() {
        map.insert("peer_port".into(), json!(port));
    }
    fs::write(&settings, next.to_string())?;
    daemon.signal(Signal::SIGHUP)?;
    wait_until("peer port applied", 8, || {
        Ok(session_value(&daemon, &token, "peer_port")? == json!(port))
    })?;
    wait_until("peer listener rebound", 8, || {
        Ok(TcpStream::connect(("127.0.0.1", port)).is_ok())
    })?;
    assert_eq!(torrent_count(&daemon.endpoint, &token)?, 1);
    daemon.signal(Signal::SIGTERM)?;
    daemon.wait(Instant::now() + Duration::from_secs(8))
}
