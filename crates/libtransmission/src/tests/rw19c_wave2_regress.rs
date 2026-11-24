// RW-19c wave 2 golden tests (A106; not translated from upstream, no line format, no ledger row). They pin what the owned web and
// LPD mediators and the narrowed rpcimpl table reads must keep. Every API runs on a thread its contract allows.
use super::test_fixtures::*;
use crate::log::*;
use crate::net::*;
use crate::quark::*;
use crate::rpcimpl::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::torrent::*;
use crate::torrent_ctor::*;
use crate::tr_lpd::{tr_lpd__Mediator, tr_lpd__Mediator__TorrentInfo};
use crate::transmission::*;
use crate::utils::tr_time;
use crate::variant::*;
use crate::web::*;
use crate::*;
use std::cell::RefCell;
use std::io::{Read, Write};
use std::rc::Rc;
use std::time::Duration;

const W2_M1: &[u8] = b"magnet:?xt=urn:btih:1111111111111111111111111111111111111111";

// H1: run `f` on the session thread and return its result (copy of rw19c_regress.rs rw19c_on_s).
fn rw19c2_on_s<T: Send + 'static>(s: *mut tr_session, f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = std::sync::mpsc::channel::<T>();
    let sp = s as usize;
    // SAFETY: s is the live session of the test; the call blocks on rx below until the closure has run.
    unsafe {
        tr_session::run_in_session_thread(
            sp as *mut tr_session,
            move || {
                let _ = tx.send(f());
            },
            (),
        )
    };
    rx.recv_timeout(Duration::from_secs(30))
        .expect("session thread did not run the closure")
}

// H2: fresh-dir fixture (copied from rw19c_regress.rs, not imported).
fn rw19c2_free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn rw19c2_fresh_dir(label: &str) -> String {
    let d = std::env::temp_dir().join(format!("rw19c2-{}-{}", label, std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d.to_str().unwrap().to_string()
}

fn rw19c2_settings(dir: &str, port: u16) -> tr_variant {
    crate::utils::tr_lib_init();
    let mut settings = tr_sessionGetDefaultSettings();
    {
        let map = settings.get_if::<tr_variant__Map>().unwrap();
        map.insert_or_assign(TR_KEY_port_forwarding_enabled, false);
        map.insert_or_assign(TR_KEY_dht_enabled, false);
        map.insert_or_assign(TR_KEY_lpd_enabled, false);
        map.insert_or_assign(TR_KEY_rpc_enabled, false);
        map.insert_or_assign(TR_KEY_message_level, TR_LOG_ERROR.0 as i64);
        map.insert_or_assign(TR_KEY_peer_port_random_on_start, false);
        map.insert_or_assign(TR_KEY_peer_port, port as i64);
        map.insert_or_assign(TR_KEY_download_dir, dir.as_bytes());
        map.insert_or_assign(TR_KEY_incomplete_dir, dir.as_bytes());
    }
    settings
}

fn rw19c2_init(dir: &str, extra: &dyn Fn(&mut tr_variant__Map)) -> *mut tr_session {
    let mut settings = rw19c2_settings(dir, rw19c2_free_port());
    extra(settings.get_if::<tr_variant__Map>().unwrap());
    tr_sessionInit(dir.as_bytes(), false, &settings)
}

// tr_sessionClose asserts `!am_in_session_thread`: runs on the test thread.
fn rw19c2_close(s: *mut tr_session) {
    // SAFETY: s is the live session of the test, closed once, from the test thread (the body's contract).
    unsafe { tr_sessionClose(s, 5) };
}

// H3: a magnet torrent created on the session thread.
fn rw19c2_magnet(s: *mut tr_session, magnet: &[u8]) -> *mut tr_torrent {
    // SAFETY: s is the live session, used here on the session thread.
    let mut ctor = tr_ctorNew(unsafe { &*s });
    ctor.set_metainfo_from_magnet_link(magnet, None);
    tr_ctorSetPaused(&mut ctor, TR_FORCE, true);
    let t = tr_torrentNew(Some(&mut ctor), None);
    tr_ctorFree(ctor);
    t
}

// H4: one JSON-RPC request through the exec entry (copy of rs06_rpcimpl_golden.rs exec); call it on the session thread.
fn rw19c2_exec(session: *mut tr_session, request: &str) -> String {
    let out: std::sync::Arc<std::sync::Mutex<Option<Vec<u8>>>> = Default::default();
    let out2 = out.clone();
    // SAFETY: `session` is the live session the test passes in; the call returns before the test ends it (moved unsafe: the callee became `unsafe fn`, RS-18)
    unsafe {
        tr_rpc_request_exec__2(
            session,
            request.as_bytes(),
            Some(Box::new(move |_s: *mut tr_session, resp: tr_variant| {
                let mut serde_tmp = tr_variant_serde::json();
                let serde = serde_tmp.inplace().compact();
                *out2.lock().unwrap() = Some(serde.to_string(&resp));
            })),
        )
    };
    let text = out
        .lock()
        .unwrap()
        .as_ref()
        .map(|v| String::from_utf8_lossy(v).to_string());
    text.unwrap_or_default()
}

fn rw19c2_tr_ptr(s: &SessionTest) -> *mut tr_session {
    s.session() as *const tr_session as *mut tr_session
}

// H5: a one-shot HTTP listener on `bind` (host:0). Accepts one connection within `wait`, reads the request head, replies 200 with
// the body "rw19c-w2", and sends the peer ip on the channel (None if no connection came).
fn rw19c2_listener(
    bind: &str,
    wait: Duration,
) -> (
    u16,
    std::thread::JoinHandle<()>,
    std::sync::mpsc::Receiver<Option<std::net::IpAddr>>,
) {
    let listener = std::net::TcpListener::bind(bind).unwrap();
    let port = listener.local_addr().unwrap().port();
    listener.set_nonblocking(true).unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let h = std::thread::spawn(move || {
        let end = std::time::Instant::now() + wait;
        loop {
            match listener.accept() {
                Ok((mut conn, peer)) => {
                    let _ = conn.set_nonblocking(false);
                    let _ = conn.set_read_timeout(Some(Duration::from_secs(10)));
                    let mut buf = Vec::new();
                    let mut chunk = [0u8; 512];
                    while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                        match conn.read(&mut chunk) {
                            Ok(0) | Err(_) => break,
                            Ok(n) => buf.extend_from_slice(&chunk[..n]),
                        }
                    }
                    let _ = conn.write_all(
                        b"HTTP/1.1 200 OK\r\nContent-Length: 8\r\nConnection: close\r\n\r\nrw19c-w2",
                    );
                    let _ = tx.send(Some(peer.ip()));
                    return;
                }
                Err(_) => {
                    if std::time::Instant::now() > end {
                        let _ = tx.send(None);
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
            }
        }
    });
    (port, h, rx)
}

// Starts a fetch of `url` on the session thread; the receiver gets (status, body) from the done function.
fn rw19c2_fetch(
    s: *mut tr_session,
    url: String,
    tag: Option<i32>,
    secs: i64,
) -> std::sync::mpsc::Receiver<(i64, Vec<u8>)> {
    let (tx, rx) = std::sync::mpsc::channel::<(i64, Vec<u8>)>();
    let sp = s as usize;
    rw19c2_on_s(s, move || {
        let done = move |r: &tr_web__FetchResponse| {
            let _ = tx.send((r.status, r.body.clone()));
        };
        let mut o = tr_web__FetchOptions::with_closure(
            url.as_bytes(),
            done,
            crate::shim::time::seconds(secs),
        );
        o.speed_limit_tag = tag;
        // SAFETY: s is the live session on its thread (the contract).
        unsafe { tr_sessionFetch(sp as *mut tr_session, o) };
    });
    rx
}

// W1: a fetch tagged with a live torrent's id is admitted (the web mediator's clamp finds the torrent through the table).
TEST_F!(
    SessionTest,
    rw19c_w2_fetch_tagged_with_live_torrent_completes,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        ASSERT_TRUE!(!tor.is_null());
        let s = rw19c2_tr_ptr(this);
        let tp = tor as usize;
        let (port, server, _peer) = rw19c2_listener("127.0.0.1:0", Duration::from_secs(20));
        // SAFETY: tor is the live torrent of the test, read on the session thread.
        let id = rw19c2_on_s(s, move || unsafe { (*(tp as *mut tr_torrent)).id() });
        let rx = rw19c2_fetch(s, format!("http://127.0.0.1:{port}/w1"), Some(id), 10);
        let got = rx
            .recv_timeout(Duration::from_secs(30))
            .expect("the fetch did not complete");
        let _ = server.join();
        EXPECT_EQ!((200i64, b"rw19c-w2".to_vec()), got);
    }
);

// W2: a fetch tagged with an unknown torrent id never admits a byte (clamp returns 0), so the body stays empty (the status is the server's 200: curl read the head).
TEST_F!(
    SessionTest,
    rw19c_w2_fetch_tagged_with_unknown_torrent_never_admits_bytes,
    |this| {
        let s = rw19c2_tr_ptr(this);
        let (port, server, _peer) = rw19c2_listener("127.0.0.1:0", Duration::from_secs(20));
        let rx = rw19c2_fetch(s, format!("http://127.0.0.1:{port}/w2"), Some(999_999), 3);
        let got = rx
            .recv_timeout(Duration::from_secs(30))
            .expect("the fetch did not complete");
        let _ = server.join();
        // The status line (200) was read; every body write was paused until the 3 s timeout, so the body is empty.
        EXPECT_TRUE!(got.1.is_empty());
    }
);

// W4: the fetch binds to the session's IPv4 bind address (bind_address_V4 through the web mediator).
#[cfg(target_os = "linux")]
#[test]
fn rw19c_w2_fetch_binds_to_session_bind_address_v4() {
    let _g = crate::shim::gtest::global_state_lock();
    let saved = tr_logGetLevel();
    let (port, server, peer) = rw19c2_listener("127.0.0.1:0", Duration::from_secs(20));
    let dir = rw19c2_fresh_dir("w4");
    let s = rw19c2_init(&dir, &|m| {
        m.insert_or_assign(TR_KEY_bind_address_ipv4, &b"127.0.0.2"[..]);
    });
    let rx = rw19c2_fetch(s, format!("http://127.0.0.1:{port}/w4"), None, 10);
    let got = rx.recv_timeout(Duration::from_secs(30));
    let peer_ip = peer.recv_timeout(Duration::from_secs(30));
    rw19c2_close(s);
    let _ = server.join();
    let _ = std::fs::remove_dir_all(&dir);
    tr_logSetLevel(saved);
    let got = got.expect("the fetch did not complete");
    assert_eq!(200i64, got.0);
    assert_eq!(
        Some("127.0.0.2".parse::<std::net::IpAddr>().unwrap()),
        peer_ip.expect("no peer address")
    );
}

// W4b (review SF-1): the fetch passes the session's IPv6 bind address to curl (bind_address_V6 through the web mediator). The
// address "::2" is not local, so a bind that reaches libcurl fails the fetch; a forwarder that falls back to the trait default
// (None) lets the fetch through. Skipped at run time when the host has no IPv6 loopback.
#[cfg(target_os = "linux")]
#[test]
fn rw19c_w2_fetch_binds_to_session_bind_address_v6() {
    if std::net::TcpListener::bind("[::1]:0").is_err() {
        eprintln!("rw19c_w2_fetch_binds_to_session_bind_address_v6: no IPv6 loopback, skipped");
        return;
    }
    let _g = crate::shim::gtest::global_state_lock();
    let saved = tr_logGetLevel();
    let (port, server, peer) = rw19c2_listener("[::1]:0", Duration::from_secs(8));
    let dir = rw19c2_fresh_dir("w4b");
    let s = rw19c2_init(&dir, &|m| {
        m.insert_or_assign(TR_KEY_bind_address_ipv6, &b"::2"[..]);
    });
    let rx = rw19c2_fetch(s, format!("http://[::1]:{port}/w4b"), None, 10);
    let got = rx.recv_timeout(Duration::from_secs(30));
    let peer_ip = peer.recv_timeout(Duration::from_secs(30));
    rw19c2_close(s);
    let _ = server.join();
    let _ = std::fs::remove_dir_all(&dir);
    tr_logSetLevel(saved);
    let got = got.expect("the fetch did not complete");
    assert_ne!(200i64, got.0, "the bind to ::2 must fail the fetch");
    assert_eq!(
        None,
        peer_ip.expect("listener result"),
        "no connection may arrive"
    );
}

type Rw19c2Next = Rc<RefCell<Vec<(Vec<u8>, i64)>>>;

struct Rw19c2LpdMed {
    s: usize,
    next: Rw19c2Next,
}
impl tr_lpd__Mediator for Rw19c2LpdMed {
    fn bind_address(&self, r#type: tr_address_type) -> tr_address {
        tr_address::any(r#type)
    }
    fn port(&self) -> tr_port {
        tr_port::from_host(51413)
    }
    fn allowsLPD(&self) -> bool {
        true
    }
    fn torrents(&self) -> Vec<tr_lpd__Mediator__TorrentInfo> {
        vec![tr_lpd__Mediator__TorrentInfo {
            info_hash_str: [b'a'; 40],
            activity: TR_STATUS_DOWNLOAD,
            allows_lpd: true,
            announce_after: 0,
        }]
    }
    fn timerMaker(&self) -> &dyn crate::timer::TimerMaker {
        // SAFETY: the fixture's session is live and the mock is used on its thread.
        unsafe { (*(self.s as *mut tr_session)).timerMaker() }
    }
    fn setNextAnnounceTime(&mut self, info_hash_str: &[u8], announce_at: i64) {
        self.next
            .borrow_mut()
            .push((info_hash_str.to_vec(), announce_at));
    }
    fn onPeerFound(&mut self, _info_hash_str: &[u8], _address: tr_address, _port: tr_port) -> bool {
        false
    }
}

// W5: the LPD object's announce upkeep (run once by its constructor) reads the mediator and writes the next announce time back.
TEST_F!(
    SessionTest,
    rw19c_w2_lpd_announce_reaches_owned_mediator,
    |this| {
        let s = rw19c2_tr_ptr(this);
        let sp = s as usize;
        let (some, next, t0, t1) = rw19c2_on_s(s, move || {
            let s = sp as *mut tr_session;
            let next: Rw19c2Next = Rc::new(RefCell::new(Vec::new()));
            // SAFETY: s is the live session, used on its thread.
            let base = unsafe { (*s).event_base() };
            let t0 = tr_time();
            let lpd = <dyn crate::tr_lpd::tr_lpd>::create(
                Box::new(Rw19c2LpdMed {
                    s: sp,
                    next: next.clone(),
                }),
                base,
            );
            let t1 = tr_time();
            let some = lpd.is_some();
            drop(lpd);
            let v = next.borrow().clone();
            (some, v, t0, t1)
        });
        EXPECT_TRUE!(some);
        EXPECT_FALSE!(next.is_empty());
        for (hash, at) in &next {
            EXPECT_EQ!([b'a'; 40].to_vec(), *hash);
            EXPECT_TRUE!(*at >= t0 + 240 && *at <= t1 + 240);
        }
    }
);

// W7: torrent_get resolves ids by number and by hash (no dedupe, unknown skipped) and, without ids, lists every torrent.
TEST_F!(
    SessionTest,
    rw19c_w2_rpc_torrent_ids_by_id_hash_and_all,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        ASSERT_TRUE!(!tor.is_null());
        let s = rw19c2_tr_ptr(this);
        let (sp, tp) = (s as usize, tor as usize);
        let (id, a, b) = rw19c2_on_s(s, move || {
            let tor = tp as *mut tr_torrent;
            // SAFETY: tor is the live torrent of the test, read on the session thread.
            let id = unsafe { (*tor).id() };
            // SAFETY: as above.
            let hash_bytes = unsafe { (*tor).info_hash_string().sv().to_vec() };
            let hash = String::from_utf8_lossy(&hash_bytes).to_string();
            let a = rw19c2_exec(
                sp as *mut tr_session,
                &format!(
                    r#"{{"jsonrpc":"2.0","method":"torrent_get","params":{{"ids":[{id},"{hash}",999999],"format":"table","fields":["id"]}},"id":1}}"#
                ),
            );
            let b = rw19c2_exec(
                sp as *mut tr_session,
                r#"{"jsonrpc":"2.0","method":"torrent_get","params":{"format":"table","fields":["id"]},"id":2}"#,
            );
            (id, a, b)
        });
        EXPECT_TRUE!(
            a.contains(&format!(r#""torrents":[["id"],[{id}],[{id}]]"#));
            "a = {a}"
        );
        EXPECT_TRUE!(
            b.contains(&format!(r#""torrents":[["id"],[{id}]]"#));
            "b = {b}"
        );
    }
);

// W8: torrent_get recently_active reports the id of a torrent removed a moment ago.
TEST_F!(
    SessionTest,
    rw19c_w2_rpc_recently_active_reports_removed_id,
    |this| {
        let s = rw19c2_tr_ptr(this);
        let sp = s as usize;
        let (id, r) = rw19c2_on_s(s, move || {
            let s = sp as *mut tr_session;
            let t = rw19c2_magnet(s, W2_M1);
            // SAFETY: t is the live torrent just created on the session thread.
            let id = unsafe { (*t).id() };
            // SAFETY: t is live and removed once, on the session thread.
            unsafe { tr_torrentRemove(t, false, None, std::ptr::null_mut()) };
            let r = rw19c2_exec(
                s,
                r#"{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":"recently_active","fields":["id"]},"id":2}"#,
            );
            (id, r)
        });
        EXPECT_TRUE!(r.contains(&format!(r#""removed":[{id}]"#)); "r = {r}");
    }
);
