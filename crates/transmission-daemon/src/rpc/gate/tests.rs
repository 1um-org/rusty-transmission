use std::net::{IpAddr, Ipv4Addr};

use http::header::{AUTHORIZATION, HOST};
use http::{Method, Request, StatusCode};
use serde_json::{Map, json};
use tr_engine::{ClockMode, ManualClock, PrivacyProfile, RngMode};

use super::{Gate, RequestPeer};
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
