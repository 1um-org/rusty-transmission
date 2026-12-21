use std::io;
use std::time::Duration;

use http::header::{AUTHORIZATION, HOST, LOCATION, WWW_AUTHENTICATE};
use http::{HeaderValue, Method, Request, StatusCode};
use http_body_util::BodyExt as _;
use serde_json::{Map, Value, json};
use tr_engine::{ClockMode, ManualClock, PrivacyProfile, RngMode};

use crate::rpc::{
    RpcSettings,
    gate::{Gate, RequestPeer},
};

#[path = "rpc_codec_tests.rs"]
mod codec_tests;
#[path = "rpc_listener_tests.rs"]
mod listener_tests;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

const SESSION: &str = "x-transmission-session-id";
const HEADERS: &[(&str, &str)] = &[
    ("server", "Transmission"),
    ("x-frame-options", "SAMEORIGIN"),
    ("content-security-policy", "frame-ancestors 'self'"),
];

fn settings(value: Value) -> TestResult<RpcSettings> {
    let values = value
        .as_object()
        .ok_or_else(|| io::Error::other("missing test settings map"))?;
    Ok(RpcSettings::from_settings(
        values,
        PrivacyProfile::UpstreamCompat,
    )?)
}

fn gate(value: Value) -> TestResult<(Gate, ManualClock)> {
    let clock = ManualClock::new(0);
    let gate = Gate::new(
        &settings(value)?,
        ClockMode::Manual(clock.clone()),
        RngMode::Seeded(11),
    )?;
    Ok((gate, clock))
}

fn request(method: Method, path: &str, host: &str) -> TestResult<Request<()>> {
    Ok(Request::builder()
        .method(method)
        .uri(path)
        .header(HOST, host)
        .body(())?)
}

fn denied(
    gate: &Gate,
    peer: RequestPeer,
    req: &Request<()>,
    status: StatusCode,
) -> TestResult<crate::rpc::codec::HttpResponse> {
    let response = gate
        .check(peer, req)
        .ok_or_else(|| io::Error::other("gate allowed request"))?;
    assert_eq!(response.status(), status);
    for &(name, value) in HEADERS {
        assert_eq!(
            response
                .headers()
                .get(name)
                .and_then(|item| item.to_str().ok()),
            Some(value)
        );
    }
    assert!(response.headers().contains_key("date"));
    Ok(response)
}

#[test]
fn ip_admission_precedes_methods_and_unix_bypasses_ip_policy() -> TestResult {
    let (gate, _) =
        gate(json!({"rpc_whitelist_enabled":true,"rpc_whitelist":"127.0.0.*; 10.1.*"}))?;
    let remote = RequestPeer::Tcp("192.0.2.5".parse()?);
    let mapped = RequestPeer::Tcp("::ffff:127.0.0.1".parse()?);
    let options = request(Method::OPTIONS, "/transmission/rpc", "localhost")?;
    denied(&gate, remote, &options, StatusCode::FORBIDDEN)?;
    let cors = denied(&gate, mapped, &options, StatusCode::OK)?;
    assert_eq!(
        cors.headers().get("access-control-allow-origin"),
        Some(&HeaderValue::from_static("*"))
    );
    let unsupported = request(Method::PATCH, "/transmission/rpc", "localhost")?;
    denied(&gate, mapped, &unsupported, StatusCode::NOT_IMPLEMENTED)?;
    let probe = request(Method::POST, "/transmission/rpc", "outside.example")?;
    denied(&gate, RequestPeer::Unix, &probe, StatusCode::CONFLICT)?;
    Ok(())
}

#[test]
fn auth_challenge_precedes_redirect_and_success_resets_failure_count() -> TestResult {
    let password = tr_codec::crypto::ssha1::hash_with_salt("pass", "testSalt");
    let (gate, clock) = gate(json!({
        "rpc_authentication_required":true, "rpc_username":"user", "rpc_password":password,
        "anti_brute_force_enabled":true, "anti_brute_force_threshold":2,
        "rpc_whitelist_enabled":false
    }))?;
    let peer = RequestPeer::Tcp("192.0.2.20".parse()?);
    let mut probe = request(Method::POST, "/elsewhere", "outside.example")?;
    probe.headers_mut().insert(
        AUTHORIZATION,
        HeaderValue::from_static("Basic ZmFrZTp3cm9uZw=="),
    );
    let challenge = denied(&gate, peer, &probe, StatusCode::UNAUTHORIZED)?;
    assert_eq!(
        challenge.headers().get(WWW_AUTHENTICATE),
        Some(&HeaderValue::from_static("Basic realm=\"Transmission\""))
    );
    probe.headers_mut().insert(
        AUTHORIZATION,
        HeaderValue::from_static("Basic dXNlcjpwYXNz"),
    );
    let redirect = denied(&gate, peer, &probe, StatusCode::MOVED_PERMANENTLY)?;
    assert_eq!(
        redirect.headers().get(LOCATION),
        Some(&HeaderValue::from_static("/transmission/web/"))
    );
    probe.headers_mut().insert(
        AUTHORIZATION,
        HeaderValue::from_static("Basic ZmFrZTp3cm9uZw=="),
    );
    denied(&gate, peer, &probe, StatusCode::UNAUTHORIZED)?;
    denied(&gate, peer, &probe, StatusCode::UNAUTHORIZED)?;
    denied(&gate, peer, &probe, StatusCode::FORBIDDEN)?;
    clock.advance(Duration::from_secs(301));
    denied(&gate, peer, &probe, StatusCode::UNAUTHORIZED)?;
    Ok(())
}

#[test]
fn live_anti_brute_force_update_clamps_zero_threshold_to_one() -> TestResult {
    let password = tr_codec::crypto::ssha1::hash_with_salt("pass", "testSalt");
    let (gate, _clock) = gate(json!({
        "rpc_authentication_required":true, "rpc_username":"user", "rpc_password":password,
        "anti_brute_force_enabled":false, "rpc_whitelist_enabled":false
    }))?;
    gate.set_anti_brute_force(true, 0);
    let peer = RequestPeer::Tcp("192.0.2.21".parse()?);
    let mut probe = request(Method::POST, "/transmission/rpc", "localhost")?;
    probe.headers_mut().insert(
        AUTHORIZATION,
        HeaderValue::from_static("Basic ZmFrZTp3cm9uZw=="),
    );
    denied(&gate, peer, &probe, StatusCode::UNAUTHORIZED)?;
    denied(&gate, peer, &probe, StatusCode::FORBIDDEN)?;
    Ok(())
}

#[tokio::test]
async fn path_host_csrf_and_method_stage_order() -> TestResult {
    let (gate, clock) = gate(json!({
        "rpc_whitelist_enabled":false,"rpc_host_whitelist_enabled":true,
        "rpc_host_whitelist":"known.example; *.inside.example"
    }))?;
    let peer = RequestPeer::Tcp("127.0.0.1".parse()?);
    let outside = request(Method::POST, "/", "wrong.example")?;
    denied(&gate, peer, &outside, StatusCode::MOVED_PERMANENTLY)?;
    let web = request(Method::GET, "/transmission/web/", "wrong.example")?;
    denied(&gate, peer, &web, StatusCode::NOT_FOUND)?;
    let invalid_host = request(Method::POST, "/transmission/rpc", "wrong.example")?;
    denied(&gate, peer, &invalid_host, StatusCode::MISDIRECTED_REQUEST)?;
    for host in [
        "localhost",
        "known.example:9091",
        "sub.inside.example",
        "[::1]:9091",
    ] {
        let request = request(Method::POST, "/transmission/rpc", host)?;
        denied(&gate, peer, &request, StatusCode::CONFLICT)?;
    }
    let mut request = request(Method::POST, "/transmission/rpc/", "known.example")?;
    let conflict = denied(&gate, peer, &request, StatusCode::CONFLICT)?;
    let token = conflict
        .headers()
        .get(SESSION)
        .cloned()
        .ok_or_else(|| io::Error::other("missing session token"))?;
    assert_eq!(token.as_bytes().len(), 48);
    assert_eq!(
        conflict.headers().get("x-transmission-rpc-version"),
        Some(&HeaderValue::from_static("6.0.1"))
    );
    request.headers_mut().insert(SESSION, token.clone());
    assert!(gate.check(peer, &request).is_none());
    *request.method_mut() = Method::GET;
    denied(&gate, peer, &request, StatusCode::METHOD_NOT_ALLOWED)?;
    *request.uri_mut() = "/transmission/missing?a=1&b=2".parse()?;
    let unknown = denied(&gate, peer, &request, StatusCode::NOT_FOUND)?;
    let body = unknown.into_body().collect().await?.to_bytes();
    assert!(std::str::from_utf8(&body)?.contains("&amp;"));
    clock.advance(Duration::from_secs(3600));
    let rotated = denied(&gate, peer, &request, StatusCode::CONFLICT)?;
    assert_ne!(rotated.headers().get(SESSION), Some(&token));
    Ok(())
}

#[test]
fn rpc_rpc_settings_bind_validation() -> TestResult {
    let bad = format!("unix:/{}", "a".repeat(107));
    assert!(settings(json!({"rpc_bind_address":bad})).is_err());
    assert!(settings(json!({"rpc_bind_address":"not-an-ip"})).is_err());
    assert_eq!(
        RpcSettings::from_settings(&Map::new(), PrivacyProfile::UpstreamCompat)?.socket_mode,
        0o750
    );
    Ok(())
}

#[test]
fn auth_failure_ledger_evicts_the_least_recent_address() {
    use std::net::{IpAddr, Ipv4Addr};

    let address = |offset| IpAddr::V4(Ipv4Addr::from(0xc612_0000_u32 + offset));
    let mut attempts = crate::rpc::auth::Attempts::default();
    for offset in 0..4096 {
        attempts.failed(address(offset), 0);
    }
    assert!(attempts.blocked(address(0), 1, 1));
    attempts.failed(address(4096), 1);
    assert!(!attempts.blocked(address(1), 1, 1));
    assert!(attempts.blocked(address(0), 1, 1));
    assert!(attempts.blocked(address(4096), 1, 1));
    assert!(!attempts.blocked(address(0), 1, 300));
}

#[test]
fn healthcheck_probe_enforces_auth_and_csrf_and_counts_separately() -> TestResult {
    use crate::healthcheck::{PROBE_HEADER, PROBE_HEADER_VALUE};

    let password = tr_codec::crypto::ssha1::hash_with_salt("pass", "testSalt");
    let (gate, _) = gate(json!({
        "rpc_authentication_required": true, "rpc_username": "user", "rpc_password": password,
        "rpc_whitelist_enabled": false
    }))?;
    let peer = RequestPeer::Tcp("127.0.0.1".parse()?);
    let mut probe = request(Method::POST, "/transmission/rpc/", "localhost")?;
    probe
        .headers_mut()
        .insert(PROBE_HEADER, HeaderValue::from_static(PROBE_HEADER_VALUE));
    denied(&gate, peer, &probe, StatusCode::UNAUTHORIZED)?;
    assert_eq!(gate.telemetry_snapshot().rpc_healthcheck_probes, 0);

    probe.headers_mut().insert(
        AUTHORIZATION,
        HeaderValue::from_static("Basic dXNlcjpwYXNz"),
    );
    let conflict = denied(&gate, peer, &probe, StatusCode::CONFLICT)?;
    let token = conflict
        .headers()
        .get(SESSION)
        .cloned()
        .ok_or("missing session token")?;
    assert_eq!(gate.telemetry_snapshot().rpc_healthcheck_probes, 0);

    probe.headers_mut().insert(SESSION, token.clone());
    assert!(gate.check(peer, &probe).is_none());
    let mut client = request(Method::POST, "/transmission/rpc/", "localhost")?;
    client.headers_mut().insert(
        AUTHORIZATION,
        HeaderValue::from_static("Basic dXNlcjpwYXNz"),
    );
    client.headers_mut().insert(SESSION, token.clone());
    assert!(gate.check(peer, &client).is_none());
    let mut tele = request(Method::GET, "/transmission/telemetry", "localhost")?;
    tele.headers_mut().insert(
        AUTHORIZATION,
        HeaderValue::from_static("Basic dXNlcjpwYXNz"),
    );
    tele.headers_mut()
        .insert(PROBE_HEADER, HeaderValue::from_static(PROBE_HEADER_VALUE));
    tele.headers_mut().insert(SESSION, token);
    assert!(gate.check(peer, &tele).is_none());

    let snap = gate.telemetry_snapshot();
    assert_eq!(snap.rpc_healthcheck_probes, 1);
    assert_eq!(snap.http_status.get(3), Some(&0));
    assert_eq!(snap.http_status.get(7), Some(&0));
    Ok(())
}
