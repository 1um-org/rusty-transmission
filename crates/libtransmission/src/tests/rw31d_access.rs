// RW-31d (D-697, test-first) group G4: A01-A51 of docs/audit/batches/C90/RW-31d-test-inventory.md.
// Not translated line by line; no line format, no ledger row. Scope: access control over HTTP: GRPC corpus auth.jsonl, ipwl.jsonl, hostwl.jsonl, plus Basic auth / 401, anti-brute-force 403,
// IP whitelist 403 (IPv4-mapped), host whitelist 421, the order of the checks.
//
// Black-box only: real sockets against a session's RPC server (helpers in rw31d_common.rs), no evhttp/evbuffer/
// EvRequest/rpc_server.rs internal names. Phase 1: each test passes on the evhttp build. Phase 2: the new responder passes
// them unmodified. Tests may be added, never removed; a changed line of a test is listed with its reason in the unit record.
// Each test names its inventory id and its source (regress_http.c test, corpus id, rpc_server.rs line) in a comment.
use super::rw31d_common::*;
use super::test_fixtures::Sandbox;
use super::utils_test::EnvGuard;
use crate::quark::*;
use crate::variant::*;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;

// ---------------------------------------------------------------------------------------------------------------------
// Local helpers (prefixed g4_; rw31d_common.rs is not edited)
// ---------------------------------------------------------------------------------------------------------------------

/// Settings of tools/rpcdiff/requests/manifest.json group `auth`.
fn g4_auth_settings(m: &mut tr_variant__Map) {
    m.insert_or_assign(TR_KEY_rpc_authentication_required, true);
    m.insert_or_assign(TR_KEY_rpc_username, b"alice".to_vec());
    m.insert_or_assign(TR_KEY_rpc_password, b"secret".to_vec());
    m.insert_or_assign(TR_KEY_anti_brute_force_enabled, true);
    m.insert_or_assign(TR_KEY_anti_brute_force_threshold, 3_i64);
}

/// Group `ipwl`: the corpus whitelist `127.0.0.1` named the corpus client, which was not loopback; here the whitelist
/// excludes loopback.
fn g4_ipwl_settings(m: &mut tr_variant__Map) {
    m.insert_or_assign(TR_KEY_rpc_whitelist_enabled, true);
    m.insert_or_assign(TR_KEY_rpc_whitelist, b"10.0.0.1".to_vec());
}

/// Group `hostwl`.
fn g4_hostwl_settings(m: &mut tr_variant__Map) {
    m.insert_or_assign(TR_KEY_rpc_host_whitelist_enabled, true);
    m.insert_or_assign(
        TR_KEY_rpc_host_whitelist,
        b"rd-allowed.example,*.rd-allowed.example".to_vec(),
    );
}

const G4_INDEX: &str = "<!doctype html><html><body>g4 web index</body></html>\n";
const G4_GOOD: &str = "Basic YWxpY2U6c2VjcmV0"; // alice:secret
const G4_BODY: &[u8] =
    br#"{"jsonrpc":"2.0","method":"session_get","params":{"fields":["version"]},"id":1}"#;
const G4_401: &str = "<h1>401: Unauthorized</h1>";
const G4_403: &str = "<h1>403: Forbidden</h1>";
// The old server HTML-escapes the text after the <h1> (rpc_server.rs simple_response_body, BUG-21): the page shows the markup as text.
const G4_421: &str = "<h1>421: Misdirected Request</h1>&lt;p&gt;Transmission received your request, but the hostname was unrecognized.&lt;/p&gt;&lt;p&gt;To fix this, choose one of the following options:&lt;ul&gt;&lt;li&gt;Enable password authentication, then any hostname is allowed.&lt;/li&gt;&lt;li&gt;Add the hostname you want to use to the whitelist in settings.&lt;/li&gt;&lt;/ul&gt;&lt;/p&gt;&lt;p&gt;If you&#39;re editing settings.json, see the &#39;rpc_host_whitelist&#39; and &#39;rpc_host_whitelist_enabled&#39; entries.&lt;/p&gt;&lt;p&gt;This requirement has been added to help prevent &lt;a href=&quot;https://en.wikipedia.org/wiki/DNS_rebinding&quot;&gt;DNS Rebinding&lt;/a&gt; attacks.&lt;/p&gt;";
/// auth.0015-auth.0020: `alice:wrong0` .. `alice:wrong5`.
const G4_WRONG: [&str; 6] = [
    "Basic YWxpY2U6d3Jvbmcw",
    "Basic YWxpY2U6d3Jvbmcx",
    "Basic YWxpY2U6d3Jvbmcy",
    "Basic YWxpY2U6d3Jvbmcz",
    "Basic YWxpY2U6d3Jvbmc0",
    "Basic YWxpY2U6d3Jvbmc1",
];

/// A session plus, when asked, a web client directory (one index.html) that lives as long as the session.
struct G4 {
    s: RpcSession,
    _web: Option<Sandbox>,
}

fn g4_start(configure: impl FnOnce(&mut tr_variant__Map), web: bool) -> G4 {
    if !web {
        return G4 {
            s: RpcSession::start(configure),
            _web: None,
        };
    }
    let sb = Sandbox::new();
    let dir = std::str::from_utf8(sb.path()).unwrap().to_string();
    std::fs::write(format!("{dir}/index.html"), G4_INDEX).unwrap();
    // the web dir is read once, in tr_rpc_server::new, so the variable is held only around the start
    let _env = EnvGuard::set("CLUTCH_HOME", std::ffi::OsStr::from_bytes(sb.path()));
    let s = RpcSession::start(configure);
    G4 { s, _web: Some(sb) }
}

/// POST /transmission/rpc with the corpus body and `headers`.
fn g4_post(port: u16, headers: &[(&str, &str)]) -> Response {
    one_response(&roundtrip(
        port,
        &http11("POST", "/transmission/rpc", headers, G4_BODY),
    ))
}

/// GET /transmission/web/ with `headers`.
fn g4_web(port: u16, headers: &[(&str, &str)]) -> Response {
    one_response(&roundtrip(
        port,
        &http11("GET", "/transmission/web/", headers, b""),
    ))
}

/// The CSRF id of a session that needs credentials: the 409 to a good-credentials request without an id.
fn g4_sid_auth(port: u16) -> String {
    let r = one_response(&roundtrip(
        port,
        &http11(
            "GET",
            "/transmission/rpc",
            &[("Authorization", G4_GOOD)],
            b"",
        ),
    ));
    assert_eq!(r.status, 409, "{r:?}");
    r.header("X-Transmission-Session-Id")
        .expect("409 without X-Transmission-Session-Id")
        .to_string()
}

/// Headers every reply of the RPC server carries (rpc_server.rs:1807-1809; evhttp adds Date, Content-Length).
fn g4_std_headers(r: &Response) {
    assert_eq!(r.header("Server"), Some("Transmission"), "{r:?}");
    assert_eq!(r.header("X-Frame-Options"), Some("SAMEORIGIN"), "{r:?}");
    assert_eq!(
        r.header("Content-Security-Policy"),
        Some("frame-ancestors 'self'"),
        "{r:?}"
    );
    assert!(
        r.header("Date").is_some_and(|d| d.ends_with(" GMT")),
        "{r:?}"
    );
    assert_eq!(
        r.header("Content-Length").map(str::to_string),
        Some(r.body.len().to_string()),
        "{r:?}"
    );
    assert_eq!(r.header("Connection"), Some("close"), "{r:?}");
}

/// An error/simple page: status, exact body, default content type, standard headers, and `WWW-Authenticate` only when
/// `www` (the corpus 401/403/421 pages).
fn g4_page(r: &Response, status: u16, body: &str, www: bool) {
    assert_eq!(r.status, status, "{r:?}");
    assert_eq!(r.body_str(), body, "{r:?}");
    assert_eq!(
        r.header("Content-Type"),
        Some("text/html; charset=ISO-8859-1"),
        "{r:?}"
    );
    g4_std_headers(r);
    if www {
        assert_eq!(
            r.header("WWW-Authenticate"),
            Some("Basic realm=\"Transmission\""),
            "{r:?}"
        );
        assert_eq!(r.header_count("WWW-Authenticate"), 1, "{r:?}");
    } else {
        assert_eq!(r.header_count("WWW-Authenticate"), 0, "{r:?}");
    }
}

/// The corpus `session_get` success: 200, JSON content type, `{"id":1,"jsonrpc":"2.0","result":{"version":"..."}}`.
fn g4_ok_json(r: &Response) {
    assert_eq!(r.status, 200, "{r:?}");
    assert_eq!(
        r.header("Content-Type"),
        Some("application/json; charset=UTF-8"),
        "{r:?}"
    );
    g4_std_headers(r);
    let b = r.body_str();
    assert!(
        b.starts_with(r#"{"id":1,"jsonrpc":"2.0","result":{"version":""#) && b.ends_with(r#""}}"#),
        "{r:?}"
    );
}

/// The web index served from the fixture web dir.
fn g4_ok_web(r: &Response) {
    assert_eq!(r.status, 200, "{r:?}");
    assert_eq!(r.header("Content-Type"), Some("text/html"), "{r:?}");
    g4_std_headers(r);
    assert_eq!(r.body_str(), G4_INDEX, "{r:?}");
}

// ---------------------------------------------------------------------------------------------------------------------
// A01-A14: auth.jsonl 0001-0014, a fresh session for each
// ---------------------------------------------------------------------------------------------------------------------

/// A01, GRPC corpus auth.0001.no-auth: no credentials, no session id: 401 with `WWW-Authenticate: Basic realm="Transmission"`.
#[test]
fn a01_auth_no_credentials_is_401_with_realm() {
    let g = g4_start(g4_auth_settings, false);
    let r = g4_post(g.s.port, &[]);
    g4_page(&r, 401, G4_401, true);
}

/// A02, GRPC corpus auth.0002.no-auth-with-sid: no credentials, with a session id: still 401 (the check comes before the id).
#[test]
fn a02_auth_no_credentials_with_sid_is_401() {
    let g = g4_start(g4_auth_settings, false);
    let sid = g4_sid_auth(g.s.port);
    let r = g4_post(g.s.port, &[("X-Transmission-Session-Id", &sid)]);
    g4_page(&r, 401, G4_401, true);
}

/// A03, GRPC corpus auth.0003.good-auth-no-sid: good credentials, no session id: 409 handing out the id.
#[test]
fn a03_auth_good_credentials_without_sid_is_409() {
    let g = g4_start(g4_auth_settings, false);
    let r = g4_post(g.s.port, &[("Authorization", G4_GOOD)]);
    assert_eq!(r.status, 409, "{r:?}");
    assert!(
        r.header("X-Transmission-Session-Id")
            .is_some_and(|v| !v.is_empty()),
        "{r:?}"
    );
    assert!(r.header("X-Transmission-Rpc-Version").is_some(), "{r:?}");
    assert_eq!(r.header_count("WWW-Authenticate"), 0, "{r:?}");
    g4_std_headers(&r);
}

/// A04, GRPC corpus auth.0004.good-auth: good credentials and session id: 200 with the JSON reply.
#[test]
fn a04_auth_good_credentials_with_sid_is_200() {
    let g = g4_start(g4_auth_settings, false);
    let sid = g4_sid_auth(g.s.port);
    let r = g4_post(
        g.s.port,
        &[
            ("Authorization", G4_GOOD),
            ("X-Transmission-Session-Id", &sid),
        ],
    );
    g4_ok_json(&r);
}

/// One bad-credentials corpus case: with a valid session id the request is a 401 with the realm.
macro_rules! g4_bad_auth {
    ($(#[$m:meta])* $name:ident, $auth:expr) => {
        $(#[$m])*
        #[test]
        fn $name() {
            let g = g4_start(g4_auth_settings, false);
            let sid = g4_sid_auth(g.s.port);
            let r = g4_post(
                g.s.port,
                &[("Authorization", $auth), ("X-Transmission-Session-Id", &sid)],
            );
            g4_page(&r, 401, G4_401, true);
        }
    };
}

g4_bad_auth! {
    /// A05, GRPC corpus auth.0005.wrong-password: `alice:nope`: 401.
    a05_auth_wrong_password_is_401, "Basic YWxpY2U6bm9wZQ=="
}
g4_bad_auth! {
    /// A06, GRPC corpus auth.0006.wrong-user: `bob:secret`: 401.
    a06_auth_wrong_user_is_401, "Basic Ym9iOnNlY3JldA=="
}
g4_bad_auth! {
    /// A07, GRPC corpus auth.0007.empty-credentials: `:` (empty user and password): 401.
    a07_auth_empty_credentials_is_401, "Basic Og=="
}
g4_bad_auth! {
    /// A08, GRPC corpus auth.0008.no-colon: `alice` without a colon: 401.
    a08_auth_no_colon_is_401, "Basic YWxpY2U="
}
g4_bad_auth! {
    /// A09, GRPC corpus auth.0009.password-with-colon: `alice:sec:ret` is not `alice:secret`: 401.
    a09_auth_password_with_colon_is_401, "Basic YWxpY2U6c2VjOnJldA=="
}
g4_bad_auth! {
    /// A10, GRPC corpus auth.0010.bad-base64: `Basic !!!`: 401.
    a10_auth_bad_base64_is_401, "Basic !!!"
}
g4_bad_auth! {
    /// A11, GRPC corpus auth.0011.bearer: a Bearer token: 401.
    a11_auth_bearer_is_401, "Bearer abc"
}
g4_bad_auth! {
    /// A12, GRPC corpus auth.0012.lowercase-basic: the scheme `basic` in lower case with good credentials: 401.
    a12_auth_lowercase_basic_is_401, "basic YWxpY2U6c2VjcmV0"
}

/// A13, GRPC corpus auth.0013.web-no-auth: the web path needs credentials too: 401 with the realm.
#[test]
fn a13_auth_web_without_credentials_is_401() {
    let g = g4_start(g4_auth_settings, true);
    let sid = g4_sid_auth(g.s.port);
    let r = g4_web(g.s.port, &[("X-Transmission-Session-Id", &sid)]);
    g4_page(&r, 401, G4_401, true);
}

/// A14, GRPC corpus auth.0014.web-auth: the web path with good credentials is served (the fixture web dir has an index.html).
#[test]
fn a14_auth_web_with_credentials_is_served() {
    let g = g4_start(g4_auth_settings, true);
    let sid = g4_sid_auth(g.s.port);
    let r = g4_web(
        g.s.port,
        &[
            ("Authorization", G4_GOOD),
            ("X-Transmission-Session-Id", &sid),
        ],
    );
    g4_ok_web(&r);
}

// ---------------------------------------------------------------------------------------------------------------------
// A15-A21: auth.jsonl 0015-0021, the brute-force run (threshold 3), replayed from a count of 0 in a fresh session
// ---------------------------------------------------------------------------------------------------------------------

/// The k-th wrong try (0-based) of the run: failures 1..3 are 401, the ones after are 403.
fn g4_wrong_try(port: u16, sid: &str, k: usize) {
    let r = g4_post(
        port,
        &[
            ("Authorization", G4_WRONG[k]),
            ("X-Transmission-Session-Id", sid),
        ],
    );
    if k < 3 {
        g4_page(&r, 401, G4_401, true);
    } else {
        g4_page(&r, 403, G4_403, false);
    }
}

macro_rules! g4_brute {
    ($(#[$m:meta])* $name:ident, $k:expr) => {
        $(#[$m])*
        #[test]
        fn $name() {
            let g = g4_start(g4_auth_settings, false);
            let sid = g4_sid_auth(g.s.port);
            for earlier in 0..$k {
                g4_wrong_try(g.s.port, &sid, earlier);
            }
            g4_wrong_try(g.s.port, &sid, $k);
        }
    };
}

g4_brute! {
    /// A15, GRPC corpus auth.0015.brute-force-0: first wrong password: 401 (count 0 -> 1).
    a15_brute_force_try_1_is_401, 0
}
g4_brute! {
    /// A16, GRPC corpus auth.0016.brute-force-1: second wrong password: 401.
    a16_brute_force_try_2_is_401, 1
}
g4_brute! {
    /// A17, GRPC corpus auth.0017.brute-force-2: third wrong password: 401 (the count reaches the threshold).
    a17_brute_force_try_3_is_401, 2
}
g4_brute! {
    /// A18, GRPC corpus auth.0018.brute-force-3: fourth wrong password: 403 (the ref 403 page, no `WWW-Authenticate`).
    a18_brute_force_try_4_is_403, 3
}
g4_brute! {
    /// A19, GRPC corpus auth.0019.brute-force-4: fifth wrong password: 403.
    a19_brute_force_try_5_is_403, 4
}
g4_brute! {
    /// A20, GRPC corpus auth.0020.brute-force-5: sixth wrong password: 403.
    a20_brute_force_try_6_is_403, 5
}

/// A21, GRPC corpus auth.0021.good-auth-after-brute-force: good credentials after the run are refused too: 403.
#[test]
fn a21_brute_force_good_credentials_after_the_run_are_403() {
    let g = g4_start(g4_auth_settings, false);
    let sid = g4_sid_auth(g.s.port);
    for k in 0..6 {
        g4_wrong_try(g.s.port, &sid, k);
    }
    let r = g4_post(
        g.s.port,
        &[
            ("Authorization", G4_GOOD),
            ("X-Transmission-Session-Id", &sid),
        ],
    );
    g4_page(&r, 403, G4_403, false);
}

// ---------------------------------------------------------------------------------------------------------------------
// A22-A24: ipwl.jsonl, the peer (loopback) is not on the whitelist
// ---------------------------------------------------------------------------------------------------------------------

/// A22, GRPC corpus ipwl.0001.ip-not-whitelisted: 403 for an rpc request without a session id.
#[test]
fn a22_ip_whitelist_refuses_rpc_without_sid() {
    let g = g4_start(g4_ipwl_settings, false);
    let r = g4_post(g.s.port, &[]);
    g4_page(&r, 403, G4_403, false);
}

/// A23, GRPC corpus ipwl.0002.ip-not-whitelisted-with-sid: 403 for an rpc request with a session id.
#[test]
fn a23_ip_whitelist_refuses_rpc_with_sid() {
    let g = g4_start(g4_ipwl_settings, false);
    // a session id cannot be had from a refused peer; any value shows the refusal does not depend on it
    let r = g4_post(
        g.s.port,
        &[("X-Transmission-Session-Id", "g4-any-session-id")],
    );
    g4_page(&r, 403, G4_403, false);
}

/// A24, GRPC corpus ipwl.0003.web-not-whitelisted: 403 for the web path (the whitelist is checked before the web path).
#[test]
fn a24_ip_whitelist_refuses_web() {
    let g = g4_start(g4_ipwl_settings, true);
    let r = g4_web(
        g.s.port,
        &[("X-Transmission-Session-Id", "g4-any-session-id")],
    );
    g4_page(&r, 403, G4_403, false);
}

// ---------------------------------------------------------------------------------------------------------------------
// A25-A43: hostwl.jsonl, whitelist `rd-allowed.example,*.rd-allowed.example`, no password
// ---------------------------------------------------------------------------------------------------------------------

/// A hostwl case with the Host the ref accepts: a valid session id, 200 with the JSON reply.
macro_rules! g4_host_ok {
    ($(#[$m:meta])* $name:ident, $host:expr) => {
        $(#[$m])*
        #[test]
        fn $name() {
            let g = g4_start(g4_hostwl_settings, false);
            let sid = g.s.session_id();
            let r = g4_post(
                g.s.port,
                &[("Host", $host), ("X-Transmission-Session-Id", &sid)],
            );
            g4_ok_json(&r);
        }
    };
}

/// A hostwl case with the Host the ref refuses: 421 with the DNS-rebinding page (before the session id is looked at).
macro_rules! g4_host_421 {
    ($(#[$m:meta])* $name:ident, $host:expr) => {
        $(#[$m])*
        #[test]
        fn $name() {
            let g = g4_start(g4_hostwl_settings, false);
            let sid = g.s.session_id();
            let r = g4_post(
                g.s.port,
                &[("Host", $host), ("X-Transmission-Session-Id", &sid)],
            );
            g4_page(&r, 421, G4_421, false);
        }
    };
}

g4_host_ok! {
    /// A25, GRPC corpus hostwl.0001.host-localhost: `localhost` is always acceptable: 200.
    a25_host_localhost_is_allowed, "localhost"
}
g4_host_ok! {
    /// A26, GRPC corpus hostwl.0002.host-localhost.: `localhost.` is acceptable: 200.
    a26_host_localhost_dot_is_allowed, "localhost."
}
g4_host_ok! {
    /// A27, GRPC corpus hostwl.0003.host-localhost:9091: `localhost` with a port: 200.
    a27_host_localhost_with_port_is_allowed, "localhost:9091"
}
g4_host_ok! {
    /// A28, GRPC corpus hostwl.0004.host-127.0.0.1: an IPv4 address is always acceptable: 200.
    a28_host_ipv4_is_allowed, "127.0.0.1"
}
g4_host_ok! {
    /// A29, GRPC corpus hostwl.0005.host-10.2.3.4:9091: an IPv4 address with a port: 200.
    a29_host_ipv4_with_port_is_allowed, "10.2.3.4:9091"
}
g4_host_ok! {
    /// A30, GRPC corpus hostwl.0006.host-[::1]: an IPv6 address without a port: 200.
    a30_host_ipv6_is_allowed, "[::1]"
}
g4_host_ok! {
    /// A31, GRPC corpus hostwl.0007.host-[::1]:9091: an IPv6 address with a port: 200.
    a31_host_ipv6_with_port_is_allowed, "[::1]:9091"
}
g4_host_ok! {
    /// A32, GRPC corpus hostwl.0008.host-rd-allowed.example: a whitelisted name: 200.
    a32_host_whitelisted_name_is_allowed, "rd-allowed.example"
}
g4_host_421! {
    /// A33, GRPC corpus hostwl.0009.host-RD-ALLOWED.example: the whitelist match is case-sensitive: 421.
    a33_host_whitelisted_name_in_upper_case_is_421, "RD-ALLOWED.example"
}
g4_host_ok! {
    /// A34, GRPC corpus hostwl.0010.host-sub.rd-allowed.example: matched by the wildcard entry: 200.
    a34_host_wildcard_subdomain_is_allowed, "sub.rd-allowed.example"
}
g4_host_ok! {
    /// A35, GRPC corpus hostwl.0011.host-.rd-allowed.example: a leading dot matches `*.rd-allowed.example`: 200.
    a35_host_wildcard_with_leading_dot_is_allowed, ".rd-allowed.example"
}
g4_host_421! {
    /// A36, GRPC corpus hostwl.0012.host-evil.example: a name not on the whitelist: 421.
    a36_host_unlisted_name_is_421, "evil.example"
}
g4_host_421! {
    /// A37, GRPC corpus hostwl.0013.host-evil.example:9091: an unlisted name with a port: 421.
    a37_host_unlisted_name_with_port_is_421, "evil.example:9091"
}
g4_host_421! {
    /// A38, GRPC corpus hostwl.0014.host-empty: an empty Host header: 421.
    a38_host_empty_is_421, ""
}
g4_host_421! {
    /// A39, GRPC corpus hostwl.0015.host-rd-allowed.example.: the whitelisted name with a trailing dot: 421.
    a39_host_whitelisted_name_with_trailing_dot_is_421, "rd-allowed.example."
}
g4_host_ok! {
    /// A40, GRPC corpus hostwl.0016.host-rd-allowed.example:80: a whitelisted name with a port: 200.
    a40_host_whitelisted_name_with_port_is_allowed, "rd-allowed.example:80"
}

/// A41, GRPC corpus hostwl.0017.no-host-header: an HTTP/1.1 request without a Host header: 421.
#[test]
fn a41_host_missing_is_421() {
    let g = g4_start(g4_hostwl_settings, false);
    let sid = g.s.session_id();
    let mut raw = format!(
        "POST /transmission/rpc HTTP/1.1\r\nConnection: close\r\nX-Transmission-Session-Id: {sid}\r\nContent-Length: {}\r\n\r\n",
        G4_BODY.len()
    )
    .into_bytes();
    raw.extend_from_slice(G4_BODY);
    let r = one_response(&roundtrip(g.s.port, &raw));
    g4_page(&r, 421, G4_421, false);
}

/// A42, GRPC corpus hostwl.0018.web-host-evil: the web path is served for an unlisted Host (the web path is dealt with before the host check).
#[test]
fn a42_host_unlisted_does_not_block_the_web_path() {
    let g = g4_start(g4_hostwl_settings, true);
    let r = g4_web(g.s.port, &[("Host", "evil.example")]);
    g4_ok_web(&r);
}

/// A43, GRPC corpus hostwl.0019.session_set-noop: a `session_set` with no params from an unlisted Host: 421 (nothing is executed).
#[test]
fn a43_host_unlisted_session_set_is_421() {
    let g = g4_start(g4_hostwl_settings, false);
    let body = br#"{"jsonrpc":"2.0","method":"session_set","params":{},"id":101}"#;
    let r = one_response(&roundtrip(
        g.s.port,
        &http11(
            "POST",
            "/transmission/rpc",
            &[("Host", "evil.example")],
            body,
        ),
    ));
    g4_page(&r, 421, G4_421, false);
}

// ---------------------------------------------------------------------------------------------------------------------
// A44-A51: added
// ---------------------------------------------------------------------------------------------------------------------

/// A44, rpc_server.rs:1847: OPTIONS without credentials on a session that needs them is 200 (checked before the authentication).
#[test]
fn a44_options_without_credentials_is_200_before_auth() {
    let g = g4_start(g4_auth_settings, false);
    let r = one_response(&roundtrip(
        g.s.port,
        &http11("OPTIONS", "/transmission/rpc", &[], b""),
    ));
    g4_page(&r, 200, "<h1>200: OK</h1>", false);
}

/// A45, rpc_server.rs:1881: a success before the threshold resets the failure count (threshold 3).
#[test]
fn a45_success_resets_the_failure_count() {
    let g = g4_start(g4_auth_settings, false);
    let sid = g4_sid_auth(g.s.port);
    for k in 0..2 {
        g4_wrong_try(g.s.port, &sid, k);
    }
    let r = g4_post(
        g.s.port,
        &[
            ("Authorization", G4_GOOD),
            ("X-Transmission-Session-Id", &sid),
        ],
    );
    g4_ok_json(&r);
    // the count is 0 again: three more failures are 401, the fourth is 403 (without the reset the second would be 403)
    for k in 0..4 {
        g4_wrong_try(g.s.port, &sid, k);
    }
}

/// A46, rpc_server.rs:1817, 1867: with anti-brute-force off there is never a 403, always 401, and good credentials still work.
#[test]
fn a46_anti_brute_force_off_never_gives_403() {
    let g = g4_start(
        |m| {
            g4_auth_settings(m);
            m.insert_or_assign(TR_KEY_anti_brute_force_enabled, false);
        },
        false,
    );
    let sid = g4_sid_auth(g.s.port);
    for i in 0..10 {
        let wrong = format!("Basic {}", g4_b64(format!("alice:wrong{i}").as_bytes()));
        let r = g4_post(
            g.s.port,
            &[
                ("Authorization", &wrong),
                ("X-Transmission-Session-Id", &sid),
            ],
        );
        g4_page(&r, 401, G4_401, true);
    }
    let r = g4_post(
        g.s.port,
        &[
            ("Authorization", G4_GOOD),
            ("X-Transmission-Session-Id", &sid),
        ],
    );
    g4_ok_json(&r);
}

/// Standard base64 with padding.
fn g4_b64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let n = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            T[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            T[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

/// A47, rpc_server.rs:1612: the whitelist is matched as a wildcard: `127.0.0.*` lets loopback in, `10.*` keeps it out.
#[test]
fn a47_ip_whitelist_wildcard() {
    {
        let g = g4_start(
            |m| {
                m.insert_or_assign(TR_KEY_rpc_whitelist_enabled, true);
                m.insert_or_assign(TR_KEY_rpc_whitelist, b"127.0.0.*".to_vec());
            },
            false,
        );
        // session_id() asserts the 409 a permitted peer gets
        let _ = g.s.session_id();
    }
    let g = g4_start(
        |m| {
            m.insert_or_assign(TR_KEY_rpc_whitelist_enabled, true);
            m.insert_or_assign(TR_KEY_rpc_whitelist, b"10.*".to_vec());
        },
        false,
    );
    let r = g4_post(g.s.port, &[]);
    g4_page(&r, 403, G4_403, false);
}

/// Connects to `[::ffff:127.0.0.1]:port` (an IPv6 socket to the IPv4-mapped loopback), retrying for 5 s; None when it
/// never connects (no IPv6, or an IPv6-only listener).
fn g4_connect_mapped(port: u16) -> Option<std::net::TcpStream> {
    for _ in 0..100 {
        if let Ok(s) = std::net::TcpStream::connect(("::ffff:127.0.0.1", port)) {
            s.set_read_timeout(Some(std::time::Duration::from_secs(10)))
                .unwrap();
            return Some(s);
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    None
}

/// Sends `raw` on a stream and reads to EOF.
fn g4_exchange(mut s: std::net::TcpStream, raw: &[u8]) -> Vec<u8> {
    use std::io::Read;
    s.write_all(raw).unwrap();
    let mut out = Vec::new();
    let _ = s.read_to_end(&mut out);
    out
}

/// A48, rpc_server.rs:1599-1603: a peer seen as the IPv4-mapped `::ffff:127.0.0.1` (listener on `::`) matches the IPv4
/// whitelist entry `127.0.0.1`; with another entry it is refused. Skipped without IPv6.
#[test]
fn a48_ip_whitelist_matches_ipv4_mapped_peer() {
    if std::net::TcpListener::bind("[::1]:0").is_err() {
        eprintln!("a48: no IPv6 on this host, skipped");
        return;
    }
    let req = http11("GET", "/transmission/rpc", &[], b"");
    {
        let g = g4_start(
            |m| {
                m.insert_or_assign(TR_KEY_rpc_bind_address, b"::".to_vec());
                m.insert_or_assign(TR_KEY_rpc_whitelist_enabled, true);
                m.insert_or_assign(TR_KEY_rpc_whitelist, b"127.0.0.1".to_vec());
            },
            false,
        );
        let Some(s) = g4_connect_mapped(g.s.port) else {
            eprintln!("a48: no IPv4-mapped connection to a listener on `::`, skipped");
            return;
        };
        let r = one_response(&g4_exchange(s, &req));
        // 409: past the whitelist, the handshake asks for a session id
        assert_eq!(r.status, 409, "{r:?}");
    }
    let g = g4_start(
        |m| {
            m.insert_or_assign(TR_KEY_rpc_bind_address, b"::".to_vec());
            m.insert_or_assign(TR_KEY_rpc_whitelist_enabled, true);
            m.insert_or_assign(TR_KEY_rpc_whitelist, b"10.0.0.1".to_vec());
        },
        false,
    );
    let s = g4_connect_mapped(g.s.port).expect("the first session accepted the same connection");
    let r = one_response(&g4_exchange(s, &req));
    g4_page(&r, 403, G4_403, false);
}

/// A49, rpc_server.rs:1639: with the host whitelist on and a password on, any Host is accepted.
#[test]
fn a49_host_whitelist_is_off_when_password_is_on() {
    let g = g4_start(
        |m| {
            g4_auth_settings(m);
            g4_hostwl_settings(m);
        },
        false,
    );
    let sid = g4_sid_auth(g.s.port);
    let r = g4_post(
        g.s.port,
        &[
            ("Host", "evil.example"),
            ("Authorization", G4_GOOD),
            ("X-Transmission-Session-Id", &sid),
        ],
    );
    g4_ok_json(&r);
}

/// A50, virtual_host (host lookup), rpc_server.rs:1653: absolute-form target `http://evil.example/transmission/rpc` with
/// `Host: localhost`. The status is the one the code path gives on the evhttp build: the raw request target does not
/// start with the rpc url, so the location is empty and the server answers the 301 to `/transmission/web/` before it
/// reaches the host check (rpc_server.rs:1887-1890). Neither the 421 nor the 409 is sent.
// NOTE for the integration run: derived from reading rpc_server.rs and http.c (not run here); the value seen on the
// evhttp build is the one this test must assert.
#[test]
fn a50_absolute_form_target_is_redirected_before_the_host_check() {
    let g = g4_start(g4_hostwl_settings, false);
    let sid = g.s.session_id();
    let r = one_response(&roundtrip(
        g.s.port,
        &http11(
            "POST",
            "http://evil.example/transmission/rpc",
            &[("Host", "localhost"), ("X-Transmission-Session-Id", &sid)],
            G4_BODY,
        ),
    ));
    assert_eq!(r.status, 301, "{r:?}");
    assert_eq!(r.header("Location"), Some("/transmission/web/"), "{r:?}");
    // Phase 1 correction: the 301 of the redirect does not carry `Connection: close` (the connection stays persistent),
    // unlike the error pages, so the standard-header check is done here without that one assertion.
    assert_eq!(r.header("Server"), Some("Transmission"), "{r:?}");
    assert_eq!(r.header("X-Frame-Options"), Some("SAMEORIGIN"), "{r:?}");
    assert_eq!(
        r.header("Content-Security-Policy"),
        Some("frame-ancestors 'self'"),
        "{r:?}"
    );
    assert_ne!(r.header("Connection"), Some("close"), "{r:?}");
}

/// A51, rpc_server.rs:1830-1857: the IP-whitelist refusal comes before the authentication check: 403 with no `WWW-Authenticate`.
#[test]
fn a51_ip_whitelist_refusal_comes_before_auth() {
    let g = g4_start(
        |m| {
            g4_auth_settings(m);
            g4_ipwl_settings(m);
        },
        false,
    );
    let r = g4_post(g.s.port, &[]);
    g4_page(&r, 403, G4_403, false);
}
