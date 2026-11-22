// The session's drop sequence (cell A106; not translated from upstream; no line format, no ledger row). Design:
// docs/audit/batches/A106/BUG-100-101-102-drop-design.md, review BUG-100-101-102-drop-review.md.
// - BUG-101: the constructor returns the raw pointer its timers hold (no Box round trip after the timers started).
// - BUG-102: late done functions run on the session thread before tr_sessionClose drops the first member.
use super::test_fixtures::*;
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
        returns4::<_, &[u8], &tr_variant, tr_rpc_func, *mut std::ffi::c_void>(tr_session::new_with_rpc_func) == raw,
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
    let url = format!("http://127.0.0.1:{}/", listener.local_addr().unwrap().port()).into_bytes();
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
TEST_F!(SessionTest, bug102_late_done_runs_before_member_drops, |this| {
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
    assert_eq!(rec.calls.load(Ordering::SeqCst), 1, "done did not run exactly once");
    assert_eq!(*rec.thread.lock().unwrap(), Some(sid), "done did not run on the session thread");
    assert!(rec.did_timeout.load(Ordering::SeqCst), "done did not see the deadline timeout");
    assert!(
        !rec.dropped_during_done.load(Ordering::SeqCst),
        "tr_sessionClose started dropping the members while a late done function ran"
    );
});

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
        assert_eq!(rec.calls.load(Ordering::SeqCst), 1, "done did not run exactly once");
        assert!(!rec.dropped_during_done.load(Ordering::SeqCst), "members dropped while done ran");
        assert!(!rec.refetch_done_ran.load(Ordering::SeqCst), "the late refetch ran (web_ still present)");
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
        assert_eq!(rec.calls.load(Ordering::SeqCst), 1, "done did not run exactly once");
        assert_eq!(r, Err("bug102-T5".to_string()), "the session thread's panic did not reach tr_sessionClose");
    }
);
