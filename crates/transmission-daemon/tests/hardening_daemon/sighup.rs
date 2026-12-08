//! SIGHUP hardening: torn settings and in-place peer port rebind.

use std::fs;
use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, TcpListener, TcpStream, UdpSocket};
use std::time::{Duration, Instant};

use nix::sys::signal::Signal;
use serde_json::{Value, json};

use crate::common::{BIND_ATTEMPTS, Daemon, TestResult, bind_test_listener};
use crate::support::{rpc, torrent_count, wait_until};

const HASH: &str = "abcdefabcdefabcdefabcdefabcdefabcdefabcd";

type PortGuard = (TcpListener, UdpSocket, TcpListener, UdpSocket);

fn log_contains(daemon: &Daemon, needle: &str) -> bool {
    fs::read_to_string(daemon.directory.join("daemon.log")).is_ok_and(|log| log.contains(needle))
}

fn log_line_count(daemon: &Daemon) -> usize {
    fs::read_to_string(daemon.directory.join("daemon.log")).map_or(0, |log| log.lines().count())
}

fn reload_outcome(daemon: &Daemon, skip_lines: usize) -> Option<Result<(), String>> {
    let log = fs::read_to_string(daemon.directory.join("daemon.log")).ok()?;
    for line in log.lines().skip(skip_lines) {
        if line.contains("Settings reload complete") {
            return Some(Ok(()));
        }
        if let Some((_, detail)) = line.split_once("Settings reload failed:") {
            return Some(Err(detail.trim().to_owned()));
        }
    }
    None
}

fn reserve_dual_stack_port() -> io::Result<(u16, PortGuard)> {
    for _ in 0..BIND_ATTEMPTS {
        let tcp4 = bind_test_listener(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
        let port = tcp4.local_addr()?.port();
        let udp4 = match UdpSocket::bind((Ipv4Addr::LOCALHOST, port)) {
            Ok(sock) => sock,
            Err(err) if err.kind() == io::ErrorKind::AddrInUse => continue,
            Err(err) => return Err(err),
        };
        let tcp6 = match TcpListener::bind((Ipv6Addr::LOCALHOST, port)) {
            Ok(sock) => sock,
            Err(err) if err.kind() == io::ErrorKind::AddrInUse => continue,
            Err(err) => return Err(err),
        };
        let udp6 = match UdpSocket::bind((Ipv6Addr::LOCALHOST, port)) {
            Ok(sock) => sock,
            Err(err) if err.kind() == io::ErrorKind::AddrInUse => continue,
            Err(err) => return Err(err),
        };
        return Ok((port, (tcp4, udp4, tcp6, udp6)));
    }
    Err(io::Error::new(
        io::ErrorKind::AddrInUse,
        "no free dual-stack peer port",
    ))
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
    let settings = daemon.directory.join("settings.json");
    let mut rebound = None;
    let mut last_collision = String::new();
    for _ in 0..BIND_ATTEMPTS {
        let (port, guard) = reserve_dual_stack_port()?;
        let mut next: Value = serde_json::from_slice(&fs::read(&settings)?)?;
        if let Some(map) = next.as_object_mut() {
            map.insert("peer_port".into(), json!(port));
        }
        fs::write(&settings, next.to_string())?;
        let skip = log_line_count(&daemon);
        drop(guard);
        daemon.signal(Signal::SIGHUP)?;
        let mut outcome = None;
        wait_until("SIGHUP reload outcome logged", 8, || {
            outcome = reload_outcome(&daemon, skip);
            Ok(outcome.is_some())
        })?;
        match outcome {
            Some(Ok(())) => {
                rebound = Some(port);
                break;
            }
            Some(Err(detail))
                if detail
                    .to_ascii_lowercase()
                    .starts_with("address already in use") =>
            {
                last_collision = detail;
            }
            Some(Err(detail)) => {
                return Err(io::Error::other(format!("SIGHUP reload failed: {detail}")).into());
            }
            None => return Err(io::Error::other("missing SIGHUP reload outcome").into()),
        }
    }
    let port = rebound.ok_or_else(|| {
        io::Error::other(format!(
            "SIGHUP peer port rebind collided after {BIND_ATTEMPTS} attempts: {last_collision}"
        ))
    })?;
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
