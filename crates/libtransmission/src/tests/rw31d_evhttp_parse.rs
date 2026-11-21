// RW-31d (D-697, test-first) group G1: P01-P19 of docs/audit/batches/C90/RW-31d-test-inventory.md.
// Not translated line by line; no line format, no ledger row. Scope: libevent regress_http.c, request parsing and limits (basic, basic_trailing_space, simple_nonconformant, base,
// bad_request, failure, incomplete, incomplete_timeout, multi_line_header, negative_content_length analog, stream_in analog
// (chunked request body), data_length_constraints at evhttp's defaults).
//
// Black-box only: real sockets against a session's RPC server (helpers in rw31d_common.rs), no evhttp/evbuffer/
// EvRequest/rpc_server.rs internal names. Phase 1: each test passes on the evhttp build. Phase 2: the new responder passes
// them unmodified. Tests may be added, never removed; a changed line of a test is listed with its reason in the unit record.
// Each test names its inventory id and its source (regress_http.c test, corpus id, rpc_server.rs line) in a comment.
use super::rw31d_common::*;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpStream};
use std::time::{Duration, Instant};

const G1_RPC: &str = "/transmission/rpc";
const G1_MIB3: usize = 3 * 1024 * 1024;
const G1_SESSION_GET: &str = r#"{"method":"session-get"}"#;

/// Asserts a 409 handshake reply (the "no session id" answer of a request that reached the rpc layer intact).
fn g1_assert_handshake(r: &Response) {
    assert_eq!(r.status, 409, "{r:?}");
    assert!(r.header("X-Transmission-Session-Id").is_some(), "{r:?}");
}

/// Reads from `s` until one complete response is in; returns it and the bytes of the next one already received.
fn g1_read_one(s: &mut TcpStream) -> Response {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        if let Some((r, used)) = parse_response(&buf, false) {
            assert!(r.header("Content-Length").is_some(), "{r:?}");
            assert_eq!(used, buf.len(), "bytes after the response: {buf:?}");
            return r;
        }
        let n = s.read(&mut chunk).expect("read of a response");
        assert!(n > 0, "closed before a full response: {buf:?}");
        buf.extend_from_slice(&chunk[..n]);
    }
}

/// A POST of `body` to the rpc url with the session id, closing after the reply.
fn g1_rpc_post(id: &str, body: &[u8]) -> Vec<u8> {
    http11("POST", G1_RPC, &[("X-Transmission-Session-Id", id)], body)
}

fn g1_assert_success(r: &Response) {
    assert_eq!(r.status, 200, "{r:?}");
    assert!(r.body_str().contains(r#""result":"success""#), "{r:?}");
}

/// P01. regress_http.c `basic` (507): the request head arrives in two writes; one reply.
#[test]
fn rw31d_p01_split_request() {
    let rpc = RpcSession::start(|_| {});
    let mut s = connect(rpc.port);
    s.set_nodelay(true).unwrap();
    s.write_all(b"GET /transmission/rpc HTTP/1.1\r\nHost: local")
        .unwrap();
    s.flush().unwrap();
    std::thread::sleep(Duration::from_millis(200));
    s.write_all(b"host\r\nConnection: close\r\n\r\n").unwrap();
    let mut out = Vec::new();
    let _ = s.read_to_end(&mut out);
    g1_assert_handshake(&one_response(&out));
}

/// P02. regress_http.c `basic_trailing_space` (593): a space after the version is accepted.
#[test]
fn rw31d_p02_trailing_space_after_version() {
    let rpc = RpcSession::start(|_| {});
    let out = roundtrip(
        rpc.port,
        b"GET /transmission/rpc HTTP/1.1 \r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );
    g1_assert_handshake(&one_response(&out));
}

/// P03. regress_http.c `basic` (507), absolute-form target. The raw target does not start with the rpc url, so the
/// rpc layer answers 301 to `{url}web/` (rpc_server.rs:1887-1893; value read from the code and evhttp's uri handling).
#[test]
fn rw31d_p03_absolute_form_target() {
    let rpc = RpcSession::start(|_| {});
    let out = roundtrip(
        rpc.port,
        b"GET http://localhost/transmission/rpc HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );
    let r = one_response(&out);
    assert_eq!(r.status, 301, "{r:?}");
    assert_eq!(r.header("Location"), Some("/transmission/web/"), "{r:?}");
}

/// P04. regress_http.c `simple_nonconformant` (3707): a target containing a space is accepted (the version is the
/// text after the last space); the rest is routed as `rpc x`, which reaches the handshake.
#[test]
fn rw31d_p04_target_with_a_space() {
    let rpc = RpcSession::start(|_| {});
    let out = roundtrip(
        rpc.port,
        b"GET /transmission/rpc x HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );
    g1_assert_handshake(&one_response(&out));
}

/// P05. regress_http.c `base` (3016), `simple` (3671): one reply with Content-Type and a Content-Length that matches
/// the body, exactly one response on the wire, then the server closes.
#[test]
fn rw31d_p05_base_request() {
    let rpc = RpcSession::start(|_| {});
    let out = roundtrip(rpc.port, &http11("GET", G1_RPC, &[], b""));
    let (r, used) = parse_response(&out, false).expect("a complete response");
    assert_eq!(used, out.len(), "bytes after the one reply: {out:?}");
    assert_eq!(r.version, "HTTP/1.1", "{r:?}");
    g1_assert_handshake(&r);
    assert!(
        r.header("Content-Type").is_some_and(|v| !v.is_empty()),
        "{r:?}"
    );
    let len: usize = r
        .header("Content-Length")
        .expect("Content-Length")
        .parse()
        .unwrap();
    assert_eq!(len, r.body.len(), "{r:?}");
    assert!(len > 0, "{r:?}");
    assert!(r.header("Date").is_some_and(|v| !v.is_empty()), "{r:?}");
    assert_eq!(r.header_count("Content-Length"), 1, "{r:?}");
}

/// P06. regress_http.c `bad_request` (684): connect, write nothing, half-close: no bytes back, the connection is
/// closed, and the server still serves.
#[test]
fn rw31d_p06_empty_request() {
    let rpc = RpcSession::start(|_| {});
    let mut s = connect(rpc.port);
    s.shutdown(Shutdown::Write).unwrap();
    let mut out = Vec::new();
    let res = s.read_to_end(&mut out);
    assert!(res.is_ok(), "the server did not close: {res:?}");
    assert!(out.is_empty(), "{:?}", String::from_utf8_lossy(&out));
    g1_assert_handshake(&one_response(&roundtrip(
        rpc.port,
        &http11("GET", G1_RPC, &[], b""),
    )));
}

/// P07. regress_http.c `bad_request` (684): HTTP/1.0 with `Connection: Keep-Alive`: reply is HTTP/1.0 with
/// `Connection: keep-alive`, and the same connection serves a second request.
#[test]
fn rw31d_p07_http10_keep_alive() {
    let rpc = RpcSession::start(|_| {});
    let mut s = connect(rpc.port);
    let req =
        b"GET /transmission/rpc HTTP/1.0\r\nHost: localhost\r\nConnection: Keep-Alive\r\n\r\n";
    for _ in 0..2 {
        s.write_all(req).unwrap();
        let r = g1_read_one(&mut s);
        assert_eq!(r.version, "HTTP/1.0", "{r:?}");
        g1_assert_handshake(&r);
        assert!(
            r.header("Connection")
                .is_some_and(|v| v.eq_ignore_ascii_case("keep-alive")),
            "{r:?}"
        );
    }
}

/// P08. regress_http.c `failure` (2229): an illegal request line gives 400.
#[test]
fn rw31d_p08_illegal_request_line() {
    let rpc = RpcSession::start(|_| {});
    let out = roundtrip(rpc.port, b"illegal request\r\n");
    assert_eq!(
        one_response(&out).status,
        400,
        "{:?}",
        String::from_utf8_lossy(&out)
    );
}

/// P09. regress_http.c `incomplete` (3164): a head without the blank line, then half-close: no reply, the
/// connection is closed, and the server still serves.
#[test]
fn rw31d_p09_incomplete_head_then_eof() {
    let rpc = RpcSession::start(|_| {});
    let mut s = connect(rpc.port);
    s.write_all(b"GET /transmission/rpc HTTP/1.1\r\nHost: localhost\r\n")
        .unwrap();
    s.shutdown(Shutdown::Write).unwrap();
    let mut out = Vec::new();
    let res = s.read_to_end(&mut out);
    assert!(res.is_ok(), "the server did not close: {res:?}");
    assert!(out.is_empty(), "{:?}", String::from_utf8_lossy(&out));
    g1_assert_handshake(&one_response(&roundtrip(
        rpc.port,
        &http11("GET", G1_RPC, &[], b""),
    )));
}

/// P10. regress_http.c `incomplete_timeout` (3166): an incomplete head and no EOF. Observed on the evhttp build (phase 1
/// correction of the inventory, which said the server closes after 50 s): libevent's server side has no default read
/// timeout (http.c 4334-4336, only with `evhttp_set_timeout`, which rpc_server.rs does not call), so after 55 s the
/// connection is still open, no reply was sent, and finishing the head gets the normal reply. Ruling R1: stays in the
/// normal suite, about 55 s.
#[test]
fn rw31d_p10_incomplete_head_is_not_closed_by_the_server() {
    let rpc = RpcSession::start(|_| {});
    let mut s = connect(rpc.port);
    s.set_read_timeout(Some(Duration::from_secs(55))).unwrap();
    s.write_all(b"GET /transmission/rpc HTTP/1.1\r\nHost: localhost\r\n")
        .unwrap();
    let start = Instant::now();
    let mut b = [0u8; 1];
    match s.read(&mut b) {
        Err(e)
            if matches!(
                e.kind(),
                std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
            ) => {}
        other => panic!(
            "expected the connection to stay open and silent, got {other:?} after {:?}",
            start.elapsed()
        ),
    }
    s.set_read_timeout(Some(Duration::from_secs(30))).unwrap();
    s.write_all(b"\r\n").unwrap();
    let mut out = Vec::new();
    let _ = s.read_to_end(&mut out);
    assert_eq!(
        one_response(&out).status,
        409,
        "{:?}",
        String::from_utf8_lossy(&out)
    );
}

/// P11. regress_http.c `multi_line_header` (3910): folded header lines are joined to the previous header with one
/// space. A fold on an unrelated header before a correct session id does not disturb the request; a session id folded
/// across two lines is the joined text (`part1 part2`), which is not the id: 409.
#[test]
fn rw31d_p11_folded_headers() {
    let rpc = RpcSession::start(|_| {});
    let id = rpc.session_id();
    let body = G1_SESSION_GET;
    let req = format!(
        "POST /transmission/rpc HTTP/1.1\r\nHost: localhost\r\nX-Folded:  aaa  \r\n\t\tbbb \r\nX-Transmission-Session-Id: {id}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    g1_assert_success(&one_response(&roundtrip(rpc.port, req.as_bytes())));
    let (a, b) = id.split_at(id.len() / 2);
    let req = format!(
        "POST /transmission/rpc HTTP/1.1\r\nHost: localhost\r\nX-Transmission-Session-Id: {a}\r\n {b}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    g1_assert_handshake(&one_response(&roundtrip(rpc.port, req.as_bytes())));
}

/// P12. regress_http.c `negative_content_length` (3975), server-side twin: `Content-Length: -100` on a POST gives 400.
#[test]
fn rw31d_p12_negative_content_length() {
    let rpc = RpcSession::start(|_| {});
    let out = roundtrip(
        rpc.port,
        &http11("POST", G1_RPC, &[("Content-Length", "-100")], b""),
    );
    assert_eq!(
        one_response(&out).status,
        400,
        "{:?}",
        String::from_utf8_lossy(&out)
    );
}

/// P13. regress_http.c `negative_content_length` (3975), server-side twin: a non-numeric Content-Length gives 400.
#[test]
fn rw31d_p13_non_numeric_content_length() {
    let rpc = RpcSession::start(|_| {});
    let out = roundtrip(
        rpc.port,
        &http11("POST", G1_RPC, &[("Content-Length", "abc")], b""),
    );
    assert_eq!(
        one_response(&out).status,
        400,
        "{:?}",
        String::from_utf8_lossy(&out)
    );
}

/// P14. regress_http.c `stream_in` (3518), server-side twin: a `Transfer-Encoding: chunked` POST of a session-get is
/// read whole and answered 200 with a JSON success.
#[test]
fn rw31d_p14_chunked_request_body() {
    let rpc = RpcSession::start(|_| {});
    let id = rpc.session_id();
    let (a, b) = G1_SESSION_GET.split_at(10);
    let req = format!(
        "POST /transmission/rpc HTTP/1.1\r\nHost: localhost\r\nX-Transmission-Session-Id: {id}\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n{:x}\r\n{a}\r\n{:x}\r\n{b}\r\n0\r\n\r\n",
        a.len(),
        b.len()
    );
    g1_assert_success(&one_response(&roundtrip(rpc.port, req.as_bytes())));
}

/// P15. regress_http.c `data_length_constraints` (4152) at the defaults (no limit set): a 3 MiB header is not
/// refused (no 400/413); the reply is the one the request gets without it.
#[test]
fn rw31d_p15_three_mib_header() {
    let rpc = RpcSession::start(|_| {});
    let plain = one_response(&roundtrip(rpc.port, &http11("GET", G1_RPC, &[], b"")));
    g1_assert_handshake(&plain);
    let big = "a".repeat(G1_MIB3);
    let r = one_response(&roundtrip(
        rpc.port,
        &http11("GET", G1_RPC, &[("X-Big", big.as_str())], b""),
    ));
    assert_ne!(r.status, 400, "refused");
    assert_ne!(r.status, 413, "refused");
    assert_eq!(r.status, plain.status);
    g1_assert_handshake(&r);
}

/// P16. regress_http.c `data_length_constraints` (4152) at the defaults: a 3 MiB request target is not refused
/// (no 400/413/414): with a valid session id, an unknown uri under the rpc url answers 404.
#[test]
fn rw31d_p16_three_mib_target() {
    let rpc = RpcSession::start(|_| {});
    let id = rpc.session_id();
    let target = format!("/transmission/zz{}", "a".repeat(G1_MIB3));
    let r = one_response(&roundtrip(
        rpc.port,
        &http11(
            "GET",
            &target,
            &[("X-Transmission-Session-Id", id.as_str())],
            b"",
        ),
    ));
    assert_eq!(r.status, 404, "status {} {}", r.status, r.reason);
}

/// P17. regress_http.c `data_length_constraints` (4152), `lingering_close` (4212): a 3 MiB POST body is not refused
/// (no limit set, not 413): 200 with a JSON reply that is not a success (the body is not JSON). Phase 1 correction: the
/// reply is a JSON-RPC 2.0 error object (`error.code` -32700, no `result` member), not a `result` member.
#[test]
fn rw31d_p17_three_mib_body() {
    let rpc = RpcSession::start(|_| {});
    let id = rpc.session_id();
    let body = vec![b'a'; G1_MIB3];
    let r = one_response(&roundtrip(rpc.port, &g1_rpc_post(&id, &body)));
    assert_ne!(r.status, 413, "refused");
    assert_eq!(r.status, 200, "{} {}", r.status, r.reason);
    let text = r.body_str();
    assert!(text.trim_start().starts_with('{'), "{text}");
    assert!(text.contains(r#""error""#), "{text}");
    assert!(text.contains(r#""code":-32700"#), "{text}");
    assert!(!text.contains(r#""result""#), "{text}");
}

/// P18. A header line without a colon (evhttp_parse_headers_, http.c:2096): 400.
#[test]
fn rw31d_p18_header_line_without_colon() {
    let rpc = RpcSession::start(|_| {});
    let out = roundtrip(
        rpc.port,
        b"GET /transmission/rpc HTTP/1.1\r\nHost: localhost\r\nthis header has no colon\r\nConnection: close\r\n\r\n",
    );
    assert_eq!(
        one_response(&out).status,
        400,
        "{:?}",
        String::from_utf8_lossy(&out)
    );
}

/// P19. regress_http.c `basic` (507): the request written one byte per write gives one normal reply.
#[test]
fn rw31d_p19_byte_by_byte_writer() {
    let rpc = RpcSession::start(|_| {});
    let mut s = connect(rpc.port);
    s.set_nodelay(true).unwrap();
    for b in http11("GET", G1_RPC, &[], b"") {
        s.write_all(&[b]).unwrap();
        s.flush().unwrap();
        std::thread::sleep(Duration::from_millis(1));
    }
    let mut out = Vec::new();
    let _ = s.read_to_end(&mut out);
    g1_assert_handshake(&one_response(&out));
}
