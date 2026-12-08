use std::net::{IpAddr, Ipv4Addr};

use http::header::{AUTHORIZATION, HOST};
use http::{Method, Request, StatusCode};
use serde_json::{Map, json};
use tr_engine::{ClockMode, ManualClock, PrivacyProfile, RngMode};

use super::{Gate, GateDecision, GatePass, RequestPeer};
use crate::rpc::RpcSettings;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn gate(value: serde_json::Value) -> Result<Gate, Box<dyn std::error::Error>> {
    let map: Map<String, serde_json::Value> = serde_json::from_value(value)?;
    let settings = RpcSettings::from_settings(&map, PrivacyProfile::UpstreamCompat)?;
    let clock = ClockMode::Manual(ManualClock::new(0));
    Ok(Gate::new(&settings, clock, RngMode::Seeded(3))?)
}

fn req(method: Method) -> Result<Request<()>, http::Error> {
    Request::builder()
        .method(method)
        .uri("/transmission/rpc")
        .header(HOST, "localhost")
        .body(())
}

/// Like `req`, but carries bad Basic credentials so failures count toward lockout.
fn bad_auth_req(method: Method) -> Result<Request<()>, http::Error> {
    Request::builder()
        .method(method)
        .uri("/transmission/rpc")
        .header(HOST, "localhost")
        .header(AUTHORIZATION, "Basic YmFkOmNyZWRz")
        .body(())
}

#[test]
fn options_preflight_precedes_basic_auth() -> TestResult {
    let gate = gate(json!({"rpc_authentication_required": true, "rpc_username": "u"}))?;
    let peer = RequestPeer::Tcp(IpAddr::V4(Ipv4Addr::LOCALHOST));
    let options = gate.check(peer, &req(Method::OPTIONS)?).ok_or("no reply")?;
    assert_eq!(options.status(), StatusCode::OK);
    let post = gate.check(peer, &req(Method::POST)?).ok_or("no reply")?;
    assert_eq!(post.status(), StatusCode::UNAUTHORIZED);
    Ok(())
}

#[test]
fn zero_threshold_is_clamped_and_live_update_applies() -> TestResult {
    let gate = gate(json!({
        "rpc_authentication_required": true, "rpc_username": "u",
        "anti_brute_force_enabled": true, "anti_brute_force_threshold": 0
    }))?;
    let peer = RequestPeer::Tcp(IpAddr::V4(Ipv4Addr::LOCALHOST));
    let first = gate
        .check(peer, &bad_auth_req(Method::POST)?)
        .ok_or("no reply")?;
    assert_eq!(first.status(), StatusCode::UNAUTHORIZED);
    let second = gate
        .check(peer, &bad_auth_req(Method::POST)?)
        .ok_or("no reply")?;
    assert_eq!(second.status(), StatusCode::FORBIDDEN);
    gate.set_anti_brute_force(false, 1);
    let third = gate
        .check(peer, &bad_auth_req(Method::POST)?)
        .ok_or("no reply")?;
    assert_eq!(third.status(), StatusCode::UNAUTHORIZED);
    Ok(())
}

fn tele(method: Method) -> Result<Request<()>, http::Error> {
    Request::builder()
        .method(method)
        .uri("/transmission/telemetry")
        .header(HOST, "localhost")
        .header("x-transmission-session-id", "x")
        .body(())
}

fn peer() -> RequestPeer {
    RequestPeer::Tcp(IpAddr::V4(Ipv4Addr::LOCALHOST))
}

fn denied_status(decision: GateDecision) -> Result<StatusCode, &'static str> {
    match decision {
        GateDecision::Respond(r) => Ok(r.status()),
        GateDecision::Pass(_) => Err("admitted"),
    }
}

#[test]
fn telemetry_route_enforces_gates_in_order() -> TestResult {
    let wl = gate(json!({"rpc_whitelist_enabled": true, "rpc_whitelist": "10.0.0.1"}))?;
    assert_eq!(
        denied_status(wl.admit(peer(), &tele(Method::GET)?))?,
        StatusCode::FORBIDDEN
    );
    let auth = gate(json!({"rpc_authentication_required": true, "rpc_username": "u"}))?;
    assert_eq!(
        denied_status(auth.admit(peer(), &tele(Method::GET)?))?,
        StatusCode::UNAUTHORIZED
    );
    let host = gate(json!({"rpc_host_whitelist_enabled": true, "rpc_host_whitelist": "other"}))?;
    let evil = Request::builder()
        .uri("/transmission/telemetry")
        .header(HOST, "evil.example")
        .body(())?;
    assert_eq!(
        denied_status(host.admit(peer(), &evil))?,
        StatusCode::MISDIRECTED_REQUEST
    );
    let open = gate(json!({}))?;
    let GateDecision::Respond(denied) = open.admit(peer(), &tele(Method::GET)?) else {
        return Err("admitted".into());
    };
    assert_eq!(denied.status(), StatusCode::CONFLICT);
    let token = denied
        .headers()
        .get("x-transmission-session-id")
        .ok_or("no token")?
        .clone();
    let with_token = |m: Method| {
        Request::builder()
            .method(m)
            .uri("/transmission/telemetry")
            .header(HOST, "localhost")
            .header("x-transmission-session-id", token.clone())
            .body(())
    };
    assert_eq!(
        denied_status(open.admit(peer(), &with_token(Method::POST)?))?,
        StatusCode::METHOD_NOT_ALLOWED
    );
    assert!(matches!(
        open.admit(peer(), &with_token(Method::GET)?),
        GateDecision::Pass(GatePass::Telemetry)
    ));
    let snap = open.telemetry_snapshot();
    assert_eq!(snap.http_status.get(7), Some(&1));
    assert_eq!(snap.http_status.get(6), Some(&1));
    Ok(())
}

#[test]
fn telemetry_abf_block_is_counted() -> TestResult {
    let gate = gate(json!({
        "rpc_authentication_required": true, "rpc_username": "u",
        "anti_brute_force_enabled": true, "anti_brute_force_threshold": 1
    }))?;
    let _ = gate.check(peer(), &bad_auth_req(Method::POST)?);
    let blocked = gate.check(peer(), &tele(Method::GET)?).ok_or("no reply")?;
    assert_eq!(blocked.status(), StatusCode::FORBIDDEN);
    let snap = gate.telemetry_snapshot();
    assert_eq!(snap.abf_blocks, 1);
    assert_eq!(snap.http_status.get(3), Some(&1));
    assert_eq!(snap.http_status.get(4), Some(&1));
    Ok(())
}

#[test]
fn counters_accumulate() -> TestResult {
    let gate = gate(json!({}))?;
    gate.record_rpc_request(3);
    gate.record_rpc_request(900);
    gate.record_batch();
    gate.record_method(8);
    gate.record_method(99);
    gate.record_watchdir(2, 1);
    gate.record_http_status(StatusCode::IM_A_TEAPOT);
    let snap = gate.telemetry_snapshot();
    assert_eq!(snap.requests_total, 2);
    assert_eq!(snap.latency_ms_buckets.get(1), Some(&1));
    assert_eq!(snap.latency_ms_buckets.get(5), Some(&1));
    assert_eq!((snap.batches_total, snap.by_method.get(8)), (1, Some(&1)));
    assert_eq!((snap.watchdir_added, snap.watchdir_errors), (2, 1));
    assert_eq!(snap.http_status.get(9), Some(&1));
    Ok(())
}
