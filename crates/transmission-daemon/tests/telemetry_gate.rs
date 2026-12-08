#![forbid(unsafe_code)]

pub mod common;
pub mod telemetry_support;

use std::time::Duration;

use serde_json::json;

use common::{Daemon, SESSION_ID, TestResult};
use telemetry_support::schema::assert_schema_v1;
use telemetry_support::{
    BASIC, PATH, assert_no_store, auth_settings, csrf, get, merged, ok_json, send,
};

const BAD_BASIC: &str = "Basic dXNlcjp3cm9uZw==";

fn status(d: &Daemon, m: &str, p: &str, c: telemetry_support::Creds) -> TestResult<u16> {
    let r = send(d, m, p, "localhost", c, b"")?;
    if p.contains("telemetry") {
        assert_no_store(&r);
    }
    Ok(r.status)
}

#[test]
fn gate_enforces_csrf_auth_ip_and_host_on_telemetry() -> TestResult {
    let hosts = json!({"rpc_host_whitelist_enabled":true,"rpc_host_whitelist":"ok.example"});
    let d = Daemon::start("tm-csrf-host", &hosts, false)?;
    let bad = get(&d, "bad.example", None, None)?;
    assert_eq!(bad.status, 421);
    assert_no_store(&bad);
    let challenge = get(&d, "ok.example", None, None)?;
    assert_no_store(&challenge);
    let token = csrf(&challenge)?;
    assert_schema_v1(&ok_json(&get(&d, "ok.example", None, Some(&token))?)?.1)?;

    let acl = json!({"rpc_whitelist_enabled":true,"rpc_whitelist":"192.0.2.5"});
    let ip = Daemon::start("tm-ip", &acl, false)?;
    let denied = get(&ip, "localhost", None, None)?;
    assert_eq!(denied.status, 403);
    assert_no_store(&denied);

    let auth = Daemon::start("tm-auth", &auth_settings(0), false)?;
    let unauthorized = get(&auth, "localhost", None, None)?;
    assert_eq!(unauthorized.status, 401);
    assert_no_store(&unauthorized);
    Ok(())
}

#[test]
fn host_whitelist_is_strict_for_telemetry_even_with_valid_basic_auth() -> TestResult {
    let extra = json!({"rpc_host_whitelist_enabled": true, "rpc_host_whitelist": "ok.example"});
    let settings = merged(auth_settings(0), extra);
    let d = Daemon::start("tm-strict-host", &settings, false)?;
    let denied = get(&d, "evil.example", Some(BASIC), None)?;
    assert_eq!(denied.status, 421);
    assert_no_store(&denied);
    let token = csrf(&get(&d, "ok.example", Some(BASIC), None)?)?;
    assert_schema_v1(&ok_json(&get(&d, "ok.example", Some(BASIC), Some(&token))?)?.1)?;
    // Upstream parity: valid Basic Auth still bypasses the Host check for POST rpc.
    let rpc = send(
        &d,
        "POST",
        common::RPC,
        "evil.example",
        (Some(BASIC), None),
        b"",
    )?;
    assert_eq!(rpc.status, 409);
    assert!(rpc.header(SESSION_ID).is_some());
    Ok(())
}

#[test]
fn route_variants_methods_and_custom_rpc_url() -> TestResult {
    let d = Daemon::start("tm-routes", &json!({}), false)?;
    let token = csrf(&get(&d, "localhost", None, None)?)?;
    let creds = (None, Some(token.as_str()));
    for path in [
        PATH,
        "/transmission/telemetry/",
        "/transmission/telemetry?foo=1",
    ] {
        assert_eq!(status(&d, "GET", path, creds)?, 200, "{path}");
    }
    assert_eq!(status(&d, "POST", PATH, creds)?, 405);
    assert_eq!(status(&d, "HEAD", PATH, creds)?, 501);
    assert_eq!(status(&d, "DELETE", PATH, creds)?, 501);

    let custom = Daemon::start("tm-custom-url", &json!({"rpc_url": "/custom/"}), false)?;
    let token = csrf(&send(
        &custom,
        "GET",
        "/custom/telemetry",
        "localhost",
        (None, None),
        b"",
    )?)?;
    let creds = (None, Some(token.as_str()));
    assert_eq!(status(&custom, "GET", "/custom/telemetry", creds)?, 200);
    // The default prefix is not served under a custom `rpc_url`.
    let stray = send(&custom, "GET", PATH, "localhost", creds, b"")?;
    assert_eq!(stray.status, 301);
    Ok(())
}

#[test]
fn live_abf_lockout_blocks_telemetry_with_403() -> TestResult {
    let extra = json!({"anti_brute_force_enabled": true, "anti_brute_force_threshold": 2});
    let settings = merged(auth_settings(0), extra);
    let d = Daemon::start("tm-abf", &settings, false)?;
    let mut codes = Vec::new();
    for _ in 0..4 {
        codes.push(status(&d, "GET", PATH, (Some(BAD_BASIC), None))?);
    }
    assert_eq!(codes.first(), Some(&401), "{codes:?}");
    assert_eq!(codes.last(), Some(&403), "{codes:?}");
    // Locked out: even valid credentials are refused.
    assert_eq!(status(&d, "GET", PATH, (Some(BASIC), None))?, 403);
    Ok(())
}

#[test]
fn cli_telemetry_fails_cleanly_without_credentials() -> TestResult {
    let d = Daemon::start("tm-cli-fail", &auth_settings(0), false)?;
    std::thread::sleep(Duration::from_millis(100));
    let out = telemetry_support::cli_output(&d, false)?;
    assert_ne!(out.status.code(), Some(0));
    assert!(out.stdout.is_empty());
    assert!(String::from_utf8_lossy(&out.stderr).contains("telemetry failed"));
    Ok(())
}
