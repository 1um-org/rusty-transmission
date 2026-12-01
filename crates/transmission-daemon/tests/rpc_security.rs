#![forbid(unsafe_code)]

pub mod common;

use std::fs;
use std::os::unix::fs::MetadataExt as _;
use std::time::{Duration, Instant};

use nix::sys::signal::Signal;

use serde_json::json;
use transmission_daemon::rpc::RpcBind;

use common::{Daemon, Endpoint, RPC, Response, SESSION_ID, TestResult};

fn common_headers(response: &Response) {
    assert_eq!(response.header("server"), Some("Transmission"));
    assert_eq!(response.header("x-frame-options"), Some("SAMEORIGIN"));
    assert_eq!(
        response.header("content-security-policy"),
        Some("frame-ancestors 'self'")
    );
    assert!(
        response
            .header("date")
            .is_some_and(|value| value.ends_with(" GMT"))
    );
}

#[test]
fn method_redirect_host_and_csrf_status_order() -> TestResult {
    let mut daemon = Daemon::start(
        "rpc-gate",
        &json!({"rpc_host_whitelist_enabled":true,"rpc_host_whitelist":"allowed.example"}),
        false,
    )?;
    for (method, path, host, status) in [
        ("PATCH", RPC, "unlisted.example", 501),
        ("GET", "/", "unlisted.example", 301),
        ("POST", RPC, "unlisted.example", 421),
        ("POST", RPC, "allowed.example", 409),
        ("GET", RPC, "localhost", 409),
    ] {
        let response = daemon.endpoint.request(method, path, host, &[], b"")?;
        assert_eq!(response.status, status, "{method} {path} {host}");
        common_headers(&response);
        if status == 301 {
            assert_eq!(response.header("location"), Some("/transmission/web/"));
        }
    }
    let token = daemon.endpoint.session()?;
    assert_eq!(token.len(), 48);
    let response =
        daemon
            .endpoint
            .request("GET", RPC, "localhost", &[(SESSION_ID, &token)], b"")?;
    assert_eq!(response.status, 405);
    common_headers(&response);
    let preflight = daemon
        .endpoint
        .request("OPTIONS", RPC, "localhost", &[], b"")?;
    assert_eq!(preflight.status, 200);
    assert!(preflight.header("access-control-allow-origin").is_some());
    common_headers(&preflight);
    let reply = daemon.endpoint.call(
        &token,
        &json!({"jsonrpc":"2.0","id":1,"method":"session_get","params":{"fields":["version"]}}),
    )?;
    assert_eq!(reply.status, 200);
    assert!(reply.json()?.pointer("/result/version").is_some());
    daemon.signal(Signal::SIGTERM)?;
    daemon.wait(Instant::now() + Duration::from_secs(8))
}

#[test]
fn addresses_and_basic_auth_are_checked_before_dispatch() -> TestResult {
    let denied = Daemon::start(
        "rpc-denied",
        &json!({"rpc_whitelist_enabled":true,"rpc_whitelist":"192.0.2.5;::1"}),
        false,
    )?;
    let response = denied
        .endpoint
        .request("PATCH", RPC, "localhost", &[], b"")?;
    assert_eq!(response.status, 403);
    common_headers(&response);

    let authenticated = Daemon::start(
        "rpc-basic",
        &json!({
            "rpc_whitelist_enabled":true, "rpc_whitelist":"192.0.2.5;127.0.0.1,::1",
            "rpc_authentication_required":true, "rpc_username":"user",
            "rpc_password":tr_codec::crypto::ssha1::hash_with_salt("pass", "testSalt"),
            "anti_brute_force_enabled":true, "anti_brute_force_threshold":2,
            "rpc_host_whitelist_enabled":true, "rpc_host_whitelist":"allowed.example"
        }),
        false,
    )?;
    let response = authenticated
        .endpoint
        .request("GET", "/", "localhost", &[], b"")?;
    assert_eq!(response.status, 401);
    assert_eq!(
        response.header("www-authenticate"),
        Some("Basic realm=\"Transmission\"")
    );
    common_headers(&response);
    let response = authenticated.endpoint.request(
        "POST",
        RPC,
        "unlisted.example",
        &[("Authorization", "Basic dXNlcjpwYXNz")],
        b"",
    )?;
    assert_eq!(response.status, 409);
    for _ in 0..2 {
        let wrong = authenticated.endpoint.request(
            "POST",
            RPC,
            "localhost",
            &[("Authorization", "Basic ZmFrZTp3cm9uZw==")],
            b"",
        )?;
        assert_eq!(wrong.status, 401);
        common_headers(&wrong);
    }
    let locked = authenticated.endpoint.request(
        "POST",
        RPC,
        "localhost",
        &[("Authorization", "Basic dXNlcjpwYXNz")],
        b"",
    )?;
    assert_eq!(locked.status, 403);
    common_headers(&locked);
    Ok(())
}

#[test]
fn unix_socket_mode_and_acl_exemptions() -> TestResult {
    let long = format!("unix:/{}", "a".repeat(107));
    assert!(RpcBind::parse(&long, 0).is_err());
    assert!(RpcBind::parse("unix:relative.sock", 0).is_err());
    let daemon = Daemon::start(
        "rpc-unix",
        &json!({
            "rpc_whitelist_enabled":true, "rpc_whitelist":"192.0.2.5",
            "rpc_host_whitelist_enabled":true, "rpc_host_whitelist":"allowed.example"
        }),
        true,
    )?;
    let Endpoint::Unix(path) = &daemon.endpoint else {
        return Err(std::io::Error::other("expected Unix RPC socket").into());
    };
    assert_eq!(fs::metadata(path)?.mode() & 0o777, 0o750);
    let challenge = daemon
        .endpoint
        .request("POST", RPC, "unlisted.example", &[], b"")?;
    assert_eq!(challenge.status, 409);
    common_headers(&challenge);
    Ok(())
}

#[test]
fn not_found_escapes_inert_query_text_with_and_without_csrf() -> TestResult {
    let daemon = Daemon::start("rpc-404", &json!({}), false)?;
    let token = daemon.endpoint.session()?;
    for (path, headers) in [
        ("/transmission/web/missing?q='a'&b=c", Vec::new()),
        (
            "/transmission/missing?q='a'&b=c",
            vec![(SESSION_ID, token.as_str())],
        ),
    ] {
        let response = daemon
            .endpoint
            .request("GET", path, "localhost", &headers, b"")?;
        assert_eq!(response.status, 404);
        common_headers(&response);
        let html = String::from_utf8(response.body)?;
        assert!(html.contains("q=&#39;a&#39;&amp;b=c"));
        assert!(!html.contains("q='a'&b=c"));
    }
    let bad = daemon.endpoint.request(
        "GET",
        "/transmission/web/missing?q=<a&b=\"c\">",
        "localhost",
        &[],
        b"",
    )?;
    assert_eq!(bad.status, 400);
    let body = String::from_utf8(bad.body)?;
    assert!(!body.contains("<a") && !body.contains("\"c\""));
    Ok(())
}
