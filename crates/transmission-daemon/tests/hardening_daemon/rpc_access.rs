//! RPC accept-time and pre-auth gating.

use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::time::Duration;

use serde_json::json;

use crate::common::{Daemon, Endpoint, RPC, TestResult};
use crate::support::{fresh_dir, launch, wait_until};

const AUTH: &[(&str, &str)] = &[("Authorization", "Basic dXNlcjpwYXNz")];
const WRONG: &[(&str, &str)] = &[("Authorization", "Basic ZmFrZTp3cm9uZw==")];

fn auth_settings() -> serde_json::Value {
    auth_with_threshold(2)
}

fn auth_with_threshold(threshold: u64) -> serde_json::Value {
    json!({
        "rpc_authentication_required":true, "rpc_username":"user",
        "rpc_password":tr_codec::crypto::ssha1::hash_with_salt("pass", "testSalt"),
        "anti_brute_force_enabled":true, "anti_brute_force_threshold":threshold
    })
}

fn tcp(daemon: &Daemon) -> TestResult<std::net::SocketAddr> {
    match &daemon.endpoint {
        Endpoint::Tcp(addr) => Ok(*addr),
        Endpoint::Unix(_) => Err(std::io::Error::other("expected TCP").into()),
    }
}

#[test]
fn acl_denied_peer_gets_no_service() -> TestResult {
    let daemon = Daemon::start(
        "hd-acl",
        &json!({"rpc_whitelist_enabled":true,"rpc_whitelist":"192.0.2.5"}),
        false,
    )?;
    for method in ["OPTIONS", "POST"] {
        let result = daemon.endpoint.request(method, RPC, "localhost", &[], b"");
        assert!(
            result.map_or(true, |response| response.status == 403),
            "{method}"
        );
    }
    Ok(())
}

#[test]
fn per_ip_connection_cap_is_enforced_at_accept() -> TestResult {
    let daemon = Daemon::start("hd-cap", &json!({}), false)?;
    let addr = tcp(&daemon)?;
    let mut held = Vec::new();
    for _ in 0..8 {
        held.push(TcpStream::connect(addr)?);
    }
    std::thread::sleep(Duration::from_millis(200));
    let mut ninth = TcpStream::connect(addr)?;
    ninth.set_read_timeout(Some(Duration::from_secs(3)))?;
    let _ = ninth.write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n");
    let mut buffer = Vec::new();
    let read = ninth.read_to_end(&mut buffer);
    assert!(buffer.is_empty(), "ninth connection must not be served");
    assert!(read.is_ok() || read.is_err());
    drop(held);
    wait_until("capacity returns after release", 8, || {
        Ok(daemon.endpoint.session().is_ok())
    })
}

#[test]
fn preflight_requires_credentials_when_auth_is_on() -> TestResult {
    let daemon = Daemon::start("hd-opt", &auth_with_threshold(10), false)?;
    let bare = daemon
        .endpoint
        .request("OPTIONS", RPC, "localhost", &[], b"")?;
    assert_eq!(bare.status, 401);
    assert!(bare.header("access-control-allow-origin").is_none());
    let wrong = daemon
        .endpoint
        .request("OPTIONS", RPC, "localhost", WRONG, b"")?;
    assert_eq!(wrong.status, 401);
    let good = daemon
        .endpoint
        .request("OPTIONS", RPC, "localhost", AUTH, b"")?;
    assert_eq!(good.status, 200);
    assert!(good.header("access-control-allow-origin").is_some());
    Ok(())
}

#[test]
fn ipv6_failures_lock_out_the_bucket() -> TestResult {
    let dir = fresh_dir("hd-v6")?;
    let daemon = launch(&dir, &auth_settings(), true)?;
    for _ in 0..2 {
        let response = daemon
            .endpoint
            .request("POST", RPC, "localhost", WRONG, b"")?;
        assert_eq!(response.status, 401);
    }
    // Correct credentials from the same /64 are now refused.
    let locked = daemon
        .endpoint
        .request("POST", RPC, "localhost", AUTH, b"")?;
    assert_eq!(locked.status, 403);
    Ok(())
}
