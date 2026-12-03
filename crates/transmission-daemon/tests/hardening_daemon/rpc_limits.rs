//! RPC size, depth, batch, and gzip limits.

use serde_json::{Value, json};

use crate::common::{Daemon, TestResult};
use crate::support::magnet;

const MIB: usize = 1024 * 1024;

fn padded(method: &str, pad: usize) -> Vec<u8> {
    let head = format!(r#"{{"jsonrpc":"2.0","id":1,"method":"{method}","params":{{"metainfo":""#);
    let mut body = head.into_bytes();
    body.resize(body.len() + pad, b'A');
    body.extend_from_slice(b"\"}}");
    body
}

/// Body of exactly `total` bytes for `method`.
fn sized(method: &str, total: usize) -> Vec<u8> {
    let overhead = padded(method, 0).len();
    padded(method, total.saturating_sub(overhead))
}

fn send(daemon: &Daemon, token: &str, body: &[u8]) -> TestResult<crate::common::Response> {
    daemon.endpoint.request(
        "POST",
        crate::common::RPC,
        "localhost",
        &[(crate::common::SESSION_ID, token)],
        body,
    )
}

#[test]
fn torrent_add_accepts_48_mib_but_other_methods_stop_at_32() -> TestResult {
    let daemon = Daemon::start("hd-big", &json!({}), false)?;
    let token = daemon.endpoint.session()?;
    let exact = sized("torrent_add", 48 * MIB);
    assert_eq!(exact.len(), 48 * MIB);
    let response = send(&daemon, &token, &exact)?;
    assert_ne!(
        response.status, 413,
        "torrent_add must be accepted at 48 MiB"
    );
    drop(exact);
    // One byte past the torrent_add allowance is refused (or the connection is cut).
    let excess = sized("torrent_add", 48 * MIB + 1);
    let refused = send(&daemon, &token, &excess);
    assert!(refused.map_or(true, |response| response.status == 413));
    drop(excess);
    let other = sized("session_get", 33 * MIB);
    let rejected = send(&daemon, &token, &other);
    // The server may reset the connection while we are still uploading.
    assert!(rejected.map_or(true, |response| response.status == 413));
    Ok(())
}

fn post(daemon: &Daemon, token: &str, body: &str) -> TestResult<(u16, String)> {
    let response = daemon.endpoint.request(
        "POST",
        crate::common::RPC,
        "localhost",
        &[(crate::common::SESSION_ID, token)],
        body.as_bytes(),
    )?;
    Ok((
        response.status,
        String::from_utf8_lossy(&response.body).into_owned(),
    ))
}

#[test]
fn json_depth_over_63_and_batches_over_256_are_rejected() -> TestResult {
    let daemon = Daemon::start("hd-shape", &json!({}), false)?;
    let token = daemon.endpoint.session()?;
    let nest = |levels: usize| {
        format!(
            r#"{{"jsonrpc":"2.0","id":1,"method":"session_get","params":{{"x":{}{}}}}}"#,
            "[".repeat(levels),
            "]".repeat(levels)
        )
    };
    // Depth: object(1) + params(2) + N arrays.
    let (status, body) = post(&daemon, &token, &nest(60))?;
    assert!(!body.contains("nesting"), "{status} {body}");
    let (status, body) = post(&daemon, &token, &nest(70))?;
    assert!(body.contains("nesting"), "{status} {body}");

    let call = r#"{"jsonrpc":"2.0","id":1,"method":"session_get","params":{"fields":["version"]}}"#;
    let batch = |count: usize| format!("[{}]", vec![call; count].join(","));
    let (status, body) = post(&daemon, &token, &batch(256))?;
    assert_eq!(status, 200, "{body}");
    let (status, body) = post(&daemon, &token, &batch(257))?;
    assert!(body.contains("batch exceeds 256"), "{status} {body}");
    Ok(())
}

#[test]
fn large_responses_are_gzipped_and_small_ones_are_not() -> TestResult {
    let daemon = Daemon::start("hd-gzip", &json!({}), false)?;
    let token = daemon.endpoint.session()?;
    for index in 0..40u32 {
        let hash = format!("{index:040x}");
        let body = json!({"jsonrpc":"2.0","id":1,"method":"torrent_add",
            "params":{"filename": magnet(&hash), "paused": true}});
        assert_eq!(daemon.endpoint.call(&token, &body)?.status, 200);
    }
    let ask = |body: Value| {
        daemon.endpoint.request(
            "POST",
            crate::common::RPC,
            "localhost",
            &[
                (crate::common::SESSION_ID, token.as_str()),
                ("Accept-Encoding", "gzip"),
            ],
            body.to_string().as_bytes(),
        )
    };
    let big = ask(json!({"jsonrpc":"2.0","id":1,"method":"torrent_get",
        "params":{"fields":["id","name","hash_string","files","trackers"]}}))?;
    assert_eq!(big.status, 200);
    assert_eq!(big.header("content-encoding"), Some("gzip"));
    assert!(big.body.starts_with(&[0x1f, 0x8b]));
    let small = ask(json!({"jsonrpc":"2.0","id":1,"method":"session_get",
        "params":{"fields":["version"]}}))?;
    assert_eq!(small.status, 200);
    assert_eq!(small.header("content-encoding"), None);
    Ok(())
}
