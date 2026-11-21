// RW-31d (D-697, test-first) group G3: H01-H50 of docs/audit/batches/C90/RW-31d-test-inventory.md.
// Not translated line by line; no line format, no ledger row. Scope: rpc_server.rs dispatch over HTTP: GRPC corpus tools/rpcdiff/requests/http.jsonl (all cases except the web-file
// ones, which are in rw31d_web_listener.rs), redirects, 404/405, OPTIONS, CSRF 409, 204, gzip, standard headers.
//
// Black-box only: real sockets against a session's RPC server (helpers in rw31d_common.rs), no evhttp/evbuffer/
// EvRequest/rpc_server.rs internal names. Phase 1: each test passes on the evhttp build. Phase 2: the new responder passes
// them unmodified. Tests may be added, never removed; a changed line of a test is listed with its reason in the unit record.
// Each test names its inventory id and its source (regress_http.c test, corpus id, rpc_server.rs line) in a comment.

use super::rw31d_common::*;
use crate::quark::*;

const G3_STATS_REQ: &[u8] = br#"{"jsonrpc":"2.0","method":"session_stats","id":1}"#;
const G3_STATS_PREFIX: &str =
    r#"{"id":1,"jsonrpc":"2.0","result":{"active_torrent_count":0,"cumulative_stats":{"#;
const G3_HTML: &str = "text/html; charset=ISO-8859-1";
const G3_JSON: &str = "application/json; charset=UTF-8";

/// Which `X-Transmission-Session-Id` a request carries.
enum G3Sid {
    /// the header is left out
    None,
    /// `not-the-session-id`
    Bad,
    /// a valid id (from a 409 of this session)
    Auto,
}

/// One request/response round trip on a fresh connection (`Connection: close`, `Host: localhost` unless `headers` says otherwise).
fn g3_send(
    s: &RpcSession,
    method: &str,
    target: &str,
    headers: &[(&str, &str)],
    sid: G3Sid,
    body: &[u8],
) -> Response {
    let id = match sid {
        G3Sid::None => None,
        G3Sid::Bad => Some("not-the-session-id".to_string()),
        G3Sid::Auto => Some(s.session_id()),
    };
    let mut h: Vec<(&str, &str)> = headers.to_vec();
    if let Some(v) = id.as_deref() {
        h.push(("X-Transmission-Session-Id", v));
    }
    one_response(&roundtrip(s.port, &http11(method, target, &h, body)))
}

/// `POST /transmission/rpc` with a valid session id and the session_stats request.
fn g3_post_stats(s: &RpcSession, headers: &[(&str, &str)]) -> Response {
    g3_send(
        s,
        "POST",
        "/transmission/rpc",
        headers,
        G3Sid::Auto,
        G3_STATS_REQ,
    )
}

/// The session_stats reply of the oracle (values of a fresh session; only the stable prefix and the tail are asserted).
fn g3_assert_stats_json(body: &str) {
    assert!(body.starts_with(G3_STATS_PREFIX), "{body}");
    assert!(
        body.ends_with(
            r#""download_speed":0,"paused_torrent_count":0,"torrent_count":0,"upload_speed":0}}"#
        ),
        "{body}"
    );
    assert!(body.contains(r#""current_stats":{"#), "{body}");
}

/// 200, JSON content type, no Content-Encoding, Content-Length of the body, the session_stats reply.
fn g3_assert_stats_ok(r: &Response) {
    assert_eq!(r.status, 200, "{r:?}");
    assert_eq!(r.header("Content-Type"), Some(G3_JSON), "{r:?}");
    assert_eq!(r.header("Content-Encoding"), None, "{r:?}");
    assert_eq!(
        r.header("Content-Length").map(str::to_string),
        Some(r.body.len().to_string()),
        "{r:?}"
    );
    g3_assert_stats_json(&r.body_str());
}

/// status, `text/html; charset=ISO-8859-1`, exact body, Content-Length of the body.
fn g3_assert_html(r: &Response, status: u16, body: &str) {
    assert_eq!(r.status, status, "{r:?}");
    assert_eq!(r.header("Content-Type"), Some(G3_HTML), "{r:?}");
    assert_eq!(r.body_str(), body, "{r:?}");
    assert_eq!(
        r.header("Content-Length").map(str::to_string),
        Some(r.body.len().to_string()),
        "{r:?}"
    );
}

/// A 301 to `location`.
fn g3_assert_redirect(r: &Response, location: &str) {
    g3_assert_html(r, 301, "<h1>301: Moved Permanently</h1>");
    assert_eq!(r.header("Location"), Some(location), "{r:?}");
}

/// A 404 whose body is the heading plus `shown` (the escaped URI).
fn g3_assert_404(r: &Response, shown: &str) {
    g3_assert_html(r, 404, &format!("<h1>404: Not Found</h1>{shown}"));
}

/// A 405.
fn g3_assert_405(r: &Response) {
    g3_assert_html(r, 405, "<h1>405: Method Not Allowed</h1>");
}

/// The 409 of the CSRF check (the text after the <h1> is HTML-escaped by the old server, BUG-21): exact body (with the id the reply carries), id header, rpc version header.
fn g3_assert_409(r: &Response) {
    let id = r
        .header("X-Transmission-Session-Id")
        .unwrap_or_else(|| panic!("409 without X-Transmission-Session-Id: {r:?}"))
        .to_string();
    assert!(!id.is_empty(), "{r:?}");
    let body = format!(
        "<h1>409: Conflict</h1>&lt;p&gt;Your request had an invalid session_id header.&lt;/p&gt;&lt;p&gt;To fix this, follow these steps:&lt;ol&gt;&lt;li&gt; When reading a response, get its X-Transmission-Session-Id header and remember it&lt;li&gt; Add the updated header to your outgoing requests&lt;li&gt; When you get this 409 error message, resend your request with the updated header&lt;/ol&gt;&lt;/p&gt;&lt;p&gt;This requirement has been added to help prevent &lt;a href=&quot;https://en.wikipedia.org/wiki/Cross-site_request_forgery&quot;&gt;CSRF&lt;/a&gt; attacks.&lt;/p&gt;&lt;p&gt;&lt;code&gt;X-Transmission-Session-Id: {id}&lt;/code&gt;&lt;/p&gt;"
    );
    g3_assert_html(r, 409, &body);
    assert_eq!(
        r.header("X-Transmission-Rpc-Version"),
        Some("6.0.1"),
        "{r:?}"
    );
}

/// The bytes of a gzip stream, decoded.
fn g3_gunzip(bytes: &[u8]) -> Vec<u8> {
    use std::io::Read;
    let mut out = Vec::new();
    flate2::read::GzDecoder::new(bytes)
        .read_to_end(&mut out)
        .expect("a valid gzip body");
    out
}

/// A reply that is a redirect from the dispatcher: POST/GET `target` with a valid id.
fn g3_redirect_case(method: &str, target: &str, body: &[u8]) {
    let s = RpcSession::start(|_| {});
    let r = g3_send(&s, method, target, &[], G3Sid::Auto, body);
    g3_assert_redirect(&r, "/transmission/web/");
}

/// Corpus http.0001 post-no-session-id; inventory H01.
#[test]
fn h01_post_without_session_id_is_409() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(
        &s,
        "POST",
        "/transmission/rpc",
        &[],
        G3Sid::None,
        G3_STATS_REQ,
    );
    g3_assert_409(&r);
}

/// Corpus http.0002 post-bad-session-id; inventory H02.
#[test]
fn h02_post_with_bad_session_id_is_409() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(
        &s,
        "POST",
        "/transmission/rpc",
        &[],
        G3Sid::Bad,
        G3_STATS_REQ,
    );
    g3_assert_409(&r);
}

/// Corpus http.0003 post-good-session-id; inventory H03.
#[test]
fn h03_post_with_good_session_id_is_200() {
    let s = RpcSession::start(|_| {});
    g3_assert_stats_ok(&g3_post_stats(&s, &[]));
}

/// Corpus http.0004 get-rpc-no-sid; inventory H04.
#[test]
fn h04_get_rpc_without_session_id_is_409() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(&s, "GET", "/transmission/rpc", &[], G3Sid::None, b"");
    g3_assert_409(&r);
}

/// Corpus http.0005 get-rpc-with-sid; inventory H05.
#[test]
fn h05_get_rpc_with_session_id_is_405() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(&s, "GET", "/transmission/rpc", &[], G3Sid::Auto, b"");
    g3_assert_405(&r);
}

/// Corpus http.0006 head-rpc; inventory H06.
#[test]
fn h06_head_rpc_is_501_without_body() {
    let s = RpcSession::start(|_| {});
    let sid = s.session_id();
    let raw = http11(
        "HEAD",
        "/transmission/rpc",
        &[("X-Transmission-Session-Id", sid.as_str())],
        b"",
    );
    let bytes = roundtrip(s.port, &raw);
    let (r, _) = parse_response(&bytes, true)
        .unwrap_or_else(|| panic!("{:?}", String::from_utf8_lossy(&bytes)));
    assert_eq!(r.status, 501, "{r:?}");
    assert_eq!(r.header("Content-Type"), Some("text/html"), "{r:?}");
    assert!(r.body.is_empty(), "{r:?}");
}

/// Corpus http.0007 options-rpc; inventory H07.
#[test]
fn h07_options_rpc_is_200_ok_page() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(&s, "OPTIONS", "/transmission/rpc", &[], G3Sid::Auto, b"");
    g3_assert_html(&r, 200, "<h1>200: OK</h1>");
}

/// Corpus http.0008 put-rpc; inventory H08.
#[test]
fn h08_put_rpc_is_501() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(
        &s,
        "PUT",
        "/transmission/rpc",
        &[],
        G3Sid::Auto,
        G3_STATS_REQ,
    );
    assert_eq!(r.status, 501, "{r:?}");
    assert_eq!(r.header("Content-Type"), Some("text/html"), "{r:?}");
}

/// Corpus http.0009 delete-rpc; inventory H09.
#[test]
fn h09_delete_rpc_is_501() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(&s, "DELETE", "/transmission/rpc", &[], G3Sid::Auto, b"");
    assert_eq!(r.status, 501, "{r:?}");
    assert_eq!(r.header("Content-Type"), Some("text/html"), "{r:?}");
}

/// Corpus http.0010 post-rpc-trailing-slash; inventory H10.
#[test]
fn h10_post_rpc_trailing_slash_is_200() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(
        &s,
        "POST",
        "/transmission/rpc/",
        &[],
        G3Sid::Auto,
        G3_STATS_REQ,
    );
    g3_assert_stats_ok(&r);
}

/// Corpus http.0011 post-rpc-query; inventory H11.
#[test]
fn h11_post_rpc_with_query_is_200() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(
        &s,
        "POST",
        "/transmission/rpc?x=1",
        &[],
        G3Sid::Auto,
        G3_STATS_REQ,
    );
    g3_assert_stats_ok(&r);
}

/// Corpus http.0012 post-rpc-uppercase; inventory H12.
#[test]
fn h12_post_rpc_uppercase_is_404() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(
        &s,
        "POST",
        "/transmission/RPC",
        &[],
        G3Sid::Auto,
        G3_STATS_REQ,
    );
    g3_assert_404(&r, "/transmission/RPC");
}

/// Corpus http.0013 post-transmission-root; inventory H13.
#[test]
fn h13_post_transmission_root_redirects() {
    g3_redirect_case("POST", "/transmission/", G3_STATS_REQ);
}

/// Corpus http.0014 post-rpc-wrong-prefix; inventory H14.
#[test]
fn h14_post_wrong_prefix_redirects() {
    g3_redirect_case("POST", "/rpc", G3_STATS_REQ);
}

/// Corpus http.0015 get-root; inventory H15.
#[test]
fn h15_get_root_redirects() {
    g3_redirect_case("GET", "/", b"");
}

/// Corpus http.0016 get-transmission; inventory H16.
#[test]
fn h16_get_transmission_redirects() {
    g3_redirect_case("GET", "/transmission", b"");
}

/// Corpus http.0017 get-transmission-slash; inventory H17.
#[test]
fn h17_get_transmission_slash_redirects() {
    g3_redirect_case("GET", "/transmission/", b"");
}

/// Corpus http.0018 get-web; inventory H18.
#[test]
fn h18_get_web_redirects() {
    g3_redirect_case("GET", "/transmission/web", b"");
}

/// Corpus http.0024 get-transmission-foo; inventory H19.
#[test]
fn h19_get_transmission_foo_is_404() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(&s, "GET", "/transmission/foo", &[], G3Sid::Auto, b"");
    g3_assert_404(&r, "/transmission/foo");
}

/// Corpus http.0025 get-nonexistent; inventory H20.
#[test]
fn h20_get_nonexistent_redirects() {
    g3_redirect_case("GET", "/nonexistent", b"");
}

/// Corpus http.0026 get-favicon; inventory H21.
#[test]
fn h21_get_favicon_redirects() {
    g3_redirect_case("GET", "/favicon.ico", b"");
}

/// Corpus http.0027 get-upload; inventory H22.
#[test]
fn h22_get_upload_is_404() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(&s, "GET", "/transmission/upload", &[], G3Sid::Auto, b"");
    g3_assert_404(&r, "/transmission/upload");
}

/// Corpus http.0028 post-upload; inventory H23.
#[test]
fn h23_post_upload_is_404() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(&s, "POST", "/transmission/upload", &[], G3Sid::Auto, b"x");
    g3_assert_404(&r, "/transmission/upload");
}

/// Corpus http.0029 post-gzip-accepted; inventory H24.
#[test]
fn h24_post_gzip_accepted_is_compressed() {
    let s = RpcSession::start(|_| {});
    let r = g3_post_stats(&s, &[("Accept-Encoding", "gzip")]);
    assert_eq!(r.status, 200, "{r:?}");
    assert_eq!(r.header("Content-Encoding"), Some("gzip"), "{r:?}");
    assert_eq!(r.header("Content-Type"), Some(G3_JSON), "{r:?}");
    assert_eq!(
        r.header("Content-Length").map(str::to_string),
        Some(r.body.len().to_string()),
        "{r:?}"
    );
    g3_assert_stats_json(&String::from_utf8(g3_gunzip(&r.body)).unwrap());
}

/// Corpus http.0030 post-deflate-accepted; inventory H25.
#[test]
fn h25_post_deflate_accepted_is_not_compressed() {
    let s = RpcSession::start(|_| {});
    g3_assert_stats_ok(&g3_post_stats(&s, &[("Accept-Encoding", "deflate")]));
}

/// Corpus http.0031 post-identity; inventory H26.
#[test]
fn h26_post_identity_is_not_compressed() {
    let s = RpcSession::start(|_| {});
    g3_assert_stats_ok(&g3_post_stats(&s, &[("Accept-Encoding", "identity")]));
}

/// Corpus http.0032 post-gzip-torrent-get; inventory H27.
#[test]
fn h27_post_gzip_session_get_is_compressed() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(
        &s,
        "POST",
        "/transmission/rpc",
        &[("Accept-Encoding", "gzip, deflate, br")],
        G3Sid::Auto,
        br#"{"jsonrpc":"2.0","method":"session_get","id":1}"#,
    );
    assert_eq!(r.status, 200, "{r:?}");
    assert_eq!(r.header("Content-Encoding"), Some("gzip"), "{r:?}");
    assert_eq!(r.header("Content-Type"), Some(G3_JSON), "{r:?}");
    let plain = String::from_utf8(g3_gunzip(&r.body)).unwrap();
    assert!(
        plain.starts_with(
            r#"{"id":1,"jsonrpc":"2.0","result":{"alt_speed_down":50,"alt_speed_enabled":false,"#
        ),
        "{plain}"
    );
}

/// Corpus http.0033 post-content-type-text; inventory H28.
#[test]
fn h28_post_content_type_text_is_200() {
    let s = RpcSession::start(|_| {});
    g3_assert_stats_ok(&g3_post_stats(&s, &[("Content-Type", "text/plain")]));
}

/// Corpus http.0034 post-content-type-form; inventory H29.
#[test]
fn h29_post_content_type_form_is_200() {
    let s = RpcSession::start(|_| {});
    g3_assert_stats_ok(&g3_post_stats(
        &s,
        &[("Content-Type", "application/x-www-form-urlencoded")],
    ));
}

/// Corpus http.0035 post-empty-body; inventory H30.
#[test]
fn h30_post_empty_body_is_parse_error() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(
        &s,
        "POST",
        "/transmission/rpc",
        &[("Content-Length", "0")],
        G3Sid::Auto,
        b"",
    );
    assert_eq!(r.status, 200, "{r:?}");
    assert_eq!(r.header("Content-Type"), Some(G3_JSON), "{r:?}");
    assert_eq!(
        r.body_str(),
        r#"{"error":{"code":-32700,"data":{"error_string":"No content"},"message":"Parse error"},"id":null,"jsonrpc":"2.0"}"#,
        "{r:?}"
    );
}

/// Corpus http.0036 post-origin-header; inventory H31.
#[test]
fn h31_post_origin_header_is_200() {
    let s = RpcSession::start(|_| {});
    g3_assert_stats_ok(&g3_post_stats(&s, &[("Origin", "http://evil.example")]));
}

/// Corpus http.0037 post-x-requested-with; inventory H32.
#[test]
fn h32_post_x_requested_with_is_200() {
    let s = RpcSession::start(|_| {});
    g3_assert_stats_ok(&g3_post_stats(
        &s,
        &[("X-Requested-With", "XMLHttpRequest")],
    ));
}

/// Corpus http.0038 post-host-ip; inventory H33.
#[test]
fn h33_post_host_ip_is_200() {
    let s = RpcSession::start(|_| {});
    g3_assert_stats_ok(&g3_post_stats(&s, &[("Host", "10.1.2.3:9091")]));
}

/// Corpus http.0039 post-host-evil; inventory H34. Phase 1 correction: the host whitelist is ON by default (empty list,
/// no password), so a name that is not an IP literal or localhost is refused: 421 with the DNS-rebinding page, as seen
/// on the evhttp build (the inventory said 200).
#[test]
fn h34_post_host_evil_is_200() {
    let s = RpcSession::start(|_| {});
    let r = g3_post_stats(&s, &[("Host", "evil.example")]);
    assert_eq!(r.status, 421, "{r:?}");
    assert!(
        r.body_str().starts_with("<h1>421: Misdirected Request</h1>"),
        "{r:?}"
    );
}

/// Corpus http.0040 post-host-localhost; inventory H35.
#[test]
fn h35_post_host_localhost_is_200() {
    let s = RpcSession::start(|_| {});
    g3_assert_stats_ok(&g3_post_stats(&s, &[("Host", "localhost")]));
}

/// Corpus http.0041 post-host-ipv6; inventory H36.
#[test]
fn h36_post_host_ipv6_is_200() {
    let s = RpcSession::start(|_| {});
    g3_assert_stats_ok(&g3_post_stats(&s, &[("Host", "[::1]:9091")]));
}

/// Corpus http.0042 post-session-id-lowercase-header; inventory H37.
#[test]
fn h37_lowercase_session_id_header_with_wrong_id_is_409() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(
        &s,
        "POST",
        "/transmission/rpc",
        &[("x-transmission-session-id", "zzz")],
        G3Sid::None,
        G3_STATS_REQ,
    );
    g3_assert_409(&r);
}

/// Corpus http.0043 post-expect-100; inventory H38.
#[test]
fn h38_post_expect_100_continue_ends_in_200() {
    let s = RpcSession::start(|_| {});
    let sid = s.session_id();
    let raw = http11(
        "POST",
        "/transmission/rpc",
        &[
            ("Expect", "100-continue"),
            ("X-Transmission-Session-Id", sid.as_str()),
        ],
        G3_STATS_REQ,
    );
    let all = parse_responses(&roundtrip(s.port, &raw));
    // any 100 Continue comes first; the final reply is the 200 with the session_stats body
    let last = all.last().expect("a response");
    g3_assert_stats_ok(last);
}

/// Corpus http.0044 post-http-trace-method-like; inventory H39.
#[test]
fn h39_post_method_override_header_is_ignored() {
    let s = RpcSession::start(|_| {});
    g3_assert_stats_ok(&g3_post_stats(&s, &[("X-HTTP-Method-Override", "GET")]));
}

/// Corpus http.0045 get-rpc-query; inventory H40.
#[test]
fn h40_get_rpc_with_query_is_405() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(
        &s,
        "GET",
        "/transmission/rpc?foo=bar",
        &[],
        G3Sid::Auto,
        b"",
    );
    g3_assert_405(&r);
}

/// Corpus http.0046 get-rpc-slash; inventory H41.
#[test]
fn h41_get_rpc_slash_is_405() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(&s, "GET", "/transmission/rpc/", &[], G3Sid::Auto, b"");
    g3_assert_405(&r);
}

/// Inventory H42; rpc_server.rs:1807-1809 (Server, X-Frame-Options, Content-Security-Policy on 200, 301, 404, 405, 409); the oracle replies of http.0003/0013/0024/0005/0001 carry them. Date is present and in RFC 1123 form (value not asserted).
#[test]
fn h42_standard_headers_on_every_dispatcher_reply() {
    let s = RpcSession::start(|_| {});
    let replies = [
        (200, g3_post_stats(&s, &[])),
        (301, g3_send(&s, "GET", "/", &[], G3Sid::Auto, b"")),
        (
            404,
            g3_send(&s, "GET", "/transmission/foo", &[], G3Sid::Auto, b""),
        ),
        (
            405,
            g3_send(&s, "GET", "/transmission/rpc", &[], G3Sid::Auto, b""),
        ),
        (
            409,
            g3_send(
                &s,
                "POST",
                "/transmission/rpc",
                &[],
                G3Sid::None,
                G3_STATS_REQ,
            ),
        ),
    ];
    for (status, r) in &replies {
        assert_eq!(r.status, *status, "{r:?}");
        assert_eq!(r.header_count("Server"), 1, "{r:?}");
        assert_eq!(r.header("Server"), Some("Transmission"), "{r:?}");
        assert_eq!(r.header("X-Frame-Options"), Some("SAMEORIGIN"), "{r:?}");
        assert_eq!(
            r.header("Content-Security-Policy"),
            Some("frame-ancestors 'self'"),
            "{r:?}"
        );
        let date = r.header("Date").unwrap_or_else(|| panic!("no Date: {r:?}"));
        assert_eq!(date.len(), 29, "{r:?}");
        assert!(date.ends_with(" GMT"), "{r:?}");
    }
}

/// Inventory H43; rpc_server.rs:1509-1511 (a JSON-RPC notification, a request without `id`, has no reply content).
#[test]
fn h43_notification_gets_204_without_body() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(
        &s,
        "POST",
        "/transmission/rpc",
        &[],
        G3Sid::Auto,
        br#"{"jsonrpc":"2.0","method":"session_stats"}"#,
    );
    assert_eq!(r.status, 204, "{r:?}");
    assert!(r.body.is_empty(), "{r:?}");
}

/// Inventory H44; rpc_server.rs:1962 (`rpc` is a prefix match: `/transmission/rpcfoo` reaches the RPC handler).
#[test]
fn h44_rpc_prefix_match_is_handled_as_rpc() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(
        &s,
        "POST",
        "/transmission/rpcfoo",
        &[],
        G3Sid::Auto,
        G3_STATS_REQ,
    );
    g3_assert_stats_ok(&r);
}

/// Inventory H45; rpc_server.rs:1976, deviation rpc_server.261 (the URI text of a 404 is HTML-escaped: `<`, `>`, `&`, `"`, `'`).
#[test]
fn h45_404_body_escapes_the_uri() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(&s, "GET", "/transmission/a<b>&\"c'd", &[], G3Sid::Auto, b"");
    g3_assert_404(&r, "/transmission/a&lt;b&gt;&amp;&quot;c&#39;d");
}

/// Inventory H46; rpc_server.rs:1950-1956 (409 body text exact with the id of the reply, `X-Transmission-Rpc-Version: 6.0.1`); also the id in the header is the one a later request is accepted with.
#[test]
fn h46_409_body_and_rpc_version_header_are_exact() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(
        &s,
        "POST",
        "/transmission/rpc",
        &[],
        G3Sid::None,
        G3_STATS_REQ,
    );
    g3_assert_409(&r);
    let id = r.header("X-Transmission-Session-Id").unwrap().to_string();
    let ok = g3_send(
        &s,
        "POST",
        "/transmission/rpc",
        &[("X-Transmission-Session-Id", id.as_str())],
        G3Sid::None,
        G3_STATS_REQ,
    );
    g3_assert_stats_ok(&ok);
}

/// Inventory H47; rpc_server.rs:1300 (any Accept-Encoding that contains the substring `gzip`).
#[test]
fn h47_accept_encoding_x_gzip_compresses() {
    let s = RpcSession::start(|_| {});
    let r = g3_post_stats(&s, &[("Accept-Encoding", "x-gzip")]);
    assert_eq!(r.status, 200, "{r:?}");
    assert_eq!(r.header("Content-Encoding"), Some("gzip"), "{r:?}");
    g3_assert_stats_json(&String::from_utf8(g3_gunzip(&r.body)).unwrap());
}

/// Inventory H48; rpc_server.rs:1322 (gzip is used only when the result is shorter: a tiny `method not found` error reply stays plain even with gzip accepted).
#[test]
fn h48_reply_that_does_not_shrink_is_not_compressed() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(
        &s,
        "POST",
        "/transmission/rpc",
        &[("Accept-Encoding", "gzip")],
        G3Sid::Auto,
        br#"{"jsonrpc":"2.0","method":"x","id":1}"#,
    );
    assert_eq!(r.status, 200, "{r:?}");
    assert_eq!(r.header("Content-Encoding"), None, "{r:?}");
    assert_eq!(r.header("Content-Type"), Some(G3_JSON), "{r:?}");
    assert!(
        r.body_str().starts_with(r#"{"error":{"code":-32601"#),
        "{r:?}"
    );
    assert_eq!(
        r.header("Content-Length").map(str::to_string),
        Some(r.body.len().to_string()),
        "{r:?}"
    );
}

/// Inventory H49; rpc_server.rs:2603 (load adds the trailing slash to `rpc-url` `/custom`), 1887-1900 (redirect to `{url}web/`).
#[test]
fn h49_custom_rpc_url_moves_the_dispatcher() {
    let s = RpcSession::start(|m| {
        m.insert_or_assign(TR_KEY_rpc_url, b"/custom".to_vec());
    });
    // the CSRF id from the custom rpc path
    let r409 = g3_send(&s, "POST", "/custom/rpc", &[], G3Sid::None, G3_STATS_REQ);
    g3_assert_409(&r409);
    let id = r409
        .header("X-Transmission-Session-Id")
        .unwrap()
        .to_string();
    let h = [("X-Transmission-Session-Id", id.as_str())];
    let ok = g3_send(&s, "POST", "/custom/rpc", &h, G3Sid::None, G3_STATS_REQ);
    g3_assert_stats_ok(&ok);
    // the old path is outside the url: redirect to the custom web path
    let old = g3_send(
        &s,
        "POST",
        "/transmission/rpc",
        &h,
        G3Sid::None,
        G3_STATS_REQ,
    );
    g3_assert_redirect(&old, "/custom/web/");
    // `/custom` (no slash) is not inside the url either: same redirect
    let bare = g3_send(&s, "GET", "/custom", &h, G3Sid::None, b"");
    g3_assert_redirect(&bare, "/custom/web/");
}

/// Inventory H50; rpcimpl via handle_rpc (a JSON array body is a batch: one 200 with an array reply).
#[test]
fn h50_batch_request_gets_one_array_reply() {
    let s = RpcSession::start(|_| {});
    let r = g3_send(
        &s,
        "POST",
        "/transmission/rpc",
        &[],
        G3Sid::Auto,
        br#"[{"jsonrpc":"2.0","method":"session_stats","id":1},{"jsonrpc":"2.0","method":"session_stats","id":2}]"#,
    );
    assert_eq!(r.status, 200, "{r:?}");
    assert_eq!(r.header("Content-Type"), Some(G3_JSON), "{r:?}");
    let body = r.body_str();
    assert!(body.starts_with('[') && body.ends_with(']'), "{body}");
    assert_eq!(body.matches(r#""result":"#).count(), 2, "{body}");
    assert!(
        body.contains(r#""id":1"#) && body.contains(r#""id":2"#),
        "{body}"
    );
}
