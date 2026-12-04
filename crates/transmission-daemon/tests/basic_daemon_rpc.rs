//! Basic daemon RPC regressions: CORS preflight under Basic Auth, anti-brute-force clamping,
//! numeric CLI flag errors, live session-set toggles, and large or indexed torrent requests.
#![forbid(unsafe_code)]

pub mod common;

use std::collections::BTreeSet;
use std::process::{Command, Stdio};
use std::time::Duration;

use serde_json::{Value, json};
use tr_codec::crypto::sha1_digest;
use tr_codec::crypto::ssha1::hash_with_salt;
use tr_codec::metainfo::{MakemetaInput, makemeta};

use common::{Daemon, RPC, Response, SESSION_ID, TestResult};

const AUTH: &str = "Basic dXNlcjpwYXNz";
const WRONG: &str = "Basic ZmFrZTp3cm9uZw==";

/// RPC settings with Basic Auth required; `extra` overrides anti-brute-force knobs.
fn auth_settings(extra: &Value) -> Value {
    let mut settings = json!({
        "rpc_authentication_required": true, "rpc_username": "user",
        "rpc_password": hash_with_salt("pass", "testSalt"),
    });
    if let (Some(base), Some(extra)) = (settings.as_object_mut(), extra.as_object()) {
        base.extend(extra.clone());
    }
    settings
}

fn post(daemon: &Daemon, token: &str, auth: &str, body: &Value) -> TestResult<Response> {
    let mut headers = vec![("Authorization", auth)];
    if !token.is_empty() {
        headers.push((SESSION_ID, token));
    }
    daemon.endpoint.request(
        "POST",
        RPC,
        "localhost",
        &headers,
        &serde_json::to_vec(body)?,
    )
}

/// Obtains a CSRF token with valid credentials; Basic Auth is checked before CSRF.
fn session_with_auth(daemon: &Daemon) -> TestResult<String> {
    let response = post(daemon, "", AUTH, &json!({}))?;
    assert_eq!(response.status, 409);
    Ok(response
        .header(SESSION_ID)
        .ok_or_else(|| std::io::Error::other("missing CSRF session"))?
        .to_owned())
}

fn rpc_call(method: &str, params: &Value) -> Value {
    json!({"jsonrpc":"2.0","id":1,"method":method,"params":params})
}

/// Sends a session_get with the given credentials and returns the HTTP status.
fn status_with(daemon: &Daemon, token: &str, auth: &str) -> TestResult<u16> {
    let body = rpc_call("session_get", &json!({"fields":["version"]}));
    Ok(post(daemon, token, auth, &body)?.status)
}

fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let word = chunk
            .iter()
            .zip([16u32, 8, 0])
            .fold(0u32, |acc, (byte, shift)| acc | (u32::from(*byte) << shift));
        for index in 0..4usize {
            if index <= chunk.len() {
                let bits = (word >> (18 - 6 * index as u32)) & 63;
                out.push(TABLE.get(bits as usize).copied().map_or('=', char::from));
            } else {
                out.push('=');
            }
        }
    }
    out
}

fn metainfo(name: &str, seed: u8) -> TestResult<Vec<u8>> {
    let data = [seed; 10];
    Ok(makemeta(&MakemetaInput {
        name,
        files: &[(name, 10)],
        piece_size: 16384,
        piece_hashes: &[sha1_digest(&data)],
        ..MakemetaInput::default()
    })?)
}

/// Adds a torrent via base64 metainfo, with optional extra params padding the JSON body.
fn add(
    daemon: &Daemon,
    token: &str,
    bytes: &[u8],
    extra: Option<(&str, String)>,
) -> TestResult<Value> {
    let mut params = json!({"metainfo": base64(bytes), "paused": true});
    if let (Some((key, value)), Some(map)) = (extra, params.as_object_mut()) {
        map.insert(key.to_owned(), Value::String(value));
    }
    let response = post(daemon, token, "", &rpc_call("torrent_add", &params))?;
    assert_eq!(response.status, 200);
    let reply = response.json()?;
    assert!(reply.get("error").is_none(), "torrent_add failed: {reply}");
    Ok(reply)
}

fn torrent_rows(daemon: &Daemon, token: &str, ids: Option<&Value>) -> TestResult<Vec<Value>> {
    let mut params = json!({"fields": ["id", "hash_string", "name"]});
    if let (Some(ids), Some(map)) = (ids, params.as_object_mut()) {
        map.insert("ids".to_owned(), ids.clone());
    }
    let response = post(daemon, token, "", &rpc_call("torrent_get", &params))?;
    assert_eq!(response.status, 200);
    Ok(response
        .json()?
        .pointer("/result/torrents")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default())
}

/// CORS preflight is answered before Basic Auth, while real POSTs still require credentials.
#[test]
fn cors_preflight_answers_200_with_basic_auth_enabled() -> TestResult {
    let daemon = Daemon::start("basic-cors", &auth_settings(&json!({})), false)?;
    let preflight = daemon
        .endpoint
        .request("OPTIONS", RPC, "localhost", &[], b"")?;
    assert_eq!(preflight.status, 200);
    assert_eq!(preflight.header("access-control-allow-origin"), Some("*"));
    assert_eq!(
        preflight.header("access-control-allow-methods"),
        Some("GET, POST, OPTIONS")
    );
    assert!(
        preflight
            .header("access-control-allow-headers")
            .is_some_and(|value| value.contains("Authorization"))
    );
    let unauthenticated = daemon
        .endpoint
        .request("POST", RPC, "localhost", &[], b"")?;
    assert_eq!(unauthenticated.status, 401);
    Ok(())
}

/// Threshold 0 must clamp to 1: loopback is not blocked before any failure, and one failure locks.
#[test]
fn anti_brute_force_threshold_zero_clamps_to_one() -> TestResult {
    let daemon = Daemon::start(
        "basic-abf-zero",
        &auth_settings(&json!({"anti_brute_force_enabled": true, "anti_brute_force_threshold": 0})),
        false,
    )?;
    let token = session_with_auth(&daemon)?;
    assert_eq!(
        status_with(&daemon, &token, AUTH)?,
        200,
        "loopback locked before any failure"
    );
    assert_eq!(status_with(&daemon, &token, WRONG)?, 401);
    assert_eq!(
        status_with(&daemon, &token, AUTH)?,
        403,
        "threshold was not clamped to 1"
    );
    Ok(())
}

/// Invalid numeric flags exit with a clean parse error and never panic.
#[test]
fn invalid_numeric_cli_flags_are_clean_errors() -> TestResult {
    for args in [["-p", "abc"], ["-gsr", "abc"]] {
        let output = Command::new(env!("CARGO_BIN_EXE_transmission-daemon"))
            .env_clear()
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()?;
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{args:?} unexpectedly succeeded");
        assert!(stderr.contains("invalid value"), "{args:?}: {stderr}");
        assert!(!stderr.contains("panicked"), "{args:?}: {stderr}");
    }
    Ok(())
}

/// Live session-set changes to the four listed knobs take effect without a restart.
#[test]
fn live_session_set_toggles_apply_without_restart() -> TestResult {
    let daemon = Daemon::start(
        "basic-live",
        &auth_settings(&json!({
            "dht_enabled": false, "lpd_enabled": false, "peer_limit_global": 50,
            "anti_brute_force_enabled": false, "anti_brute_force_threshold": 100
        })),
        false,
    )?;
    let token = session_with_auth(&daemon)?;
    // Disabled anti-brute-force: repeated wrong passwords stay 401, never 403.
    for _ in 0..3 {
        assert_eq!(status_with(&daemon, &token, WRONG)?, 401);
    }
    let set = json!({
        "dht_enabled": true, "lpd_enabled": true, "peer_limit_global": 7,
        "anti_brute_force_enabled": true, "anti_brute_force_threshold": 1
    });
    let reply = post(&daemon, &token, AUTH, &rpc_call("session_set", &set))?;
    assert_eq!(reply.status, 200);
    let fields = json!({"fields": ["dht_enabled", "lpd_enabled", "peer_limit_global"]});
    let got = post(&daemon, &token, AUTH, &rpc_call("session_get", &fields))?.json()?;
    assert_eq!(got.pointer("/result/dht_enabled"), Some(&json!(true)));
    assert_eq!(got.pointer("/result/lpd_enabled"), Some(&json!(true)));
    assert_eq!(got.pointer("/result/peer_limit_global"), Some(&json!(7)));
    // Enabled with threshold 1 live: one failure now locks the loopback client out.
    assert_eq!(status_with(&daemon, &token, WRONG)?, 401);
    assert_eq!(status_with(&daemon, &token, AUTH)?, 403);
    Ok(())
}

/// A torrent-add body above 1 MiB parses cleanly, and indexed torrent-get returns exact matches.
#[test]
fn large_torrent_add_and_indexed_torrent_get_are_exact() -> TestResult {
    let daemon = Daemon::start("basic-large", &json!({}), false)?;
    let token = daemon.endpoint.session()?;
    let padding = "p".repeat(1_100_000);
    let big = add(
        &daemon,
        &token,
        &metainfo("basic-large-file", 1)?,
        Some(("padding", padding)),
    )?;
    assert!(big.get("result").is_some(), "{big}");
    let mut known = Vec::new();
    for seed in 0..20u8 {
        let name = format!("basic-idx-{seed}");
        add(
            &daemon,
            &token,
            &metainfo(&name, seed.wrapping_add(10))?,
            None,
        )?;
    }
    let all = torrent_rows(&daemon, &token, None)?;
    assert_eq!(all.len(), 21, "{all:?}");
    for row in &all {
        if let (Some(id), Some(hash)) = (row.get("id").cloned(), row.get("hash_string").cloned()) {
            known.push((id, hash));
        }
    }
    // Two torrents selected by number, two by hash, plus a repeated id and unknown ids.
    let (mut ids, mut want) = (Vec::new(), BTreeSet::new());
    for (pick, by_hash) in [(0usize, false), (5, false), (9, true), (19, true)] {
        let (id, hash) = known
            .get(pick)
            .ok_or_else(|| std::io::Error::other(format!("missing row: {all:?}")))?;
        ids.push(if by_hash { hash.clone() } else { id.clone() });
        want.insert(id.to_string());
    }
    ids.push(json!(1));
    ids.push(json!(0));
    ids.push(json!(9_999_999));
    let started = std::time::Instant::now();
    let rows = torrent_rows(&daemon, &token, Some(&Value::Array(ids)))?;
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "indexed torrent-get was slow"
    );
    let got: BTreeSet<String> = rows
        .iter()
        .filter_map(|row| row.get("id").map(Value::to_string))
        .collect();
    assert_eq!(
        rows.len(),
        want.len(),
        "duplicate or missing rows: {rows:?}"
    );
    assert_eq!(got, want);
    Ok(())
}
