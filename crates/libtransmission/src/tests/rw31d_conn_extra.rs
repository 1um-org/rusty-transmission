// RW-31d S1t (D-697 / D-10301 (B), test-first): NEW black-box tests N1-N7 for the evhttp connection behaviours of
// docs/audit/batches/C97/RW-31d-design.md (r4) 7.1 that no migrated test pins. Not translated from upstream; no line
// format, no ledger row. Written on the evhttp build and passing there; the new responder passes them unmodified.
// Where the old build differs from the wording of 7.1 the OLD value is what is asserted (noted in the test).
//
// Black-box only (phase-1 rules): raw TCP or unix socket, the public session API, the process log queue. The
// repeat count of every test is the env var RW31D_REPEAT (default 1): the whole test body runs that many times.
use super::rw31d_common::*;
use super::test_fixtures::Sandbox;
use super::utils_test::EnvGuard;
use crate::quark::*;
use crate::session::*;
use crate::variant::*;
use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

const N_SESSION_GET: &[u8] = br#"{"method":"session-get"}"#;

fn n_repeat(mut f: impl FnMut()) {
    let n = std::env::var("RW31D_REPEAT")
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(1);
    for _ in 0..n.max(1) {
        f();
    }
}

fn n_snip(buf: &[u8]) -> String {
    String::from_utf8_lossy(&buf[..buf.len().min(300)]).into_owned()
}

/// Reads whatever arrives within `ms` milliseconds (stops early on end of file); returns the bytes and whether the
/// peer closed.
fn n_read_for(s: &mut TcpStream, ms: u64) -> (Vec<u8>, bool) {
    s.set_read_timeout(Some(Duration::from_millis(ms))).unwrap();
    let mut out = Vec::new();
    let mut chunk = [0u8; 4096];
    let end = Instant::now() + Duration::from_millis(ms);
    loop {
        match s.read(&mut chunk) {
            Ok(0) => return (out, true),
            Ok(n) => out.extend_from_slice(&chunk[..n]),
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                return (out, false)
            }
            Err(e) if e.kind() == ErrorKind::ConnectionReset => return (out, true),
            Err(e) => panic!("read failed: {e}"),
        }
        if Instant::now() >= end {
            return (out, false);
        }
    }
}

fn n_read_to_end(s: &mut TcpStream) -> Vec<u8> {
    s.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    let mut out = Vec::new();
    let _ = s.read_to_end(&mut out);
    out
}

/// A POST head for the RPC url with a valid session id and no `Connection` header.
fn n_post_head(sid: &str, extra: &str) -> String {
    format!(
        "POST /transmission/rpc HTTP/1.1\r\nHost: localhost\r\nX-Transmission-Session-Id: {sid}\r\n{extra}\r\n"
    )
}

/// N1 (r4 7.1 row B03u; http.c `evhttp_get_request_connection` 4235-4240, `name_from_addr` 4356): the peer string
/// the server sees. Observed through the "Rejected request from {host}" warning of the web handler (a `..` in the
/// web path), read from the process log queue. Pinned on the old build: TCP `127.0.0.1`; unix socket `localhost`
/// (glibc `getnameinfo` of an unnamed AF_UNIX peer). A difference in the new responder becomes DV-6.
#[test]
fn rw31d_n01_peer_strings_tcp_and_unix() {
    // the log site is rate limited (30 messages per process, then "Too many messages like this!"): with RW31D_REPEAT the
    // peer strings are checked in the first 5 runs only (10 messages); the later runs only repeat the requests.
    static RUNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    n_repeat(|| {
        let check_log = RUNS.fetch_add(1, std::sync::atomic::Ordering::SeqCst) < 5;
        let dir = std::env::temp_dir().join(format!("n1-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = format!("{}/rpc.sock", dir.display());
        let addr = format!("unix:{path}").into_bytes();
        // the web handler (and its `..` check) only runs with a web client directory (CLUTCH_HOME, read at start)
        let web = Sandbox::new();
        let webdir = String::from_utf8(web.path().clone()).unwrap();
        std::fs::write(format!("{webdir}/index.html"), b"<html></html>\n").unwrap();
        let (tcp, unx) = {
            let _env = EnvGuard::set("CLUTCH_HOME", &webdir);
            (
                RpcSession::start(|_| {}),
                RpcSession::start(|m| {
                    m.insert_or_assign(TR_KEY_rpc_bind_address, addr);
                }),
            )
        };
        let (tcp_peer, unix_peer) = {
            let _g = crate::shim::gtest::global_state_lock(); // log level and queue are process-global
            let old = crate::log::tr_logGetLevel();
            crate::log::tr_logSetLevel(crate::log::TR_LOG_WARN);
            crate::log::tr_logSetQueueEnabled(true);
            let _ = crate::log::tr_logGetQueue_vec();
            let req = http11("GET", "/transmission/web/../rpc", &[], b"");
            let r = one_response(&roundtrip(tcp.port, &req));
            assert_eq!(r.status, 404, "{r:?}");
            assert_eq!(r.body_str(), "<h1>404: Not Found</h1>", "{r:?}");
            let mut s = None;
            for _ in 0..100 {
                if let Ok(c) = UnixStream::connect(&path) {
                    s = Some(c);
                    break;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            let mut s = s.expect("unix socket never came up");
            s.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
            s.write_all(&req).unwrap();
            let mut out = Vec::new();
            let _ = s.read_to_end(&mut out);
            let r = one_response(&out);
            assert_eq!(r.status, 404, "{r:?}");
            assert_eq!(r.body_str(), "<h1>404: Not Found</h1>", "{r:?}");
            let msgs: Vec<String> = crate::log::tr_logGetQueue_vec()
                .iter()
                .map(|m| String::from_utf8_lossy(&m.message).into_owned())
                .filter(|m| m.contains("Rejected request from"))
                .collect();
            crate::log::tr_logSetQueueEnabled(false);
            crate::log::tr_logSetLevel(old);
            if !check_log {
                (String::new(), String::new())
            } else {
                assert_eq!(msgs.len(), 2, "{msgs:?}");
                (msgs[0].clone(), msgs[1].clone())
            }
        };
        if check_log {
            assert!(tcp_peer.contains("from 127.0.0.1 ("), "{tcp_peer}");
            assert!(unix_peer.contains("from localhost ("), "{unix_peer}");
        }
        drop(unx);
        drop(tcp);
        let _ = std::fs::remove_dir_all(&dir);
    });
}

/// N2 (r4 7.1 row B13; http.c `evhttp_handle_request` 3465, `evhttp_send_error` 2801): a PUT with a Content-Length
/// body gets 501 only after the whole body was read (nothing is sent while the body is incomplete), and the
/// connection is closed after it (same for PATCH).
#[test]
fn rw31d_n02_501_after_the_body_then_close() {
    n_repeat(|| {
        let rpc = RpcSession::start(|_| {});
        for method in ["PUT", "PATCH"] {
            let mut s = connect(rpc.port);
            let head = format!(
                "{method} /transmission/rpc HTTP/1.1\r\nHost: localhost\r\nContent-Length: 10\r\n\r\n"
            );
            s.write_all(head.as_bytes()).unwrap();
            s.write_all(b"01234").unwrap();
            let (early, closed) = n_read_for(&mut s, 400);
            assert!(
                early.is_empty() && !closed,
                "{method}: early {:?}",
                n_snip(&early)
            );
            s.write_all(b"56789").unwrap();
            let out = n_read_to_end(&mut s);
            let r = one_response(&out);
            assert_eq!(r.status, 501, "{method}: {r:?}");
            assert_eq!(r.header("Connection"), Some("close"), "{method}: {r:?}");
        }
    });
}

/// N3 (r4 7.1 row B10; http.c `evhttp_handle_chunked_read` 906, `evhttp_read_trailer` 997): a chunked POST whose
/// chunk-size lines, chunk data and trailer arrive in many small writes. The session id is NOT in the head but in
/// the trailer: a 200 means the trailer header was appended to the request headers and is visible to the handler.
/// A wrong id in the trailer gives 409 (so the 200 is not an accident).
#[test]
fn rw31d_n03_chunked_split_with_trailer_visible() {
    n_repeat(|| {
        let rpc = RpcSession::start(|_| {});
        let sid = rpc.session_id();
        let (a, b) = N_SESSION_GET.split_at(11);
        for (trailer_id, want) in [(sid.as_str(), 200u16), ("wrong-id", 409)] {
            let head = "POST /transmission/rpc HTTP/1.1\r\nHost: localhost\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n";
            let size_a = format!("{:x}", a.len());
            let size_b = format!("{:x}", b.len());
            let trailer = format!("X-Transmission-Session-Id: {trailer_id}\r\n\r\n");
            let pieces: Vec<Vec<u8>> = vec![
                head.as_bytes().to_vec(),
                size_a[..1].as_bytes().to_vec(),
                format!("{}\r", &size_a[1..]).into_bytes(),
                b"\n".to_vec(),
                a[..4].to_vec(),
                a[4..].to_vec(),
                b"\r\n".to_vec(),
                format!("{size_b}\r\n").into_bytes(),
                b.to_vec(),
                b"\r\n0\r\n".to_vec(),
                trailer.as_bytes()[..10].to_vec(),
                trailer.as_bytes()[10..].to_vec(),
            ];
            let mut s = connect(rpc.port);
            s.set_nodelay(true).unwrap();
            for p in &pieces {
                s.write_all(p).unwrap();
                std::thread::sleep(Duration::from_millis(25));
            }
            let r = one_response(&n_read_to_end(&mut s));
            assert_eq!(r.status, want, "trailer id {trailer_id}: {r:?}");
            if want == 200 {
                assert!(r.body_str().contains("\"result\":\"success\""), "{r:?}");
            }
        }
    });
}

/// N4 (r4 7.1 row B11; http.c `evhttp_get_body` 2215 `evhttp_have_expect`, `evhttp_send_continue` 398): with
/// `Expect: 100-continue` and the whole body already in the same write as the head (so already buffered), no
/// `100 Continue` is written: the only reply is the final 200.
#[test]
fn rw31d_n04_no_100_continue_when_body_already_buffered() {
    n_repeat(|| {
        let rpc = RpcSession::start(|_| {});
        let sid = rpc.session_id();
        let len = N_SESSION_GET.len();
        let mut raw = n_post_head(
            &sid,
            &format!("Expect: 100-continue\r\nContent-Length: {len}\r\nConnection: close\r\n"),
        )
        .into_bytes();
        raw.extend_from_slice(N_SESSION_GET);
        let mut s = connect(rpc.port);
        s.write_all(&raw).unwrap();
        let out = n_read_to_end(&mut s);
        let all = parse_responses(&out);
        assert_eq!(all.len(), 1, "{:?}", n_snip(&out));
        assert_eq!(all[0].status, 200, "{:?}", all[0]);
    });
}

/// N5 (r4 7.1 row B15; http.c `evhttp_write_buffer` 370, `evhttp_write_cb` 807, `evhttp_connection_done` 824): a
/// reply of more than 3 MiB (404 echo of a 3 MiB target) read slowly (64 KiB, then 5 ms pause, until the end, 30 s
/// bound) arrives byte-exact: its body equals the body of the same request read at full speed, and Content-Length
/// matches.
#[test]
fn rw31d_n05_slow_reader_gets_every_byte() {
    n_repeat(|| {
        let rpc = RpcSession::start(|_| {});
        let sid = rpc.session_id();
        let target = format!("/transmission/{}", "a".repeat(3 << 20));
        let raw = http11(
            "GET",
            &target,
            &[("X-Transmission-Session-Id", sid.as_str())],
            b"",
        );
        let mut fast = connect(rpc.port);
        fast.set_read_timeout(Some(Duration::from_secs(30)))
            .unwrap();
        fast.write_all(&raw).unwrap();
        let mut fast_out = Vec::new();
        let _ = fast.read_to_end(&mut fast_out);
        let want = one_response(&fast_out);
        assert_eq!(want.status, 404);
        assert!(want.body.len() > 3 << 20);

        let mut s = connect(rpc.port);
        s.set_read_timeout(Some(Duration::from_secs(30))).unwrap();
        s.write_all(&raw).unwrap();
        let mut out = Vec::new();
        let mut chunk = vec![0u8; 65536];
        let end = Instant::now() + Duration::from_secs(30);
        loop {
            let n = s.read(&mut chunk).expect("slow read failed");
            if n == 0 {
                break;
            }
            out.extend_from_slice(&chunk[..n]);
            assert!(Instant::now() < end, "slow read took more than 30 s");
            std::thread::sleep(Duration::from_millis(5));
        }
        let got = one_response(&out);
        assert_eq!(got.status, 404);
        assert_eq!(
            got.header("Content-Length")
                .and_then(|v| v.parse::<usize>().ok()),
            Some(got.body.len())
        );
        assert!(
            got.body == want.body,
            "slow body differs ({} vs {} bytes)",
            got.body.len(),
            want.body.len()
        );
    });
}

fn n_fd_count() -> usize {
    std::fs::read_dir("/proc/self/fd").map_or(0, Iterator::count)
}

/// N6 (r4 7.1 rows B02 and B18; listener.c read callback over `accept_socket_cb` 3541, http.c `evhttp_error_cb`
/// 1479, `evhttp_connection_free` 1221). (a) B02: 50 connections are opened before any request is sent, then each
/// is answered (409 without a session id). (b) B18: 200 idle keep-alive connections opened and closed by the
/// client; the server still serves, and the process fd count comes back to within 50 of the baseline (a leak is
/// 200; slack covers other tests of the process; polled for up to 10 s).
#[test]
fn rw31d_n06_burst_accept_and_idle_close_release() {
    n_repeat(|| {
        let rpc = RpcSession::start(|_| {});
        let _ = rpc.session_id();
        let mut conns: Vec<TcpStream> = (0..50).map(|_| connect(rpc.port)).collect();
        let req = http11("GET", "/transmission/rpc", &[], b"");
        for c in &mut conns {
            c.write_all(&req).unwrap();
        }
        for (i, c) in conns.iter_mut().enumerate() {
            let r = one_response(&n_read_to_end(c));
            assert_eq!(r.status, 409, "connection {i}: {r:?}");
        }
        drop(conns);

        let base = n_fd_count();
        let idle: Vec<TcpStream> = (0..200).map(|_| connect(rpc.port)).collect();
        let r = one_response(&roundtrip(rpc.port, &req));
        assert_eq!(r.status, 409);
        drop(idle);
        let end = Instant::now() + Duration::from_secs(10);
        loop {
            let now = n_fd_count();
            if now <= base + 50 {
                break;
            }
            assert!(
                Instant::now() < end,
                "fd count {now} did not return to baseline {base}"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
        let r = one_response(&roundtrip(rpc.port, &req));
        assert_eq!(r.status, 409);
    });
}

/// N7 (r4 7.1 row B16; http.c `evhttp_write_buffer` 370-388, `evhttp_error_cb` 1479, `evhttp_connection_fail_`
/// 734): a keep-alive POST (200 reply) immediately followed by a half-close (shutdown of the write side). OBSERVED
/// AND PINNED on the old build: the full 200 reply still arrives (no DV-7 if the new responder does the same).
#[test]
fn rw31d_n07_half_close_right_after_the_request() {
    n_repeat(|| {
        let rpc = RpcSession::start(|_| {});
        let sid = rpc.session_id();
        let mut raw = n_post_head(
            &sid,
            &format!("Content-Length: {}\r\n", N_SESSION_GET.len()),
        )
        .into_bytes();
        raw.extend_from_slice(N_SESSION_GET);
        let mut s = connect(rpc.port);
        s.write_all(&raw).unwrap();
        s.shutdown(std::net::Shutdown::Write).unwrap();
        let out = n_read_to_end(&mut s);
        // old build: the reply is written in full although the client has half-closed; one 200 JSON success, then close
        let all = parse_responses(&out);
        assert_eq!(all.len(), 1, "{:?}", n_snip(&out));
        assert_eq!(all[0].status, 200, "{:?}", all[0]);
        assert!(all[0].body_str().contains("\"result\":\"success\""));
        let r = one_response(&roundtrip(
            rpc.port,
            &http11("GET", "/transmission/rpc", &[], b""),
        ));
        assert_eq!(
            r.status, 409,
            "server not serving after the half-close: {r:?}"
        );
    });
}
