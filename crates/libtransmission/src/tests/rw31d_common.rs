// RW-31d (D-697, test-first) shared black-box helpers for the rw31d_* test files. Not translated from upstream; no line
// format, no ledger row. Inventory: docs/audit/batches/C90/RW-31d-test-inventory.md.
//
// Rule for every rw31d_* test: it talks to a session's RPC server only through a real TCP or unix socket (raw bytes
// out, raw bytes in) and the public session API (tr_sessionInit / tr_sessionSet* / tr_sessionClose). No evhttp,
// evbuffer, EvRequest or rpc_server.rs internal names: phase 2 (our own HTTP/1.1 responder) must pass these tests
// unmodified. Phase 1 criterion: every test passes on the evhttp build (commit 1c022e10 or later).
use super::test_fixtures::*;
use crate::log::*;
use crate::quark::*;
use crate::session::*;
use crate::transmission::*;
use crate::variant::*;
use crate::*;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

/// Ports handed out by `free_port` and `held_port` in this process.
static HANDED_OUT: std::sync::Mutex<Vec<u16>> = std::sync::Mutex::new(Vec::new());

/// Probes kept for the rest of the test process by `free_port` ([HK-35], w19 case).
static HELD: std::sync::Mutex<Vec<socket2::Socket>> = std::sync::Mutex::new(Vec::new());

/// A loopback port no other rw31d test was given (the OS may hand out a just-dropped port again; see rpc_test.rs RW-23).
/// [HK-35] On Linux the probe is a bound, never-listening SO_REUSEADDR socket on 0.0.0.0 that stays in `HELD` until the
/// process exits, so no other process can get the port from bind(0) or an outgoing connect, while a test's own
/// SO_REUSEADDR bind (std `TcpListener` sets it on Unix) and the server's bind+listen still succeed (w19: its blocker is
/// released and the server retries; without the hold a foreign listener could take the port in between). Holding for
/// the process lifetime is fine: a test process uses a few dozen ports. On macOS the probe is dropped at once.
pub(crate) fn free_port() -> u16 {
    let (port, hold) = held_port();
    if let Some(s) = hold {
        HELD.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(s);
    }
    port
}

/// [HK-35] A port plus, on Linux, a socket that keeps it reserved. The RPC server and the peer listener bind with
/// SO_REUSEADDR (rpc_http.rs sys_make_listen_socket_reuseable, net.rs), so on Linux they may bind and listen on a
/// port held by a bound, non-listening SO_REUSEADDR socket, while bind(0) and the outgoing connects of other
/// processes never get that port, and a connect to it with no listener is refused. On macOS BSD semantics refuse
/// the server's bind, so nothing is held there (the socket is dropped at once, as `free_port` does).
pub(crate) fn held_port() -> (u16, Option<socket2::Socket>) {
    loop {
        let s = socket2::Socket::new(
            socket2::Domain::IPV4,
            socket2::Type::STREAM,
            Some(socket2::Protocol::TCP),
        )
        .unwrap();
        s.set_reuse_address(true).unwrap();
        s.bind(&std::net::SocketAddr::from(([0, 0, 0, 0], 0)).into())
            .unwrap();
        let port = s.local_addr().unwrap().as_socket().unwrap().port();
        let mut seen = HANDED_OUT
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !seen.contains(&port) {
            seen.push(port);
            return (
                port,
                if cfg!(target_os = "linux") {
                    Some(s)
                } else {
                    None
                },
            );
        }
    }
}

/// Connects to 127.0.0.1:port, retrying for up to 5 s while the listener comes up; read timeout 10 s.
pub(crate) fn connect(port: u16) -> TcpStream {
    for _ in 0..100 {
        if let Ok(s) = TcpStream::connect(("127.0.0.1", port)) {
            s.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
            return s;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("the RPC listener on port {port} never came up");
}

/// Sends `raw` on a fresh connection and reads until the server closes it (or the 10 s read timeout).
pub(crate) fn roundtrip(port: u16, raw: &[u8]) -> Vec<u8> {
    let mut s = connect(port);
    s.write_all(raw).unwrap();
    let mut out = Vec::new();
    let _ = s.read_to_end(&mut out);
    out
}

/// An HTTP/1.1 request: adds `Host: localhost` and `Connection: close` unless `headers` names them, and
/// `Content-Length` when `body` is not empty. Requests it cannot express (no Host, folded headers, bad framing,
/// HTTP/1.0) are written as raw bytes by the test.
pub(crate) fn http11(method: &str, target: &str, headers: &[(&str, &str)], body: &[u8]) -> Vec<u8> {
    let has = |n: &str| headers.iter().any(|(k, _)| k.eq_ignore_ascii_case(n));
    let mut out = format!("{method} {target} HTTP/1.1\r\n");
    if !has("Host") {
        out.push_str("Host: localhost\r\n");
    }
    if !has("Connection") {
        out.push_str("Connection: close\r\n");
    }
    for (k, v) in headers {
        out.push_str(&format!("{k}: {v}\r\n"));
    }
    if !body.is_empty() && !has("Content-Length") {
        out.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    out.push_str("\r\n");
    let mut out = out.into_bytes();
    out.extend_from_slice(body);
    out
}

/// One parsed HTTP response.
#[derive(Debug, Clone)]
pub(crate) struct Response {
    pub version: String,
    pub status: u16,
    pub reason: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Response {
    /// The value of the first header named `name` (case-insensitive).
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
    /// How many headers are named `name` (case-insensitive).
    pub fn header_count(&self, name: &str) -> usize {
        self.headers
            .iter()
            .filter(|(k, _)| k.eq_ignore_ascii_case(name))
            .count()
    }
    pub fn body_str(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

/// Parses one response at the start of `bytes`; returns it and the number of bytes it used. `no_body` is for a reply
/// that never has a body (to HEAD, 1xx, 204, 304). With no Content-Length the body runs to the end of `bytes`
/// (close-delimited). None when the head is incomplete or malformed.
pub(crate) fn parse_response(bytes: &[u8], no_body: bool) -> Option<(Response, usize)> {
    let end = bytes.windows(4).position(|w| w == b"\r\n\r\n")?;
    let head = std::str::from_utf8(&bytes[..end]).ok()?;
    let mut lines = head.split("\r\n");
    let status_line = lines.next()?;
    let mut parts = status_line.splitn(3, ' ');
    let version = parts.next()?.to_string();
    let status: u16 = parts.next()?.parse().ok()?;
    let reason = parts.next().unwrap_or("").to_string();
    let mut headers = Vec::new();
    for l in lines {
        let (k, v) = l.split_once(':')?;
        headers.push((k.to_string(), v.trim().to_string()));
    }
    let body_start = end + 4;
    let mut r = Response {
        version,
        status,
        reason,
        headers,
        body: Vec::new(),
    };
    let no_body = no_body || (100..200).contains(&r.status) || r.status == 204 || r.status == 304;
    let used = if no_body {
        body_start
    } else if let Some(len) = r
        .header("Content-Length")
        .and_then(|v| v.parse::<usize>().ok())
    {
        let stop = body_start.checked_add(len)?;
        if stop > bytes.len() {
            return None;
        }
        r.body = bytes[body_start..stop].to_vec();
        stop
    } else {
        r.body = bytes[body_start..].to_vec();
        bytes.len()
    };
    Some((r, used))
}

/// Every response in `bytes`, in order (pipelined replies, a 100 Continue before the final one).
pub(crate) fn parse_responses(bytes: &[u8]) -> Vec<Response> {
    let mut out = Vec::new();
    let mut rest = bytes;
    while !rest.is_empty() {
        let Some((r, used)) = parse_response(rest, false) else {
            break;
        };
        out.push(r);
        rest = &rest[used..];
    }
    out
}

/// The single response of a `roundtrip`; panics with the raw bytes when there is not exactly one.
pub(crate) fn one_response(bytes: &[u8]) -> Response {
    let all = parse_responses(bytes);
    assert_eq!(
        all.len(),
        1,
        "expected one response, got {}: {:?}",
        all.len(),
        String::from_utf8_lossy(bytes)
    );
    all.into_iter().next().unwrap()
}

/// A session of its own with the RPC server enabled on a fresh loopback port, in its own sandbox. `configure` may
/// change any setting (whitelists, auth, url, bind address) before tr_sessionInit. Closed on drop unless `close`d.
pub(crate) struct RpcSession {
    pub session: *mut tr_session,
    pub port: u16,
    pub sandbox: Sandbox,
    /// [HK-35] held probes for the rpc and peer ports (Linux); dropped after `Drop::drop` has closed the session.
    _hold: [Option<socket2::Socket>; 2],
}

impl RpcSession {
    pub fn start(configure: impl FnOnce(&mut tr_variant__Map)) -> Self {
        let sandbox = Sandbox::new();
        let (port, hold_rpc) = held_port();
        let (peer_port, hold_peer) = held_port();
        let mut settings = tr_sessionGetDefaultSettings();
        {
            let m = settings.get_if::<tr_variant__Map>().unwrap();
            m.insert_or_assign(TR_KEY_rpc_enabled, true);
            m.insert_or_assign(TR_KEY_rpc_port, port as i64);
            m.insert_or_assign(TR_KEY_peer_port, peer_port as i64);
            m.insert_or_assign(TR_KEY_port_forwarding_enabled, false);
            m.insert_or_assign(TR_KEY_dht_enabled, false);
            m.insert_or_assign(TR_KEY_lpd_enabled, false);
            m.insert_or_assign(TR_KEY_message_level, TR_LOG_ERROR.0 as i64);
            configure(m);
        }
        let session = {
            // [BUG-78] tr_sessionInit writes the process-global log level/queue (as SessionTest::sessionInit)
            let _g = crate::shim::gtest::global_state_lock();
            tr_sessionInit(sandbox.path(), true, &settings)
        };
        assert!(!session.is_null());
        Self {
            session,
            port,
            sandbox,
            _hold: [hold_rpc, hold_peer],
        }
    }

    /// The CSRF id from a 409 to a request without one.
    pub fn session_id(&self) -> String {
        let r = one_response(&roundtrip(
            self.port,
            &http11("GET", "/transmission/rpc", &[], b""),
        ));
        assert_eq!(r.status, 409, "{r:?}");
        r.header("X-Transmission-Session-Id")
            .expect("409 without X-Transmission-Session-Id")
            .to_string()
    }

    /// tr_sessionClose now (the server is freed with the session).
    pub fn close(mut self) {
        self.close_now();
    }

    fn close_now(&mut self) {
        if !self.session.is_null() {
            // SAFETY: the session was returned by tr_sessionInit above and is closed exactly once (the pointer is nulled)
            unsafe { tr_sessionClose(self.session, 15) };
            self.session = std::ptr::null_mut();
        }
    }
}

impl Drop for RpcSession {
    fn drop(&mut self) {
        self.close_now();
    }
}
