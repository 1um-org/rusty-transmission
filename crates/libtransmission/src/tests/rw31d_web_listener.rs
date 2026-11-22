// RW-31d (D-697, test-first) group G5: W01-W22 of docs/audit/batches/C90/RW-31d-test-inventory.md.
// Not translated line by line; no line format, no ledger row. Scope: web client files (GW smoke-webui.sh, corpus http.0019-0023 and 0047), the listener (unix socket, IPv6, bind
// retry, socket mode, unlink), and the D-19041 flush-before-free test (session-close reply is never lost).
//
// Black-box only: real sockets against a session's RPC server (helpers in rw31d_common.rs), no evhttp/evbuffer/
// EvRequest/rpc_server.rs internal names. Phase 1: each test passes on the evhttp build. Phase 2: the new responder passes
// them unmodified. Tests may be added, never removed; a changed line of a test is listed with its reason in the unit record.
// Each test names its inventory id and its source (regress_http.c test, corpus id, rpc_server.rs line) in a comment.
use super::rw31d_common::*;
use super::test_fixtures::Sandbox;
use super::utils_test::EnvGuard;
use crate::quark::*;
use crate::session::*;
use crate::torrent::tr_torrent;
use crate::transmission::*;
use crate::variant::*;
use crate::*;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::time::{Duration, Instant};

// ---------------------------------------------------------------------------------------------------------------------
// local helpers (all prefixed g5_)

const G5_INDEX: &[u8] = b"<!doctype html>\n<html><head><title>g5 fixture</title></head><body>index\xc3\xa9</body></html>\n";

/// A session whose web client directory is a fixture directory; the session is closed before the directory is removed.
struct G5Web {
    rs: RpcSession,
    web: Sandbox,
}

impl G5Web {
    fn dir(&self) -> String {
        String::from_utf8(self.web.path().clone()).unwrap()
    }
    fn port(&self) -> u16 {
        self.rs.port
    }
}

/// The fixture files: index.html, one file per mime suffix, an unknown suffix, no suffix, and a compressible script.
fn g5_fixture_files() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("index.html", G5_INDEX.to_vec()),
        ("t.css", b"body { color: #123456; }\n".to_vec()),
        (
            "t.gif",
            b"GIF89a\x01\x00\x01\x00\x00\xff\x00,\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x00;"
                .to_vec(),
        ),
        ("t.html", b"<p>t.html</p>\n".to_vec()),
        (
            "t.ico",
            b"\x00\x00\x01\x00\x01\x00\x10\x10\xff\x00\x01\x00".to_vec(),
        ),
        ("t.js", b"var t = 1;\n".to_vec()),
        (
            "t.png",
            b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR\x00\xff".to_vec(),
        ),
        (
            "t.svg",
            b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>\n".to_vec(),
        ),
        ("t.txt", b"plain text\n".to_vec()),
        ("noext", b"\x01\x02\x03 no suffix".to_vec()),
        (
            "big.js",
            "var compressible = 'aaaaaaaaaaaaaaaaaaaaaaaa';\n"
                .repeat(400)
                .into_bytes(),
        ),
    ]
}

/// Starts a session with the fixture web directory (`CLUTCH_HOME` is read once, in tr_rpc_server::new_unstarted).
fn g5_start_web(configure: impl FnOnce(&mut tr_variant__Map)) -> G5Web {
    let web = Sandbox::new();
    let dir = String::from_utf8(web.path().clone()).unwrap();
    for (name, bytes) in g5_fixture_files() {
        std::fs::write(format!("{dir}/{name}"), bytes).unwrap();
    }
    let rs = {
        let _env = EnvGuard::set("CLUTCH_HOME", &dir);
        RpcSession::start(configure)
    };
    G5Web { rs, web }
}

/// GET `target` on a fresh connection.
fn g5_get(port: u16, target: &str, headers: &[(&str, &str)]) -> Response {
    one_response(&roundtrip(port, &http11("GET", target, headers, b"")))
}

fn g5_session_get_body() -> &'static [u8] {
    br#"{"method":"session-get"}"#
}

/// A short scratch directory (a unix socket path is limited to about 104-108 bytes); removed on drop.
struct G5Dir(std::path::PathBuf);

impl G5Dir {
    fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!("g5-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        Self(p)
    }
    fn file(&self, name: &str) -> String {
        format!("{}/{name}", self.0.display())
    }
}

impl Drop for G5Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Connects to a unix socket, retrying for up to 5 s while the listener comes up; read timeout 10 s.
fn g5_unix_connect(path: &str) -> UnixStream {
    for _ in 0..100 {
        if let Ok(s) = UnixStream::connect(path) {
            s.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
            return s;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("the RPC unix socket {path} never came up");
}

fn g5_unix_roundtrip(path: &str, raw: &[u8]) -> Vec<u8> {
    let mut s = g5_unix_connect(path);
    s.write_all(raw).unwrap();
    let mut out = Vec::new();
    let _ = s.read_to_end(&mut out);
    out
}

/// 409 then 200 over the unix socket with the given Host header.
fn g5_unix_handshake(path: &str, host: &str) {
    let r = one_response(&g5_unix_roundtrip(
        path,
        &http11("GET", "/transmission/rpc", &[("Host", host)], b""),
    ));
    assert_eq!(r.status, 409, "{r:?}");
    let id = r
        .header("X-Transmission-Session-Id")
        .expect("409 without X-Transmission-Session-Id")
        .to_string();
    let r = one_response(&g5_unix_roundtrip(
        path,
        &http11(
            "POST",
            "/transmission/rpc",
            &[("Host", host), ("X-Transmission-Session-Id", &id)],
            g5_session_get_body(),
        ),
    ));
    assert_eq!(r.status, 200, "{r:?}");
    assert!(r.body_str().contains("\"result\":\"success\""), "{r:?}");
}

/// A session listening on `unix:<path>`.
fn g5_start_unix(path: &str, configure: impl FnOnce(&mut tr_variant__Map)) -> RpcSession {
    let address = format!("unix:{path}").into_bytes();
    RpcSession::start(|m| {
        m.insert_or_assign(TR_KEY_rpc_bind_address, address);
        configure(m);
    })
}

/// Polls `cond` for up to `secs` seconds.
fn g5_wait(secs: u64, mut cond: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(secs);
    loop {
        if cond() {
            return true;
        }
        if Instant::now() >= end {
            return false;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn g5_set_rpc_enabled(rs: &RpcSession, on: bool) {
    // SAFETY: the session is live (RpcSession closes it only on drop/close)
    unsafe { tr_sessionSetRPCEnabled(rs.session, on) };
}

fn g5_have_ipv6_loopback() -> bool {
    if TcpListener::bind("[::1]:0").is_err() {
        return false;
    }
    // Phase 1 correction: libevent binds with AI_ADDRCONFIG (http.c make_addrinfo), and glibc then refuses "::1"
    // ("getaddrinfo: address family for nodename not supported") unless a non-loopback IPv6 address is configured. In
    // the Linux dev container there is only `lo`, so the old server cannot bind [::1] there: skip, as without IPv6.
    match std::fs::read_to_string("/proc/net/if_inet6") {
        Ok(t) => t
            .lines()
            .any(|l| !l.starts_with("00000000000000000000000000000001")),
        Err(_) => true,
    }
}

/// RFC 1123 date: `Mon, 16 Nov 2026 17:08:19 GMT`.
fn g5_is_rfc1123(s: &str) -> bool {
    const DAYS: [&str; 7] = ["Mon,", "Tue,", "Wed,", "Thu,", "Fri,", "Sat,", "Sun,"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let p: Vec<&str> = s.split(' ').collect();
    if p.len() != 6 || !DAYS.contains(&p[0]) || !MONTHS.contains(&p[2]) || p[5] != "GMT" {
        return false;
    }
    let digits = |t: &str, n: usize| t.len() == n && t.bytes().all(|b| b.is_ascii_digit());
    let t: Vec<&str> = p[4].split(':').collect();
    digits(p[1], 2) && digits(p[3], 4) && t.len() == 3 && t.iter().all(|x| digits(x, 2))
}

// ---------------------------------------------------------------------------------------------------------------------
// web client files

/// W01 (corpus http.0019 `get-web-slash`; GW smoke-webui.sh index check): `GET /transmission/web/` serves index.html,
/// 200, `Content-Type: text/html`, the file's bytes.
#[test]
fn w01_web_slash_serves_index_html() {
    let w = g5_start_web(|_| {});
    let r = g5_get(w.port(), "/transmission/web/", &[]);
    assert_eq!(r.status, 200, "{r:?}");
    assert_eq!(r.header("Content-Type"), Some("text/html"), "{r:?}");
    assert_eq!(r.body, G5_INDEX);
}

/// W02 (corpus http.0020 `get-web-index`): `GET /transmission/web/index.html` is the same as W01.
#[test]
fn w02_web_index_html_by_name() {
    let w = g5_start_web(|_| {});
    let r = g5_get(w.port(), "/transmission/web/index.html", &[]);
    assert_eq!(r.status, 200, "{r:?}");
    assert_eq!(r.header("Content-Type"), Some("text/html"), "{r:?}");
    assert_eq!(r.body, G5_INDEX);
}

/// W03 (corpus http.0021 `get-web-dotdot`; rpc_server.rs handle_web_client `..` check): `/transmission/web/../rpc` is a
/// 404 whose body is exactly `<h1>404: Not Found</h1>` (no file name: the traversal is refused before any file is read).
#[test]
fn w03_web_dotdot_is_404_without_file_name() {
    let w = g5_start_web(|_| {});
    let r = g5_get(w.port(), "/transmission/web/../rpc", &[]);
    assert_eq!(r.status, 404, "{r:?}");
    assert_eq!(r.body_str(), "<h1>404: Not Found</h1>", "{r:?}");
}

/// W04 (corpus http.0022 `get-web-traversal-encoded`): a percent-encoded traversal is not decoded; it is looked up as a
/// literal name under the web directory, is missing, and the 404 names it.
#[test]
fn w04_web_encoded_traversal_is_not_decoded() {
    let w = g5_start_web(|_| {});
    let r = g5_get(w.port(), "/transmission/web/%2e%2e/%2e%2e/etc/passwd", &[]);
    assert_eq!(r.status, 404, "{r:?}");
    let expected = format!(
        "<h1>404: Not Found</h1>{}/%2e%2e/%2e%2e/etc/passwd (No such file or directory)",
        w.dir()
    );
    assert_eq!(r.body_str(), expected, "{r:?}");
}

/// W05 (corpus http.0023 `get-web-nonexistent`; rpc_server.rs serve_file read failure): a missing file is a 404 whose
/// body starts `<h1>404: Not Found</h1>` and names the file and the error.
#[test]
fn w05_web_nonexistent_file_is_404_naming_the_file() {
    let w = g5_start_web(|_| {});
    let r = g5_get(w.port(), "/transmission/web/nonexistent.js", &[]);
    assert_eq!(r.status, 404, "{r:?}");
    let expected = format!(
        "<h1>404: Not Found</h1>{}/nonexistent.js (No such file or directory)",
        w.dir()
    );
    assert_eq!(r.body_str(), expected, "{r:?}");
}

/// W06 (corpus http.0047 `get-web-query`; rpc_server.rs handle_web_client query strip): `/transmission/web/?x=1` serves
/// index.html.
#[test]
fn w06_web_query_string_is_ignored() {
    let w = g5_start_web(|_| {});
    let r = g5_get(w.port(), "/transmission/web/?x=1", &[]);
    assert_eq!(r.status, 200, "{r:?}");
    assert_eq!(r.header("Content-Type"), Some("text/html"), "{r:?}");
    assert_eq!(r.body, G5_INDEX);
}

/// W07 (GW smoke-webui.sh asset loop; rpc_server.rs mimetype_guess): the content type per suffix (.css .gif .html .ico
/// .js .png .svg, anything else application/octet-stream) and the bytes of every served file.
#[test]
fn w07_web_mime_type_per_suffix_and_bytes() {
    let w = g5_start_web(|_| {});
    let expected = [
        ("t.css", "text/css"),
        ("t.gif", "image/gif"),
        ("t.html", "text/html"),
        ("t.ico", "image/vnd.microsoft.icon"),
        ("t.js", "application/javascript"),
        ("t.png", "image/png"),
        ("t.svg", "image/svg+xml"),
        ("t.txt", "application/octet-stream"),
        ("noext", "application/octet-stream"),
    ];
    let files = g5_fixture_files();
    for (name, mime) in expected {
        let r = g5_get(w.port(), &format!("/transmission/web/{name}"), &[]);
        assert_eq!(r.status, 200, "{name}: {r:?}");
        assert_eq!(r.header("Content-Type"), Some(mime), "{name}: {r:?}");
        let bytes = &files.iter().find(|(n, _)| *n == name).unwrap().1;
        assert_eq!(&r.body, bytes, "{name}: body differs");
    }
}

/// W08 (regress_http.c `http_bad_headers_test`; rpc_server.rs add_time_header): a served file has exactly one `Date`
/// header in RFC 1123 form (the server's own; the handler's value with `%n` is rejected) and no `Expires` header.
#[test]
fn w08_web_file_has_one_rfc1123_date_and_no_expires() {
    let w = g5_start_web(|_| {});
    let r = g5_get(w.port(), "/transmission/web/t.css", &[]);
    assert_eq!(r.status, 200, "{r:?}");
    assert_eq!(r.header_count("Date"), 1, "{r:?}");
    let date = r.header("Date").unwrap();
    assert!(g5_is_rfc1123(date), "Date is not RFC 1123: {date:?}");
    assert_eq!(r.header_count("Expires"), 0, "{r:?}");
}

/// W09 (rpc_server.rs make_response gzip): a compressible file requested with `Accept-Encoding: gzip` is sent gzipped
/// with `Content-Encoding: gzip` and gunzips to the file; without the request header it is sent as is.
#[test]
fn w09_web_file_is_gzipped_on_request() {
    let w = g5_start_web(|_| {});
    let original = g5_fixture_files()
        .into_iter()
        .find(|(n, _)| *n == "big.js")
        .unwrap()
        .1;

    let r = g5_get(
        w.port(),
        "/transmission/web/big.js",
        &[("Accept-Encoding", "gzip")],
    );
    assert_eq!(r.status, 200, "{:?}", r.headers);
    assert_eq!(
        r.header("Content-Encoding"),
        Some("gzip"),
        "{:?}",
        r.headers
    );
    assert_eq!(
        r.header("Content-Type"),
        Some("application/javascript"),
        "{:?}",
        r.headers
    );
    assert!(r.body.len() < original.len(), "gzip body is not shorter");
    let mut plain = Vec::new();
    flate2::read::GzDecoder::new(&r.body[..])
        .read_to_end(&mut plain)
        .expect("the body is not valid gzip");
    assert_eq!(plain, original);

    let r = g5_get(w.port(), "/transmission/web/big.js", &[]);
    assert_eq!(r.status, 200, "{:?}", r.headers);
    assert_eq!(r.header("Content-Encoding"), None, "{:?}", r.headers);
    assert_eq!(r.body, original);
}

/// W10 (rpc_server.rs serve_file, lines 1363-1369; unit entry 405 list): a POST to a web file is a 405 with
/// `Allow: GET`.
#[test]
fn w10_post_to_web_file_is_405_with_allow_get() {
    let w = g5_start_web(|_| {});
    let id = w.rs.session_id();
    let raw = http11(
        "POST",
        "/transmission/web/index.html",
        &[("X-Transmission-Session-Id", &id)],
        b"x=1",
    );
    let r = one_response(&roundtrip(w.port(), &raw));
    assert_eq!(r.status, 405, "{r:?}");
    assert_eq!(r.header("Allow"), Some("GET"), "{r:?}");
}

/// W11 (rpc_server.rs handle_web_client empty web dir, lines 1411-1423): with no web directory found (CLUTCH_HOME and
/// TRANSMISSION_WEB_HOME unset, the XDG data dirs pointed into the sandbox) the web URL is a 404 saying the web interface
/// files were not found. Skipped when a system web directory exists.
#[test]
fn w11_no_web_dir_is_404_with_explanation() {
    for system in [
        "/usr/local/share/transmission/public_html/index.html",
        "/usr/share/transmission/public_html/index.html",
    ] {
        if std::path::Path::new(system).exists() {
            eprintln!("w11: skipped, a system web directory exists ({system})");
            return;
        }
    }
    let empty = Sandbox::new();
    let empty_dir = String::from_utf8(empty.path().clone()).unwrap();
    let rs = {
        let _a = EnvGuard::unset("CLUTCH_HOME");
        let _b = EnvGuard::unset("TRANSMISSION_WEB_HOME");
        let _c = EnvGuard::set("XDG_DATA_HOME", &empty_dir);
        let _d = EnvGuard::set("XDG_DATA_DIRS", &empty_dir);
        let _e = EnvGuard::set("HOME", &empty_dir);
        RpcSession::start(|_| {})
    };
    let r = g5_get(rs.port, "/transmission/web/", &[]);
    assert_eq!(r.status, 404, "{r:?}");
    let body = r.body_str();
    assert!(body.starts_with("<h1>404: Not Found</h1>"), "{body}");
    assert!(body.contains("web interface files!"), "{body}");
    assert!(body.contains("TRANSMISSION_WEB_HOME"), "{body}");
}

// ---------------------------------------------------------------------------------------------------------------------
// unix socket listener

/// W12 (rpc_server.rs bindUnixSocket, line 2003; unit entry): with `rpc-bind-address` `unix:<path>` the server answers
/// over a `UnixStream`: 409 with a session id, then 200 with it.
#[test]
fn w12_unix_socket_serves_409_then_200() {
    let d = G5Dir::new("w12");
    let path = d.file("rpc.sock");
    let _rs = g5_start_unix(&path, |_| {});
    g5_unix_handshake(&path, "localhost");
}

/// W13 (rpc_server.rs bindUnixSocket chmod, line 2059): the socket file has the mode set by `rpc-socket-mode` (0700, not
/// the 0750 default, so a mode that was never applied is caught).
#[test]
fn w13_unix_socket_file_mode_follows_setting() {
    let d = G5Dir::new("w13");
    let path = d.file("rpc.sock");
    let _rs = g5_start_unix(&path, |m| {
        m.insert_or_assign(TR_KEY_rpc_socket_mode, b"0700".to_vec());
    });
    let _ = g5_unix_connect(&path);
    let meta = std::fs::metadata(&path).unwrap();
    assert!(meta.file_type().is_socket(), "{path} is not a socket");
    assert_eq!(meta.permissions().mode() & 0o777, 0o700);
}

/// W14 (load, `is_unix`: rpc_server.rs lines 2663-2666): on a unix socket the IP whitelist and the host whitelist are
/// off even when set: a request with a Host that is on no list is served (409, then 200), not refused 403/421.
#[test]
fn w14_unix_socket_ignores_the_whitelists() {
    let d = G5Dir::new("w14");
    let path = d.file("rpc.sock");
    let _rs = g5_start_unix(&path, |m| {
        m.insert_or_assign(TR_KEY_rpc_whitelist_enabled, true);
        m.insert_or_assign(TR_KEY_rpc_whitelist, b"10.9.9.9".to_vec());
        m.insert_or_assign(TR_KEY_rpc_host_whitelist_enabled, true);
        m.insert_or_assign(TR_KEY_rpc_host_whitelist, b"only.this.example".to_vec());
    });
    g5_unix_handshake(&path, "evil.example");
}

/// W15 (rpc_server.rs stop_server unlink, lines 2339-2348): the socket file is removed when RPC is disabled (and bound
/// again when it is re-enabled) and when the session closes.
#[test]
fn w15_unix_socket_file_removed_on_disable_and_on_close() {
    let d = G5Dir::new("w15");
    let path = d.file("rpc.sock");
    let rs = g5_start_unix(&path, |_| {});
    let _ = g5_unix_connect(&path);
    assert!(std::path::Path::new(&path).exists());

    g5_set_rpc_enabled(&rs, false);
    assert!(
        g5_wait(10, || !std::path::Path::new(&path).exists()),
        "the socket file stayed after RPC was disabled"
    );

    g5_set_rpc_enabled(&rs, true);
    let _ = g5_unix_connect(&path);
    assert!(std::path::Path::new(&path).exists());

    rs.close();
    assert!(
        g5_wait(10, || !std::path::Path::new(&path).exists()),
        "the socket file stayed after the session closed"
    );
}

/// W16 (rpc_server.rs bindUnixSocket `unlink` before bind, line 2035): a stale file at the socket path (a left-over
/// socket from a dead process, then a plain file) is replaced and the bind succeeds.
#[test]
fn w16_stale_file_at_socket_path_is_replaced() {
    let d = G5Dir::new("w16");

    // a socket file left behind by a listener that is gone (std does not unlink on drop)
    let stale_sock = d.file("stale.sock");
    drop(UnixListener::bind(&stale_sock).unwrap());
    assert!(std::fs::symlink_metadata(&stale_sock)
        .unwrap()
        .file_type()
        .is_socket());
    let rs = g5_start_unix(&stale_sock, |_| {});
    g5_unix_handshake(&stale_sock, "localhost");
    drop(rs);

    // a plain file
    let stale_file = d.file("plain.sock");
    std::fs::write(&stale_file, b"not a socket").unwrap();
    let _rs = g5_start_unix(&stale_file, |_| {});
    g5_unix_handshake(&stale_file, "localhost");
    assert!(std::fs::symlink_metadata(&stale_file)
        .unwrap()
        .file_type()
        .is_socket());
}

/// W17 (rpc_server.rs bindUnixSocket over-long path, line 2023; black-box twin of the in-file test
/// `bind_unix_socket_rejects_an_over_long_path`): a socket path longer than sun_path is never bound: nothing is
/// connectable at the full path, and no file is created at the path it would be truncated to.
#[test]
fn w17_over_long_unix_path_is_never_bound_or_truncated() {
    let d = G5Dir::new("w17");
    let full = d.file(&"a".repeat(200));
    let sun_path_len =
        std::mem::size_of::<libc::sockaddr_un>() - std::mem::size_of::<libc::sa_family_t>();
    let truncated = full[..sun_path_len - 1].to_string();
    let rs = g5_start_unix(&full, |_| {});
    // give the server time to start (or to fail to)
    let _ = g5_wait(2, || false);
    assert!(
        !std::path::Path::new(&truncated).exists(),
        "a file was created at the truncated path {truncated}"
    );
    assert!(
        std::fs::symlink_metadata(&full).is_err(),
        "a file exists at the over-long path"
    );
    assert!(
        UnixStream::connect(&truncated).is_err(),
        "a listener at the truncated path"
    );
    assert!(
        UnixStream::connect(&full).is_err(),
        "a listener at the over-long path"
    );
    drop(rs);
    assert!(
        !std::path::Path::new(&truncated).exists(),
        "a file exists at the truncated path after close"
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// TCP listener

/// W18 (rpc_server.rs start_server bind, line 2177): `rpc-bind-address` `::1` serves on [::1] (409, then 200) and not on
/// 127.0.0.1. Skipped (printed) without an IPv6 loopback.
#[test]
fn w18_ipv6_loopback_bind_address() {
    if !g5_have_ipv6_loopback() {
        eprintln!("w18: skipped, this host has no IPv6 loopback");
        return;
    }
    let rs = RpcSession::start(|m| {
        m.insert_or_assign(TR_KEY_rpc_bind_address, b"::1".to_vec());
    });
    let connect6 = || -> TcpStream {
        for _ in 0..100 {
            if let Ok(s) = TcpStream::connect(("::1", rs.port)) {
                s.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
                return s;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        panic!("the RPC listener on [::1]:{} never came up", rs.port);
    };
    let roundtrip6 = |raw: &[u8]| -> Vec<u8> {
        let mut s = connect6();
        s.write_all(raw).unwrap();
        let mut out = Vec::new();
        let _ = s.read_to_end(&mut out);
        out
    };
    let r = one_response(&roundtrip6(&http11("GET", "/transmission/rpc", &[], b"")));
    assert_eq!(r.status, 409, "{r:?}");
    let id = r
        .header("X-Transmission-Session-Id")
        .expect("session id header")
        .to_string();
    let raw = http11(
        "POST",
        "/transmission/rpc",
        &[("X-Transmission-Session-Id", &id)],
        g5_session_get_body(),
    );
    let r = one_response(&roundtrip6(&raw));
    assert_eq!(r.status, 200, "{r:?}");
    assert!(r.body_str().contains("\"result\":\"success\""), "{r:?}");
    assert!(
        TcpStream::connect(("127.0.0.1", rs.port)).is_err(),
        "a listener on 127.0.0.1 although the bind address is ::1"
    );
}

/// W19 (rpc_server.rs start_server failure, lines 2241-2253): when the port is busy at start the server retries (first
/// retry after 5 s) and listens once the port is free.
#[test]
fn w19_busy_port_is_retried_until_free() {
    let port = free_port();
    let blocker = TcpListener::bind(("0.0.0.0", port)).unwrap();
    let rs = RpcSession::start(|m| {
        m.insert_or_assign(TR_KEY_rpc_port, port as i64);
    });
    std::thread::sleep(Duration::from_millis(500));
    drop(blocker);
    let up = g5_wait(30, || TcpStream::connect(("127.0.0.1", port)).is_ok());
    assert!(
        up,
        "the server did not listen on port {port} after it was freed"
    );
    let r = one_response(&roundtrip(
        port,
        &http11("OPTIONS", "/transmission/rpc", &[], b""),
    ));
    assert_eq!(r.status, 200, "{r:?}");
    drop(rs);
}

/// W20 (stop_server; value as seen on the evhttp build, ruling R5: evhttp_free closes its connections): RPC disabled
/// while a keep-alive connection is open: the open connection is closed by the server (end of stream or reset, no
/// further data, no hang) and the port refuses connections.
#[test]
fn w20_disabling_rpc_closes_keep_alive_connections_and_the_port() {
    let rs = RpcSession::start(|_| {});
    let mut s = connect(rs.port);
    s.write_all(&http11(
        "OPTIONS",
        "/transmission/rpc",
        &[("Connection", "keep-alive")],
        b"",
    ))
    .unwrap();
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        let n = s
            .read(&mut chunk)
            .expect("no reply to the keep-alive request");
        assert!(n > 0, "the server closed the connection before replying");
        buf.extend_from_slice(&chunk[..n]);
        if let Some((r, _)) = parse_response(&buf, false) {
            assert_eq!(r.status, 200, "{r:?}");
            break;
        }
    }

    g5_set_rpc_enabled(&rs, false);

    match s.read(&mut chunk) {
        Ok(0) => {}
        Ok(n) => panic!("{n} unexpected bytes on the connection after RPC was disabled"),
        Err(e) => assert!(
            !matches!(
                e.kind(),
                std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
            ),
            "the keep-alive connection stayed open after RPC was disabled: {e}"
        ),
    }
    assert!(
        g5_wait(10, || TcpStream::connect(("127.0.0.1", rs.port)).is_err()),
        "the port still accepts connections after RPC was disabled"
    );
}

/// W21 (GW scripts/smoke-webui.sh lines 42-62): index bytes at `/transmission/web/`, `/transmission/web` is a 301 to
/// `/transmission/web/`, POST rpc without a session id is a 409 carrying the id header, with the id the call succeeds.
#[test]
fn w21_gw_smoke_sequence() {
    let w = g5_start_web(|_| {});
    let port = w.port();

    let r = g5_get(port, "/transmission/web/", &[]);
    assert_eq!(r.status, 200, "{r:?}");
    assert_eq!(r.body, G5_INDEX);

    let r = g5_get(port, "/transmission/web", &[]);
    assert_eq!(r.status, 301, "{r:?}");
    assert_eq!(r.header("Location"), Some("/transmission/web/"), "{r:?}");

    let raw = http11("POST", "/transmission/rpc", &[], g5_session_get_body());
    let r = one_response(&roundtrip(port, &raw));
    assert_eq!(r.status, 409, "{r:?}");
    let id = r
        .header("X-Transmission-Session-Id")
        .expect("409 without session id")
        .to_string();
    assert!(!id.is_empty());

    let raw = http11(
        "POST",
        "/transmission/rpc",
        &[("X-Transmission-Session-Id", &id)],
        g5_session_get_body(),
    );
    let r = one_response(&roundtrip(port, &raw));
    assert_eq!(r.status, 200, "{r:?}");
    assert!(r.body_str().contains("\"result\":\"success\""), "{r:?}");
}

// ---------------------------------------------------------------------------------------------------------------------
// flush before free

fn g5_close_callback(
    _session: *mut tr_session,
    kind: tr_rpc_callback_type,
    _torrent: *mut tr_torrent,
    user_data: *mut std::ffi::c_void,
) -> tr_rpc_callback_status {
    if kind.0 == TR_RPC_SESSION_CLOSE.0 {
        // SAFETY: user_data is the Box<Sender<()>> leaked by the test, freed only after the session is closed
        let tx = unsafe { &*(user_data as *const std::sync::mpsc::Sender<()>) };
        let _ = tx.send(());
    }
    TR_RPC_OK
}

/// W22 (D-19041, UB-daemon-001; inventory section (d)): every accepted request's reply is fully received before the
/// server is freed at session close. An RPC callback (kind `TR_RPC_SESSION_CLOSE`) wakes the test thread, which calls
/// `tr_sessionClose` at once (the immediate-wake order of the RW-31e daemon before its fix); the client that sent
/// `session-close` with a valid session id must get a complete `HTTP/1.1 200` with `"result":"success"` in every round
/// (50 rounds, or `RW31D_CLOSE_ROUNDS`). Written to the correct behaviour: on the evhttp build it may lose replies.
#[cfg_attr(
    rw31d_evhttp,
    ignore = "UB-daemon-001: reply dropped when the server is freed (D-19041); RW-31d phase 2 removes the cfg emit in build.rs"
)]
#[test]
fn rw31d_session_close_reply_is_flushed_before_the_server_is_freed() {
    let rounds: usize = std::env::var("RW31D_CLOSE_ROUNDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(50);
    let mut lost: Vec<String> = Vec::new();
    for round in 0..rounds {
        let rs = RpcSession::start(|_| {});
        let id = rs.session_id();
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        let tx_ptr = Box::into_raw(Box::new(tx));
        let cb: tr_rpc_func = Some(g5_close_callback);
        // SAFETY: the session is live; the callback only borrows tx_ptr, which is freed after tr_sessionClose below
        unsafe { tr_sessionSetRPCCallback(rs.session, cb, tx_ptr as *mut std::ffi::c_void) };

        let mut s = connect(rs.port);
        s.write_all(&http11(
            "POST",
            "/transmission/rpc",
            &[("X-Transmission-Session-Id", &id)],
            br#"{"method":"session-close"}"#,
        ))
        .unwrap();
        let woke = rx.recv_timeout(Duration::from_secs(10)).is_ok();
        rs.close();
        // SAFETY: the session is closed, so no callback can run any more; tx_ptr came from Box::into_raw above
        drop(unsafe { Box::from_raw(tx_ptr) });
        if !woke {
            lost.push(format!(
                "round {round}: the session-close callback never ran"
            ));
            continue;
        }
        let mut out = Vec::new();
        let _ = s.read_to_end(&mut out);
        let all = parse_responses(&out);
        let ok = all.len() == 1
            && all[0].status == 200
            && all[0].body_str().contains("\"result\":\"success\"");
        if !ok {
            lost.push(format!(
                "round {round}: got {:?}",
                String::from_utf8_lossy(&out)
            ));
        }
    }
    assert!(
        lost.is_empty(),
        "{} of {rounds} session-close replies were lost or incomplete: {lost:?}",
        lost.len()
    );
}
