//! RPC size, depth, batch, and gzip limits.

use std::io::{self, Read as _, Write as _};
use std::net::TcpStream;
use std::time::Duration;

use serde_json::{Value, json};

use crate::common::{Daemon, Endpoint, TestResult};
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

fn send_declared_length(daemon: &Daemon, token: &str, declared: usize) -> TestResult<u16> {
    let Endpoint::Tcp(addr) = daemon.endpoint else {
        return Err(io::Error::other("expected TCP endpoint").into());
    };
    let mut stream = TcpStream::connect(addr)?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    write!(
        stream,
        "POST {} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {declared}\r\n{}: {token}\r\n\r\n",
        crate::common::RPC,
        crate::common::SESSION_ID
    )?;
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw)?;
    let head = std::str::from_utf8(&raw)?;
    let status = head
        .split_whitespace()
        .nth(1)
        .ok_or_else(|| io::Error::other("missing HTTP status"))?
        .parse::<u16>()?;
    Ok(status)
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
    // One byte past the torrent_add allowance must strictly return 413.
    let status = send_declared_length(&daemon, &token, 48 * MIB + 1)?;
    assert_eq!(status, 413, "48 MiB + 1 must strictly return 413");
    let other = sized("session_get", 33 * MIB);
    let rejected = send(&daemon, &token, &other)?;
    assert_eq!(
        rejected.status, 413,
        "non-torrent_add at 33 MiB must strictly return 413"
    );
    drop(other);
    // Liveness check: daemon still serves normal requests after oversized rejections.
    let ping =
        json!({"jsonrpc":"2.0","id":1,"method":"session_get","params":{"fields":["version"]}});
    let alive = daemon.endpoint.call(&token, &ping)?;
    assert_eq!(alive.status, 200, "daemon must remain alive after 413");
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
    let many_nodes = format!(
        r#"{{"jsonrpc":"2.0","id":1,"method":"session_get","params":{{"x":[{}]}}}}"#,
        vec!["0"; 65_600].join(",")
    );
    let (status, body) = post(&daemon, &token, &many_nodes)?;
    assert!(body.contains("65536 nodes"), "{status} {body}");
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
