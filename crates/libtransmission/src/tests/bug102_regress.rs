// The session's drop sequence (cell A106; not translated from upstream; no line format, no ledger row). Design:
// docs/audit/batches/A106/BUG-100-101-102-drop-design.md, review BUG-100-101-102-drop-review.md.
// - BUG-101: the constructor returns the raw pointer its timers hold (no Box round trip after the timers started).
// - BUG-102: late done functions run on the session thread before tr_sessionClose drops the first member.
// - F-102a: a torrent-add fetched after the close began adds nothing and does not panic.
use super::test_fixtures::*;
use crate::rpcimpl::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::shim::*;
use crate::transmission::*;
use crate::variant::*;
use crate::web::*;
use crate::TEST_F;
use std::any::TypeId;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::ThreadId;
use std::time::{Duration, Instant};

// BUG-101 (DEV session.619): `tr_session::new` and `new_with_rpc_func` hand tr_sessionInit the raw pointer that the
// constructor created and gave to its timers, not a `Box` rebuilt from it after the timers were started (a second
// pointer lineage for the session's life). The unsound part is a Stacked Borrows retag that no run-time check sees;
// this test pins the shape of the fix (the return type). The SB evidence is the model case pair ctor_roundtrip /
// ctor_raw (docs/audit/batches/A106/BUG-100-miri-model.rs).
fn returns<R: 'static, A, B>(_: fn(A, B) -> R) -> TypeId {
    TypeId::of::<R>()
}
fn returns4<R: 'static, A, B, C, D>(_: fn(A, B, C, D) -> R) -> TypeId {
    TypeId::of::<R>()
}

#[test]
fn bug101_constructor_returns_the_raw_session_pointer() {
    let raw = TypeId::of::<*mut tr_session>();
    assert!(
        returns::<_, &[u8], &tr_variant>(tr_session::new) == raw,
        "tr_session::new does not return the constructor's raw pointer"
    );
    assert!(
        returns4::<_, &[u8], &tr_variant, tr_rpc_func, *mut std::ffi::c_void>(
            tr_session::new_with_rpc_func
        ) == raw,
        "tr_session::new_with_rpc_func does not return the constructor's raw pointer"
    );
}

// BUG-102 (DEV session.621): every done function that web_'s drop posts to the session thread on the close deadline
// exit runs before tr_sessionClose drops the first member. Hook H1 (session::close_hooks, test builds only) runs on the
// closer right before the first member drop. Each test registers it directly before tr_sessionClose.
// A server that accepts and never answers keeps the fetch running past the close deadline (1 s; the web's own deadline
// is 10 s), so the done function is posted only by the curl thread's last turn inside web_'s drop.
fn silent_server() -> (TcpListener, Vec<u8>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!(
        "http://127.0.0.1:{}/",
        listener.local_addr().unwrap().port()
    )
    .into_bytes();
    (listener, url)
}
// the accepted stream is kept open by the caller until after the close (no EOF for curl: the deadline exit)
fn accept_within(listener: &TcpListener, d: Duration) -> TcpStream {
    let t0 = Instant::now();
    loop {
        match listener.accept() {
            Ok((c, _)) => return c,
            Err(_) => {
                assert!(t0.elapsed() < d, "the fetch never connected");
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }
}

#[derive(Default)]
struct LateDone {
    calls: AtomicUsize,
    thread: Mutex<Option<ThreadId>>,
    did_timeout: AtomicBool,
    // H1 fired (the closer started the member drops) while the done function ran
    dropped_during_done: AtomicBool,
    // the nested fetch's done function ran (T4)
    refetch_done_ran: AtomicBool,
}

#[derive(Clone, Copy, PartialEq)]
enum Late {
    Record,
    Refetch,
    Panic,
}

// Starts a fetch to a silent server from the session thread; its done function records into `rec` and then waits up to
// 2 s for H1's message (T3, T4). T4 then refetches; T5 panics instead. Returns the session thread id and the open stream.
fn start_late_fetch(
    session: *mut tr_session,
    rec: &Arc<LateDone>,
    hk_rx: mpsc::Receiver<()>,
    late: Late,
) -> (ThreadId, TcpStream) {
    let (listener, url) = silent_server();
    let sp = SessionPtr::new(session);
    let r2 = rec.clone();
    let url2 = url.clone();
    let (sid_tx, sid_rx) = mpsc::channel::<ThreadId>();
    let done = move |r: &tr_web__FetchResponse| {
        r2.calls.fetch_add(1, Ordering::SeqCst);
        *r2.thread.lock().unwrap() = Some(std::thread::current().id());
        r2.did_timeout.store(r.did_timeout, Ordering::SeqCst);
        if late == Late::Panic {
            panic!("bug102-T5");
        }
        if hk_rx.recv_timeout(Duration::from_secs(2)).is_ok() {
            r2.dropped_during_done.store(true, Ordering::SeqCst);
        }
        if late == Late::Refetch {
            // a timing margin, not a hook: on the base the closer finishes web_'s drop meanwhile
            std::thread::sleep(Duration::from_millis(300));
            let r3 = r2.clone();
            let again = tr_web__FetchOptions::with_closure(
                &url2,
                move |_: &tr_web__FetchResponse| r3.refetch_done_ran.store(true, Ordering::SeqCst),
                seconds(30),
            );
            // SAFETY: on the session thread, inside a done function; the session is live until the closer frees it,
            // which (after BUG-102) waits for this function to return (on the base it does not: the bug under test)
            unsafe { tr_sessionFetch(sp.get(), again) };
        }
    };
    let opts = tr_web__FetchOptions::with_closure(&url, done, seconds(30));
    // SAFETY: session is the live session of the fixture; the closure runs on the session thread
    unsafe {
        tr_session::run_in_session_thread(
            session,
            move || {
                let _ = sid_tx.send(std::thread::current().id());
                // SAFETY: on the session thread, with the live session
                unsafe { tr_sessionFetch(sp.get(), opts) };
            },
            (),
        )
    };
    let sid = sid_rx
        .recv_timeout(Duration::from_secs(10))
        .expect("session thread did not run the closure");
    (sid, accept_within(&listener, Duration::from_secs(10)))
}

// T3: fails on the base deterministically: there `done` is posted only inside web_'s drop on the closer, which follows H1,
// so H1's message is always waiting when `done` runs.
TEST_F!(
    SessionTest,
    bug102_late_done_runs_before_member_drops,
    |this| {
        let session = this.session_;
        this.session_ = std::ptr::null_mut();
        let rec = Arc::new(LateDone::default());
        let (hk_tx, hk_rx) = mpsc::channel::<()>();
        let (sid, _conn) = start_late_fetch(session, &rec, hk_rx, Late::Record);
        close_hooks::set(session as usize, move || {
            // ignored when `done` has already returned and dropped the receiver (the fixed order)
            let _ = hk_tx.send(());
        });
        // SAFETY: the session is live and this is not the session thread
        unsafe { tr_sessionClose(session, 1) };
        assert_eq!(
            rec.calls.load(Ordering::SeqCst),
            1,
            "done did not run exactly once"
        );
        assert_eq!(
            *rec.thread.lock().unwrap(),
            Some(sid),
            "done did not run on the session thread"
        );
        assert!(
            rec.did_timeout.load(Ordering::SeqCst),
            "done did not see the deadline timeout"
        );
        assert!(
            !rec.dropped_during_done.load(Ordering::SeqCst),
            "tr_sessionClose started dropping the members while a late done function ran"
        );
    }
);

// T4 (container only: on the base the nested fetch reads the freed tr_web behind web_'s dangling Some, a use after free
// that ASan reports): the refetch runs whatever H1's wait returned; after the fix web_ is already None, so it is a no-op.
TEST_F!(
    #[cfg(target_os = "linux")]
    SessionTest,
    bug102_late_refetch_after_web_drop_is_a_no_op,
    |this| {
        let session = this.session_;
        this.session_ = std::ptr::null_mut();
        let rec = Arc::new(LateDone::default());
        let (hk_tx, hk_rx) = mpsc::channel::<()>();
        let (_sid, _conn) = start_late_fetch(session, &rec, hk_rx, Late::Refetch);
        close_hooks::set(session as usize, move || {
            let _ = hk_tx.send(());
        });
        // SAFETY: the session is live and this is not the session thread
        unsafe { tr_sessionClose(session, 1) };
        assert_eq!(
            rec.calls.load(Ordering::SeqCst),
            1,
            "done did not run exactly once"
        );
        assert!(
            !rec.dropped_during_done.load(Ordering::SeqCst),
            "members dropped while done ran"
        );
        assert!(
            !rec.refetch_done_ran.load(Ordering::SeqCst),
            "the late refetch ran (web_ still present)"
        );
    }
);

// T5 (container only: a panic on the session thread): a late done function that panics still releases the close (the
// guard sets the promise when the queued closure is dropped unrun), and the panic comes back from tr_sessionClose. Does
// not fail on the base (the promise was set inline there); it guards the mutation "promise closure without the guard",
// which never returns. Expected time about 7 s (1 s close deadline, at most 1.1 s web join, 5 s wait for the panicked
// session thread at its join), more under ASan; the bound is 60 s: a hang is unbounded, so any finite bound well above
// the expected time catches it, and 60 s leaves room for a loaded or sanitized run without hiding the hang.
TEST_F!(
    #[cfg(target_os = "linux")]
    SessionTest,
    bug102_panicking_late_done_still_releases_close,
    |this| {
        let session = this.session_;
        this.session_ = std::ptr::null_mut();
        let rec = Arc::new(LateDone::default());
        let (_hk_tx, hk_rx) = mpsc::channel::<()>();
        let (_sid, _conn) = start_late_fetch(session, &rec, hk_rx, Late::Panic);
        let sp = SessionPtr::new(session);
        let (tx, rx) = mpsc::channel::<Result<(), String>>();
        let closer = std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                // SAFETY: the session is live and this is not the session thread
                unsafe { tr_sessionClose(sp.get(), 1) }
            }));
            let _ = tx.send(r.map_err(|p| {
                p.downcast_ref::<&str>()
                    .map(|s| s.to_string())
                    .or_else(|| p.downcast_ref::<String>().cloned())
                    .unwrap_or_default()
            }));
        });
        let r = rx
            .recv_timeout(Duration::from_secs(60))
            .expect("tr_sessionClose hung after a late done function panicked");
        closer.join().unwrap();
        assert_eq!(
            rec.calls.load(Ordering::SeqCst),
            1,
            "done did not run exactly once"
        );
        assert_eq!(
            r,
            Err("bug102-T5".to_string()),
            "the session thread's panic did not reach tr_sessionClose"
        );
    }
);

// F-102a (DEV session.622, UB-torrent-002): a torrent-add by URL whose fetch completes (200) after the close began
// neither adds a torrent nor panics, and the rpc caller gets an error. Upstream: onMetadataFetched (rpcimpl.cc:1705-1708)
// -> add_torrent_impl -> tr_torrentNew -> tr_torrent::init -> `session->announcer_->addTorrent` (torrent.cc:1029), a null
// dereference once closeImplPart2 reset announcer_; before that tail it adds a torrent that closeImplPart1's free loop
// has already passed (never freed; its session-thread work can run behind the close promise). Container only: on the
// base the session thread panics, or the late torrent outlives the session's members.
// A minimal valid metainfo: one 1-byte file, one piece.
const F102A_TORRENT: &[u8] =
    b"d4:infod6:lengthi1e4:name1:a12:piece lengthi16384e6:pieces20:AAAAAAAAAAAAAAAAAAAAee";

// On the session thread: requeues itself until closeImplPart1 has set is_closing_ (Part1 is queued ahead of a requeue),
// then releases the metainfo server once. Reads no session memory but that flag, on the session thread.
fn release_when_closing(sp: SessionPtr<tr_session>, go: mpsc::Sender<()>) {
    // SAFETY: only the registry key; the closure runs on the session thread of the live session
    unsafe {
        tr_session::queue_session_thread(sp.get(), move || {
            // SAFETY: on the session thread, which is the only writer of is_closing_; the session is live: this closure
            // runs only if it was queued before the close guard (a later requeue is refused, session_thread.017), and
            // tr_sessionClose drops no member before the guard has run. Its order against closeImplPart2's tail is not
            // enforced and need not be
            if unsafe { (*sp.get()).is_closing_ } {
                let _ = go.send(());
            } else {
                std::thread::sleep(Duration::from_millis(1));
                release_when_closing(sp, go);
            }
        })
    };
}

TEST_F!(
    #[cfg(target_os = "linux")]
    SessionTest,
    f102a_torrent_add_fetched_after_close_began_adds_nothing,
    |this| {
        use std::io::{Read, Write};
        let session = this.session_;
        this.session_ = std::ptr::null_mut();
        let sp = SessionPtr::new(session);
        // the metainfo server: accepts, reads the request, then answers 200 with the metainfo only when released
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let (accepted_tx, accepted_rx) = mpsc::channel::<()>();
        let (go_tx, go_rx) = mpsc::channel::<()>();
        let server = std::thread::spawn(move || {
            let (mut c, _) = listener.accept().unwrap();
            c.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
            let mut req = Vec::new();
            let mut buf = [0u8; 1024];
            while !req.windows(4).any(|w| w == b"\r\n\r\n") {
                match c.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => req.extend_from_slice(&buf[..n]),
                }
            }
            let _ = accepted_tx.send(());
            if go_rx.recv_timeout(Duration::from_secs(30)).is_ok() {
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/x-bittorrent\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    F102A_TORRENT.len()
                );
                let _ = c.write_all(head.as_bytes());
                let _ = c.write_all(F102A_TORRENT);
                let _ = c.flush();
            }
        });

        // the rpc response and the torrent count, recorded by the response callback (on the session thread)
        let resp: Arc<Mutex<Option<(String, usize)>>> = Default::default();
        let r2 = resp.clone();
        let req = format!(
            r#"{{"jsonrpc":"2.0","method":"torrent_add","params":{{"filename":"http://127.0.0.1:{port}/f102a.torrent","paused":true}},"id":1}}"#
        );
        // SAFETY: `session` is the live session of this test (moved unsafe: the callee became `unsafe fn`, RS-18)
        unsafe {
            tr_rpc_request_exec__2(
                session,
                req.as_bytes(),
                Some(Box::new(move |s: *mut tr_session, v: tr_variant| {
                    let mut serde_tmp = tr_variant_serde::json();
                    let serde = serde_tmp.inplace();
                    // SAFETY: the callback runs on the session thread with the live session; torrents_ is read by place
                    let n = unsafe { (*s).torrents_.size() };
                    *r2.lock().unwrap() =
                        Some((String::from_utf8_lossy(&serde.to_string(&v)).to_string(), n));
                })),
            )
        };
        accepted_rx
            .recv_timeout(Duration::from_secs(10))
            .expect("the metainfo fetch never reached the server");
        release_when_closing(sp, go_tx);
        let (h1_tx, h1_rx) = mpsc::channel::<usize>();
        close_hooks::set(session as usize, move || {
            // SAFETY: H1 runs on the closer before the first member drop; after BUG-102 no other thread touches the
            // session then (curl thread joined, the session thread idle), so torrents_ is read by place without a race
            let _ = h1_tx.send(unsafe { (*sp.get()).torrents_.size() });
        });
        let closed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            // SAFETY: the session is live and this is not the session thread
            unsafe { tr_sessionClose(session, 10) }
        }));
        server.join().unwrap();
        assert!(
            closed.is_ok(),
            "tr_sessionClose re-raised a session-thread panic (late torrent add)"
        );
        assert_eq!(
            h1_rx.try_recv().ok(),
            Some(0),
            "a torrent was added after the close began"
        );
        let (text, n) = resp
            .lock()
            .unwrap()
            .clone()
            .expect("the torrent_add response never came");
        assert_eq!(n, 0, "a torrent was added after the close began: {text}");
        assert!(!text.contains("torrent_added"), "{text}");
        assert!(
            text.contains("\"error\""),
            "the rpc caller got no error: {text}"
        );
    }
);
