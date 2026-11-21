// RW-31d (D-697, test-first) group G2: C01-C15 of docs/audit/batches/C90/RW-31d-test-inventory.md.
// Not translated line by line; no line format, no ledger row. Scope: libevent regress_http.c, methods and connection handling (allowed_methods, put, delete, request_extra_body,
// connection, persist_connection, post with Expect, data_length_constraints Expect cases, chunk_out/stream_out analog,
// terminate_chunked analog, write_during_read, close_detection), evhttp reply framing (Date, Content-Length, default
// Content-Type, keep-alive/close, HTTP/1.0).
//
// Black-box only: real sockets against a session's RPC server (helpers in rw31d_common.rs), no evhttp/evbuffer/
// EvRequest/rpc_server.rs internal names. Phase 1: each test passes on the evhttp build. Phase 2: the new responder passes
// them unmodified. Tests may be added, never removed; a changed line of a test is listed with its reason in the unit record.
// Each test names its inventory id and its source (regress_http.c test, corpus id, rpc_server.rs line) in a comment.
use super::rw31d_common::*;
use crate::quark::*;
use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

const G2_JSON_CT: &str = "application/json; charset=UTF-8";
const G2_DEFAULT_CT: &str = "text/html; charset=ISO-8859-1";
const G2_SESSION_GET: &[u8] = br#"{"method":"session-get"}"#;

/// The first bytes of `buf`, for failure messages (a reply may be megabytes long).
fn g2_snip(buf: &[u8]) -> String {
    String::from_utf8_lossy(&buf[..buf.len().min(300)]).into_owned()
}

/// Reads one complete response from `s` (head, then Content-Length bytes), keeping bytes of a following response in
/// `buf`. `no_body` is for replies that never carry a body (to HEAD, CONNECT).
fn g2_read_response(s: &mut TcpStream, buf: &mut Vec<u8>, no_body: bool) -> Response {
    let mut chunk = vec![0u8; 65536];
    loop {
        if let Some((r, used)) = parse_response(buf, no_body) {
            buf.drain(..used);
            return r;
        }
        let n = s
            .read(&mut chunk)
            .unwrap_or_else(|e| panic!("read failed ({e}) with {:?} so far", g2_snip(buf)));
        assert!(n > 0, "closed before a full response: {:?}", g2_snip(buf));
        buf.extend_from_slice(&chunk[..n]);
    }
}

/// The server has closed `s`: the next read is end of file (or a reset), not data and not a timeout.
fn g2_assert_closed(s: &mut TcpStream, buf: &[u8]) {
    assert!(
        buf.is_empty(),
        "bytes after the last reply: {:?}",
        g2_snip(buf)
    );
    let mut b = [0u8; 1];
    match s.read(&mut b) {
        Ok(0) => {}
        Ok(n) => panic!("{n} unexpected byte(s) after the last reply"),
        Err(e)
            if matches!(
                e.kind(),
                ErrorKind::ConnectionReset | ErrorKind::ConnectionAborted | ErrorKind::BrokenPipe
            ) => {}
        Err(e) => panic!("the server did not close the connection: {e}"),
    }
}

/// A request without any `Connection` header (HTTP/1.1 persistent by default), with `Host: localhost`.
fn g2_req_no_conn(method: &str, target: &str, headers: &[(&str, &str)], body: &[u8]) -> Vec<u8> {
    let mut out = format!("{method} {target} HTTP/1.1\r\nHost: localhost\r\n");
    for (k, v) in headers {
        out.push_str(&format!("{k}: {v}\r\n"));
    }
    if !body.is_empty() {
        out.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    out.push_str("\r\n");
    let mut out = out.into_bytes();
    out.extend_from_slice(body);
    out
}

/// A POST of a session-get with a valid session id (a 200 JSON reply).
fn g2_session_get(sid: &str) -> Vec<u8> {
    http11(
        "POST",
        "/transmission/rpc",
        &[("X-Transmission-Session-Id", sid)],
        G2_SESSION_GET,
    )
}

/// `Www, dd Mon yyyy hh:mm:ss GMT`.
fn g2_is_rfc1123_gmt(d: &str) -> bool {
    const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    if !d.is_ascii() || d.len() != 29 {
        return false;
    }
    let b = d.as_bytes();
    let digits = |r: std::ops::Range<usize>| b[r].iter().all(u8::is_ascii_digit);
    DAYS.contains(&&d[0..3])
        && &d[3..5] == ", "
        && digits(5..7)
        && b[7] == b' '
        && MONTHS.contains(&&d[8..11])
        && b[11] == b' '
        && digits(12..16)
        && b[16] == b' '
        && digits(17..19)
        && b[19] == b':'
        && digits(20..22)
        && b[22] == b':'
        && digits(23..25)
        && &d[25..29] == " GMT"
}

/// A GET whose target is 3 MiB long: the 404 reply echoes it, so the reply is over 3 MiB.
fn g2_large_reply_request(sid: &str, headers_extra: &[(&str, &str)]) -> Vec<u8> {
    let target = format!("/transmission/{}", "a".repeat(3 << 20));
    let mut headers = vec![("X-Transmission-Session-Id", sid)];
    headers.extend_from_slice(headers_extra);
    http11("GET", &target, &headers, b"")
}

/// C01: PUT, DELETE, PATCH, TRACE, CONNECT and HEAD are known to the server but not allowed: 501 each.
/// Source: regress_http.c `http_allowed_methods_test` (line 951), `http_put_test` (2105), `http_delete_test` (807);
/// corpus http.0006 (head), http.0008 (put), http.0009 (delete). Inventory id C01.
#[test]
fn rw31d_c01_disallowed_known_methods_are_501() {
    let rpc = RpcSession::start(|_| {});
    let cases: [(&str, &str); 6] = [
        ("PUT", "/transmission/rpc"),
        ("DELETE", "/transmission/rpc"),
        ("PATCH", "/transmission/rpc"),
        ("TRACE", "/transmission/rpc"),
        ("CONNECT", "localhost:9091"),
        ("HEAD", "/transmission/rpc"),
    ];
    for (method, target) in cases {
        let mut s = connect(rpc.port);
        s.write_all(&http11(method, target, &[], b"")).unwrap();
        let mut buf = Vec::new();
        // HEAD and CONNECT replies have no body
        let no_body = method == "HEAD" || method == "CONNECT";
        let r = g2_read_response(&mut s, &mut buf, no_body);
        assert_eq!(r.status, 501, "{method}: {r:?}");
        assert_eq!(r.version, "HTTP/1.1", "{method}: {r:?}");
    }
}

/// C02: a method no one knows (`FLOOP`) is 501.
/// Source: regress_http.c `http_allowed_methods_test` (line 951). Inventory id C02.
#[test]
fn rw31d_c02_unknown_method_is_501() {
    let rpc = RpcSession::start(|_| {});
    let r = one_response(&roundtrip(
        rpc.port,
        &http11("FLOOP", "/transmission/rpc", &[], b""),
    ));
    assert_eq!(r.status, 501, "{r:?}");
    assert_eq!(r.version, "HTTP/1.1", "{r:?}");
}

/// C03: the 501 page: `Content-Type: text/html`, `Connection: close` (even though the request did not ask for it), the
/// exact page body, no `Server` header, then the server closes.
/// Source: libevent http.c `evhttp_send_error` (2804-2824), `evhttp_send_page_` (3074-3084); regress_http.c
/// `http_allowed_methods_test` (951). Inventory id C03.
#[test]
fn rw31d_c03_the_501_page() {
    let rpc = RpcSession::start(|_| {});
    let mut s = connect(rpc.port);
    // no Connection header: the close comes from the server
    s.write_all(&g2_req_no_conn("PUT", "/transmission/rpc", &[], b""))
        .unwrap();
    let mut buf = Vec::new();
    let r = g2_read_response(&mut s, &mut buf, false);
    assert_eq!(r.status, 501, "{r:?}");
    assert_eq!(r.header("Content-Type"), Some("text/html"), "{r:?}");
    assert_eq!(
        r.header("Connection")
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("close"),
        "{r:?}"
    );
    assert_eq!(r.header("Server"), None, "{r:?}");
    assert_eq!(
        r.body_str(),
        "<HTML><HEAD>\n<TITLE>501 Not Implemented</TITLE>\n</HEAD><BODY>\n<H1>Not Implemented</H1>\n</BODY></HTML>\n"
    );
    assert_eq!(
        r.header("Content-Length")
            .and_then(|v| v.parse::<usize>().ok()),
        Some(r.body.len()),
        "{r:?}"
    );
    g2_assert_closed(&mut s, &buf);
}

/// C04: HEAD with a body: 501, the connection is closed. Observed on the evhttp build (phase 1 correction of the inventory,
/// which said "no body bytes"): libevent's `evhttp_send_error` sends the 501 page body even for HEAD (it has no
/// Content-Length for HEAD but still adds the page, http.c 2804-2824, 3074-3084); the reply is the exact 501 page.
/// Source: regress_http.c `http_request_extra_body_test` (line 4606); corpus http.0006 head-rpc. Inventory id C04.
#[test]
fn rw31d_c04_head_with_a_body() {
    let rpc = RpcSession::start(|_| {});
    let mut s = connect(rpc.port);
    s.write_all(&http11("HEAD", "/transmission/rpc", &[], b"hello"))
        .unwrap();
    let mut out = Vec::new();
    s.read_to_end(&mut out)
        .expect("the server closes the connection after the reply");
    let (r, used) = parse_response(&out, true)
        .unwrap_or_else(|| panic!("no complete head in {:?}", String::from_utf8_lossy(&out)));
    assert_eq!(r.status, 501, "{r:?}");
    assert_eq!(r.header("Connection"), Some("close"), "{r:?}");
    // Review-1: after the 501 head the tail is empty or exactly the evhttp page (libevent versions differ for HEAD).
    let tail = String::from_utf8_lossy(&out[used..]);
    assert!(
        tail.is_empty()
            || tail
                == "<HTML><HEAD>\n<TITLE>501 Not Implemented</TITLE>\n</HEAD><BODY>\n<H1>Not Implemented</H1>\n</BODY></HTML>\n",
        "the bytes after the head of a HEAD reply: {tail:?}"
    );
}

/// C05: persistent connection: two requests on one HTTP/1.1 connection without `Connection: close` get two replies on
/// the same socket, and the replies do not announce a close.
/// Source: regress_http.c `http_persist_connection_test` (line 1176), `http_connection_test` (1171). Inventory id C05.
#[test]
fn rw31d_c05_persistent_connection() {
    let rpc = RpcSession::start(|_| {});
    let mut s = connect(rpc.port);
    let mut buf = Vec::new();
    for round in 0..2 {
        s.write_all(&g2_req_no_conn("GET", "/transmission/rpc", &[], b""))
            .unwrap();
        let r = g2_read_response(&mut s, &mut buf, false);
        assert_eq!(r.status, 409, "round {round}: {r:?}");
        assert!(r.header("X-Transmission-Session-Id").is_some(), "{r:?}");
        assert_ne!(
            r.header("Connection")
                .map(str::to_ascii_lowercase)
                .as_deref(),
            Some("close"),
            "round {round}: {r:?}"
        );
    }
    assert!(buf.is_empty(), "{:?}", g2_snip(&buf));
}

/// C06: `Connection: close`: the reply carries `Connection: close` and the server closes.
/// Source: regress_http.c `http_connection_test` (line 1171, the `Connection: close` request). Inventory id C06.
#[test]
fn rw31d_c06_connection_close() {
    let rpc = RpcSession::start(|_| {});
    let mut s = connect(rpc.port);
    s.write_all(&http11(
        "GET",
        "/transmission/rpc",
        &[("Connection", "close")],
        b"",
    ))
    .unwrap();
    let mut buf = Vec::new();
    let r = g2_read_response(&mut s, &mut buf, false);
    assert_eq!(r.status, 409, "{r:?}");
    assert_eq!(
        r.header("Connection")
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("close"),
        "{r:?}"
    );
    g2_assert_closed(&mut s, &buf);
}

/// C07: pipelining: two requests in one write get two replies, in order (an OPTIONS 200 first, then the 409).
/// Source: libevent http.c read loop (`evhttp_start_read_`, deferred read of buffered input, 2735-2754). Inventory id C07.
#[test]
fn rw31d_c07_pipelining() {
    let rpc = RpcSession::start(|_| {});
    let mut raw = g2_req_no_conn("OPTIONS", "/transmission/rpc", &[], b"");
    raw.extend(http11("GET", "/transmission/rpc", &[], b""));
    let mut s = connect(rpc.port);
    s.write_all(&raw).unwrap();
    let mut buf = Vec::new();
    let first = g2_read_response(&mut s, &mut buf, false);
    assert_eq!(first.status, 200, "{first:?}");
    let second = g2_read_response(&mut s, &mut buf, false);
    assert_eq!(second.status, 409, "{second:?}");
    assert!(
        second.header("X-Transmission-Session-Id").is_some(),
        "{second:?}"
    );
    g2_assert_closed(&mut s, &buf);
}

/// C08: HTTP/1.0 without keep-alive: the reply line says `HTTP/1.0`, the connection is closed after the reply. As seen
/// on the evhttp build (http.c 529-582): no `Date` and no `Content-Length`, the body runs to the close.
/// Source: libevent http.c `evhttp_make_header_response`. Inventory id C08 (ruling R5: asserted as seen).
#[test]
fn rw31d_c08_http10_without_keep_alive() {
    let rpc = RpcSession::start(|_| {});
    let mut s = connect(rpc.port);
    s.write_all(b"GET /transmission/rpc HTTP/1.0\r\nHost: localhost\r\n\r\n")
        .unwrap();
    let mut out = Vec::new();
    s.read_to_end(&mut out)
        .expect("the server closes an HTTP/1.0 connection after the reply");
    let (r, used) = parse_response(&out, false)
        .unwrap_or_else(|| panic!("no complete head in {:?}", String::from_utf8_lossy(&out)));
    assert_eq!(r.version, "HTTP/1.0", "{r:?}");
    assert_eq!(r.status, 409, "{r:?}");
    assert_eq!(r.header_count("Date"), 0, "{r:?}");
    assert_eq!(r.header_count("Content-Length"), 0, "{r:?}");
    assert!(r.header("X-Transmission-Session-Id").is_some(), "{r:?}");
    assert!(!r.body.is_empty(), "{r:?}");
    assert_eq!(used, out.len());
}

/// C09: framing of HTTP/1.1 replies: each has exactly one `Date` (RFC 1123, GMT) and a `Content-Length` equal to the
/// body length, and never a `Transfer-Encoding`. Covers handler replies (409, 200, 301, 404, 405, JSON) and the 501 page.
/// Source: regress_http.c `http_chunk_out_test` (3394), `http_stream_out_test` (3440), `http_request_empty_done`
/// (http_request_empty_done callbacks); libevent http.c `evhttp_make_header_response`. Inventory id C09.
#[test]
fn rw31d_c09_framing_of_http11_replies() {
    let rpc = RpcSession::start(|_| {});
    let sid = rpc.session_id();
    let hs = [("X-Transmission-Session-Id", sid.as_str())];
    let cases: Vec<(&str, Vec<u8>)> = vec![
        ("409", http11("GET", "/transmission/rpc", &[], b"")),
        (
            "OPTIONS 200",
            http11("OPTIONS", "/transmission/rpc", &[], b""),
        ),
        ("301", http11("GET", "/", &[], b"")),
        ("404", http11("GET", "/transmission/foo", &hs, b"")),
        ("405", http11("GET", "/transmission/rpc", &hs, b"")),
        ("JSON 200", g2_session_get(&sid)),
        ("501 page", http11("PUT", "/transmission/rpc", &[], b"")),
    ];
    for (label, raw) in cases {
        let r = one_response(&roundtrip(rpc.port, &raw));
        assert_eq!(r.version, "HTTP/1.1", "{label}: {r:?}");
        assert_eq!(r.header_count("Date"), 1, "{label}: {r:?}");
        let date = r.header("Date").unwrap();
        assert!(g2_is_rfc1123_gmt(date), "{label}: Date {date:?}");
        assert_eq!(r.header_count("Content-Length"), 1, "{label}: {r:?}");
        let len: usize = r
            .header("Content-Length")
            .unwrap()
            .parse()
            .unwrap_or_else(|_| panic!("{label}: bad Content-Length: {r:?}"));
        assert_eq!(len, r.body.len(), "{label}: {r:?}");
        assert_eq!(r.header_count("Transfer-Encoding"), 0, "{label}: {r:?}");
    }
}

/// C10: a reply whose handler set no Content-Type carries `text/html; charset=ISO-8859-1` (409, 301, 404, 405, 401,
/// 403, 421 and OPTIONS 200); the JSON reply carries `application/json; charset=UTF-8`.
/// Source: libevent http.c:567-573 and `evhttp_new` default content type (3680); corpus http.0001, 0005, 0007, 0013,
/// 0024, auth.0001, ipwl.0001, hostwl. Inventory id C10.
#[test]
fn rw31d_c10_default_content_type() {
    // 409, 301, 404, 405, OPTIONS, 421 and JSON: default settings plus the host whitelist on
    let rpc = RpcSession::start(|m| {
        m.insert_or_assign(TR_KEY_rpc_host_whitelist_enabled, true);
    });
    let sid = rpc.session_id();
    let hs = [("X-Transmission-Session-Id", sid.as_str())];
    let cases: Vec<(u16, Vec<u8>)> = vec![
        (409, http11("GET", "/transmission/rpc", &[], b"")),
        (301, http11("GET", "/", &[], b"")),
        (404, http11("GET", "/transmission/foo", &hs, b"")),
        (405, http11("GET", "/transmission/rpc", &hs, b"")),
        (200, http11("OPTIONS", "/transmission/rpc", &[], b"")),
        (
            421,
            http11("GET", "/transmission/rpc", &[("Host", "evil.example")], b""),
        ),
    ];
    for (status, raw) in cases {
        let r = one_response(&roundtrip(rpc.port, &raw));
        assert_eq!(r.status, status, "{r:?}");
        assert_eq!(
            r.header("Content-Type"),
            Some(G2_DEFAULT_CT),
            "{status}: {r:?}"
        );
    }
    let r = one_response(&roundtrip(rpc.port, &g2_session_get(&sid)));
    assert_eq!(r.status, 200, "{r:?}");
    assert_eq!(r.header("Content-Type"), Some(G2_JSON_CT), "{r:?}");
    drop(rpc);

    // 401: password required, no credentials sent
    let rpc = RpcSession::start(|m| {
        m.insert_or_assign(TR_KEY_rpc_authentication_required, true);
        m.insert_or_assign(TR_KEY_rpc_username, b"alice".as_slice());
        m.insert_or_assign(TR_KEY_rpc_password, b"secret".as_slice());
    });
    let r = one_response(&roundtrip(
        rpc.port,
        &http11("GET", "/transmission/rpc", &[], b""),
    ));
    assert_eq!(r.status, 401, "{r:?}");
    assert_eq!(r.header("Content-Type"), Some(G2_DEFAULT_CT), "401: {r:?}");
    drop(rpc);

    // 403: the IP whitelist does not list the loopback peer
    let rpc = RpcSession::start(|m| {
        m.insert_or_assign(TR_KEY_rpc_whitelist_enabled, true);
        m.insert_or_assign(TR_KEY_rpc_whitelist, b"10.0.0.1".as_slice());
    });
    let r = one_response(&roundtrip(
        rpc.port,
        &http11("GET", "/transmission/rpc", &[], b""),
    ));
    assert_eq!(r.status, 403, "{r:?}");
    assert_eq!(r.header("Content-Type"), Some(G2_DEFAULT_CT), "403: {r:?}");
}

/// C11: `Expect: 100-continue`: with the head sent first (a POST with a body announced), `HTTP/1.1 100 Continue` arrives
/// before the body is sent; after the body, the final 200.
/// Source: regress_http.c `http_post_test` (line 1966), `http_data_length_constraints_test` (4152, the 100-continue
/// part); corpus http.0043 post-expect-100. Inventory id C11.
#[test]
fn rw31d_c11_expect_100_continue() {
    let rpc = RpcSession::start(|_| {});
    let sid = rpc.session_id();
    let len = G2_SESSION_GET.len().to_string();
    let head = http11(
        "POST",
        "/transmission/rpc",
        &[
            ("X-Transmission-Session-Id", sid.as_str()),
            ("Expect", "100-continue"),
            ("Content-Length", len.as_str()),
        ],
        b"",
    );
    let mut s = connect(rpc.port);
    s.write_all(&head).unwrap();
    let mut buf = Vec::new();
    // nothing of the body has been sent yet: this is the interim reply
    let interim = g2_read_response(&mut s, &mut buf, false);
    assert_eq!(interim.status, 100, "{interim:?}");
    assert_eq!(interim.version, "HTTP/1.1", "{interim:?}");
    s.write_all(G2_SESSION_GET).unwrap();
    let r = g2_read_response(&mut s, &mut buf, false);
    assert_eq!(r.status, 200, "{r:?}");
    assert!(r.body_str().contains("\"result\":\"success\""), "{r:?}");
}

/// C12: `Expect: 101-continue` (any expectation but 100-continue) is refused with 417.
/// Source: regress_http.c `http_data_length_constraints_test` (line 4152, the 101-continue part). Inventory id C12.
#[test]
fn rw31d_c12_expect_101_continue_is_417() {
    let rpc = RpcSession::start(|_| {});
    let sid = rpc.session_id();
    // head only: the body is announced and never sent
    let raw = http11(
        "POST",
        "/transmission/rpc",
        &[
            ("X-Transmission-Session-Id", sid.as_str()),
            ("Expect", "101-continue"),
            ("Content-Length", "5"),
        ],
        b"",
    );
    let r = one_response(&roundtrip(rpc.port, &raw));
    assert_eq!(r.status, 417, "{r:?}");
}

/// C13: the client resets the connection after the first bytes of a large reply (3 MiB 404 echo of a 3 MiB target):
/// the server survives and serves a new connection, in every round.
/// Source: regress_http.c `http_terminate_chunked_test` (line 4365), `http_terminate_chunked_oneshot_test` (4370), as
/// a server-side twin. Inventory id C13.
#[test]
fn rw31d_c13_client_reset_during_a_large_reply() {
    let rpc = RpcSession::start(|_| {});
    let sid = rpc.session_id();
    let raw = g2_large_reply_request(&sid, &[]);
    for round in 0..3 {
        let mut s = connect(rpc.port);
        s.write_all(&raw).unwrap();
        let mut head = [0u8; 16];
        s.read_exact(&mut head)
            .unwrap_or_else(|e| panic!("round {round}: no reply started: {e}"));
        assert!(head.starts_with(b"HTTP/1.1 404"), "{:?}", g2_snip(&head));
        // closing with the rest of the reply unread resets the connection
        drop(s);
        let r = one_response(&roundtrip(
            rpc.port,
            &http11("GET", "/transmission/rpc", &[], b""),
        ));
        assert_eq!(r.status, 409, "round {round}: {r:?}");
    }
    assert!(!rpc.session_id().is_empty());
}

/// C14: the client writes garbage while a large reply is pending and not being read: the server survives, the large
/// reply arrives complete, and the next connection is served.
/// Source: regress_http.c `http_write_during_read_test` (line 4539). Inventory id C14.
#[test]
fn rw31d_c14_write_during_a_large_reply() {
    let rpc = RpcSession::start(|_| {});
    let sid = rpc.session_id();
    let mut s = connect(rpc.port);
    s.set_write_timeout(Some(Duration::from_secs(10))).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(30))).unwrap();
    s.write_all(&g2_large_reply_request(&sid, &[])).unwrap();
    // garbage while the reply is outstanding and unread; the server may already have given up on the connection
    let _ = s.write_all(&[b'x'; 16384]);
    let mut buf = Vec::new();
    let r = g2_read_response(&mut s, &mut buf, false);
    assert_eq!(r.status, 404, "{:?}", g2_snip(&r.body));
    assert_eq!(
        r.header("Content-Length")
            .and_then(|v| v.parse::<usize>().ok()),
        Some(r.body.len())
    );
    assert!(
        r.body.len() > 3 << 20,
        "the reply was {} bytes",
        r.body.len()
    );
    drop(s);
    let r = one_response(&roundtrip(
        rpc.port,
        &http11("GET", "/transmission/rpc", &[], b""),
    ));
    assert_eq!(r.status, 409, "{r:?}");
}

/// C15: an idle HTTP/1.1 keep-alive connection is NOT closed by the server: libevent's server side has no default idle
/// timeout (`http->timeout` is only used when `evhttp_set_timeout` was called, http.c 4334-4336; rpc_server.rs never
/// calls it; the 50 s HTTP_READ_TIMEOUT is for client connections). Observed on the evhttp build: after 55 s idle the
/// connection is still open and serves the next request. Phase 1 correction of the inventory expectation (it said the
/// server closes after 50 s). Waits out 55 s: stays in the normal suite (COORD ruling on R1).
/// Source: regress_http.c `http_close_detection_test` (line 2370), `http_close_detection_delay_test` (2375). Inventory id C15.
#[test]
fn rw31d_c15_idle_keep_alive_is_not_closed_by_the_server() {
    let rpc = RpcSession::start(|_| {});
    let mut s = connect(rpc.port);
    s.write_all(&g2_req_no_conn("OPTIONS", "/transmission/rpc", &[], b""))
        .unwrap();
    let mut buf = Vec::new();
    let r = g2_read_response(&mut s, &mut buf, false);
    assert_eq!(r.status, 200, "{r:?}");
    // the connection is now idle for longer than the 50 s a client-side evhttp connection would allow
    s.set_read_timeout(Some(Duration::from_secs(55))).unwrap();
    let start = Instant::now();
    let mut b = [0u8; 1];
    match s.read(&mut b) {
        Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
        other => panic!(
            "expected the idle connection to stay open, got {other:?} after {:?}",
            start.elapsed()
        ),
    }
    s.set_read_timeout(Some(Duration::from_secs(30))).unwrap();
    s.write_all(&g2_req_no_conn("GET", "/transmission/rpc", &[], b""))
        .unwrap();
    let r = g2_read_response(&mut s, &mut buf, false);
    assert_eq!(r.status, 409, "{r:?}");
}
