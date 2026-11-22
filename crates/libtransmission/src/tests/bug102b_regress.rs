// BUG-102 closed flag (cell A106; not translated from upstream; no line format, no ledger row). Design:
// docs/audit/batches/A106/BUG-102-closed-flag-addendum.md, review BUG-102-closed-flag-addendum-review.md.
// - T6: work that a late done function queues after the close guard is refused (dropped unrun on the session thread,
//   before the close promise), not run while tr_sessionClose drops the members.
// - T7: the registry entry closed by post_final refuses later posts and runs from other threads; run on the loop
//   thread stays inline.
// - T8: tr_sessionLoadTorrents whose post is refused returns the empty result at once instead of waiting forever.
// T6 and T8 are Linux only (container); their helpers are unused elsewhere.
#![cfg_attr(not(target_os = "linux"), allow(unused_imports, dead_code))]
use super::test_fixtures::*;
use crate::session::*;
use crate::session_thread::*;
use crate::shim::gtest::*;
use crate::shim::*;
use crate::timer::*;
use crate::torrent_ctor::*;
use crate::web::*;
use crate::TEST_F;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::ThreadId;
use std::time::{Duration, Instant};

// Copied from bug102_regress.rs (private there). A server that accepts and never answers keeps the fetch running past
// the close deadline (1 s), so the done function is posted only by the curl thread's last turn inside web_'s drop.
#[cfg(target_os = "linux")]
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
#[cfg(target_os = "linux")]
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

// Sends the dropping thread and a sequence number (shared with H1) when dropped.
#[cfg(target_os = "linux")]
struct Probe {
    seq: Arc<AtomicUsize>,
    tx: mpsc::Sender<(ThreadId, usize)>,
}
#[cfg(target_os = "linux")]
impl Drop for Probe {
    fn drop(&mut self) {
        let _ = self.tx.send((
            std::thread::current().id(),
            self.seq.fetch_add(1, Ordering::SeqCst),
        ));
    }
}

// the placeholder that mem::replace leaves in timer_maker_ until the wrapper is stored; makes no timers
#[cfg(target_os = "linux")]
struct NoTimerMaker;
#[cfg(target_os = "linux")]
impl TimerMaker for NoTimerMaker {
    fn create(&self) -> Option<Box<dyn Timer>> {
        None
    }
}

// T6: wraps the session's timer maker. `timer_maker_` is declared right after `settings_` in tr_session, so when the
// closer's member drops reach it, `settings_` is already dropped: its Drop tells a late closure (base only) that a
// read of settings_ now reads freed memory, with no timing margin.
#[cfg(target_os = "linux")]
struct DropSignalTimerMaker {
    inner: Box<dyn TimerMaker>,
    tx: mpsc::Sender<()>,
}
#[cfg(target_os = "linux")]
impl TimerMaker for DropSignalTimerMaker {
    fn create(&self) -> Option<Box<dyn Timer>> {
        self.inner.create()
    }
}
#[cfg(target_os = "linux")]
impl Drop for DropSignalTimerMaker {
    fn drop(&mut self) {
        let _ = self.tx.send(());
    }
}

#[cfg(target_os = "linux")]
#[derive(Default)]
struct T6Rec {
    calls: AtomicUsize,
    thread: Mutex<Option<ThreadId>>,
    did_timeout: AtomicBool,
    // the work W that the done function queued ran
    w_ran: AtomicBool,
    // H1 fired (the closer started the member drops) while W ran
    during_drops: AtomicBool,
    // H1's sequence number
    h1_at: Mutex<Option<usize>>,
}

// T6 (container only: on the base W reads freed memory, which ASan reports). A fetch to a silent server from the
// session thread; its done function C runs late (posted by the curl thread inside web_'s drop) and queues W. W records
// that it ran, waits up to 2 s for H1, waits up to 4 s for the closer's drop of timer_maker_ (so settings_ is already
// dropped), then reads one byte of settings_.download_dir's heap buffer.
// Base (the guard queued by a plain post): W lands in the fresh queue behind the guard and runs after the promise. The
// sure failure is the assertion `!w_ran` (and `!during_drops`), in a plain run and under ASan alike; under ASan the
// read is a heap-use-after-free that aborts the run before the assertions (no timing margin: W reads only after the
// timer maker's drop signal). The closer's session_thread_ drop waits for W (Deadline 5 s, then join), so the test ends.
// Fixed: post_final closed the entry when it queued the guard, so C's post of W is refused and W (with its probe) is
// dropped unrun on the session thread inside C, before the guard sets the promise and so before H1.
// Mutations killed: M1 (post_final without closing the entry) and M2 (the entry closed by the guard closure's body):
// in both W is accepted, runs after H1, and `!w_ran` fails.
TEST_F!(
    #[cfg(target_os = "linux")]
    SessionTest,
    bug102b_late_callback_post_is_refused_after_close,
    |this| {
        let session = this.session_;
        this.session_ = std::ptr::null_mut();
        let sp = SessionPtr::new(session);
        let seq = Arc::new(AtomicUsize::new(0));
        let rec = Arc::new(T6Rec::default());
        let (hk_tx, hk_rx) = mpsc::channel::<()>();
        let (td_tx, td_rx) = mpsc::channel::<()>();
        let (probe_tx, probe_rx) = mpsc::channel::<(ThreadId, usize)>();

        // the timer maker wrapper, installed on the session thread
        let (ack_tx, ack_rx) = mpsc::channel::<ThreadId>();
        // SAFETY: session is the live session of the fixture; the closure runs on its session thread
        unsafe {
            tr_session::run_in_session_thread(
                session,
                move || {
                    // SAFETY: on the session thread, the only user of timer_maker_ (the test thread waits on ack_rx),
                    // with the live session; mem::replace keeps a valid owned Box in the field at every step; the old
                    // maker moves into the wrapper whole (its heap object keeps its address, which tr_peerMgr holds)
                    unsafe {
                        let tm = &mut (*sp.get()).timer_maker_;
                        let inner = std::mem::replace(tm, Box::new(NoTimerMaker));
                        *tm = Box::new(DropSignalTimerMaker { inner, tx: td_tx });
                    }
                    let _ = ack_tx.send(std::thread::current().id());
                },
                (),
            )
        };
        let sid = ack_rx
            .recv_timeout(Duration::from_secs(10))
            .expect("session thread did not run the closure");

        // the late fetch: C queues W
        let (listener, url) = silent_server();
        let r2 = rec.clone();
        let mut w_parts = Some((
            Probe {
                seq: seq.clone(),
                tx: probe_tx,
            },
            hk_rx,
            td_rx,
            rec.clone(),
        ));
        let done = move |r: &tr_web__FetchResponse| {
            r2.calls.fetch_add(1, Ordering::SeqCst);
            *r2.thread.lock().unwrap() = Some(std::thread::current().id());
            r2.did_timeout.store(r.did_timeout, Ordering::SeqCst);
            let Some((probe, hk_rx, td_rx, rw)) = w_parts.take() else {
                return;
            };
            let w = move || {
                let _probe = probe;
                rw.w_ran.store(true, Ordering::SeqCst);
                if hk_rx.recv_timeout(Duration::from_secs(2)).is_ok() {
                    rw.during_drops.store(true, Ordering::SeqCst);
                }
                // the closer has dropped settings_ once timer_maker_'s drop signals (base only; never reached fixed)
                let _ = td_rx.recv_timeout(Duration::from_secs(4));
                // SAFETY: not sound on the base, by design: this is the use after free under test (container only).
                // After the fix W is refused and never runs, so this read never happens
                let b = unsafe {
                    let dir = std::ptr::addr_of!((*sp.get()).settings_.download_dir);
                    if (*dir).is_empty() {
                        0
                    } else {
                        std::ptr::read_volatile((*dir).as_ptr())
                    }
                };
                std::hint::black_box(b);
            };
            // SAFETY: the pointer is only the session loop registry key (session.616); on the session thread
            unsafe { tr_session::queue_session_thread(sp.get(), w) };
        };
        let opts = tr_web__FetchOptions::with_closure(&url, done, seconds(30));
        // SAFETY: session is the live session of the fixture; the closure runs on the session thread
        unsafe {
            tr_session::run_in_session_thread(
                session,
                // SAFETY: on the session thread, with the live session
                move || unsafe { tr_sessionFetch(sp.get(), opts) },
                (),
            )
        };
        let _conn = accept_within(&listener, Duration::from_secs(10));
        let (s2, r3) = (seq.clone(), rec.clone());
        close_hooks::set(session as usize, move || {
            *r3.h1_at.lock().unwrap() = Some(s2.fetch_add(1, Ordering::SeqCst));
            // ignored once W was dropped (the fixed order)
            let _ = hk_tx.send(());
        });
        // SAFETY: the session is live and this is not the session thread
        unsafe { tr_sessionClose(session, 1) };

        assert!(
            !rec.w_ran.load(Ordering::SeqCst),
            "work queued by a late done function ran after the close promise"
        );
        assert!(
            !rec.during_drops.load(Ordering::SeqCst),
            "work queued by a late done function ran while tr_sessionClose dropped the members"
        );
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
        let (pt, pseq) = probe_rx
            .recv_timeout(Duration::from_secs(10))
            .expect("the queued work was never dropped");
        assert!(
            probe_rx.try_recv().is_err(),
            "the queued work was dropped twice"
        );
        assert_eq!(
            pt, sid,
            "the refused work was not dropped on the session thread"
        );
        let h1 = rec.h1_at.lock().unwrap().expect("H1 did not run");
        assert!(
            pseq < h1,
            "the refused work was dropped after the close promise (probe {pseq}, H1 {h1})"
        );
    }
);

// T7 (portable): post_final queues its closure and closes the registry entry under one lock. Later post, run from
// another thread and post_final calls are refused and drop their closure on the posting thread, unrun; on the loop
// thread run stays inline; everything queued before the final post runs, in order.
struct T7Probe {
    name: &'static str,
    ran: bool,
    seq: Arc<AtomicUsize>,
    tx: mpsc::Sender<(&'static str, bool, ThreadId, usize)>,
}
impl Drop for T7Probe {
    fn drop(&mut self) {
        let _ = self.tx.send((
            self.name,
            self.ran,
            std::thread::current().id(),
            self.seq.fetch_add(1, Ordering::SeqCst),
        ));
    }
}
fn t7_closure(mut p: T7Probe) -> tr_session_thread_impl__callback {
    Box::new(move || {
        p.ran = true;
        drop(p);
    })
}

#[test]
fn bug102b_post_final_refuses_later_posts() {
    const WAIT: Duration = Duration::from_secs(10);
    // a fake session address from a live Box: unique while the test runs (tests run in parallel)
    let fake = Box::new(0u64);
    let addr = &*fake as *const u64 as usize;
    let st = tr_session_thread_impl::new();
    st.register_session_loop(addr, Arc::new(RecursiveMutex::new()));
    let main_id = std::thread::current().id();
    let seq = Arc::new(AtomicUsize::new(0));
    let (tx, rx) = mpsc::channel();
    let probe = |name: &'static str| T7Probe {
        name,
        ran: false,
        seq: seq.clone(),
        tx: tx.clone(),
    };

    assert!(
        SessionLoops::post(addr, t7_closure(probe("A"))),
        "post A before the final post was refused"
    );
    // F: the final post; inside it (on the loop thread, after the close) run is inline and post is refused
    let (ftx, frx) = mpsc::channel::<(bool, bool)>();
    let (mut pf, pin, ppost) = (probe("F"), probe("F-run"), probe("F-post"));
    let f: tr_session_thread_impl__callback = Box::new(move || {
        pf.ran = true;
        let inline = SessionLoops::run(addr, t7_closure(pin));
        let posted = SessionLoops::post(addr, t7_closure(ppost));
        let _ = ftx.send((inline, posted));
        drop(pf);
    });
    assert!(
        SessionLoops::post_final(addr, f),
        "the final post was refused"
    );
    assert!(
        !SessionLoops::post(addr, t7_closure(probe("B"))),
        "a post after the final post was accepted"
    );
    let pb2 = probe("B2");
    let (b2_ok, b2_id) = std::thread::spawn(move || {
        (
            SessionLoops::run(addr, t7_closure(pb2)),
            std::thread::current().id(),
        )
    })
    .join()
    .unwrap();
    assert!(
        !b2_ok,
        "a run from another thread after the final post was accepted"
    );
    assert!(
        !SessionLoops::post_final(addr, t7_closure(probe("G"))),
        "a second final post was accepted"
    );
    assert_eq!(
        frx.recv_timeout(WAIT).unwrap(),
        (true, false),
        "on the loop thread after the close: (run inline, post refused)"
    );

    let mut got = std::collections::HashMap::new();
    for _ in 0..7 {
        let (name, ran, id, n) = rx.recv_timeout(WAIT).expect("a probe was never dropped");
        assert!(
            got.insert(name, (ran, id, n)).is_none(),
            "probe {name} dropped twice"
        );
    }
    let loop_id = got["A"].1;
    assert_ne!(loop_id, main_id);
    assert!(got["A"].0, "A did not run");
    assert_eq!(
        (got["F"].0, got["F"].1),
        (true, loop_id),
        "F did not run on the loop thread"
    );
    assert!(
        got["A"].2 < got["F"].2,
        "A did not run before the final post"
    );
    assert_eq!(
        (got["F-run"].0, got["F-run"].1),
        (true, loop_id),
        "run on the loop thread was not inline"
    );
    assert_eq!(
        (got["F-post"].0, got["F-post"].1),
        (false, loop_id),
        "a refused post on the loop thread"
    );
    assert_eq!(
        (got["B"].0, got["B"].1),
        (false, main_id),
        "B was not dropped unrun on the posting thread"
    );
    assert_eq!(
        (got["B2"].0, got["B2"].1),
        (false, b2_id),
        "B2 was not dropped unrun on its thread"
    );
    assert_eq!(
        (got["G"].0, got["G"].1),
        (false, main_id),
        "G was not dropped unrun on the posting thread"
    );
    drop(st);
    assert!(
        rx.recv_timeout(Duration::from_millis(100)).is_err(),
        "an extra probe"
    );
    drop(fake);
}

// T8 (container only: on the closed-flag commit without the fix the helper thread hangs forever). H1 runs after the
// final guard, so the session loop refuses every post from another thread. A helper thread started by H1 calls
// tr_sessionLoadTorrents; it must return the empty result at once. H1 waits at most 5 s (no assert in the hook) and
// the session stays live meanwhile (H1 runs before the first member drop).
// A minimal valid metainfo: one 1-byte file, one piece.
#[cfg(target_os = "linux")]
const T8_TORRENT: &[u8] =
    b"d4:infod6:lengthi1e4:name1:b12:piece lengthi16384e6:pieces20:BBBBBBBBBBBBBBBBBBBBee";

TEST_F!(
    #[cfg(target_os = "linux")]
    SessionTest,
    bug102b_load_torrents_after_final_guard_returns_empty,
    |this| {
        let session = this.session_;
        this.session_ = std::ptr::null_mut();
        // SAFETY: the fixture's live session; read before the close, the session thread is idle
        let dir = unsafe { (*session).torrentDir().clone() };
        let dir = String::from_utf8(dir).unwrap();
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(format!("{dir}/bug102b.torrent"), T8_TORRENT).unwrap();
        // SAFETY: the fixture's live session
        let ctor = Box::into_raw(tr_ctorNew(unsafe { &*session }));
        let (sp, cp) = (SessionPtr::new(session), SessionPtr::new(ctor));
        let outcome: Arc<Mutex<Option<Result<usize, mpsc::RecvTimeoutError>>>> = Default::default();
        let o2 = outcome.clone();
        close_hooks::set(session as usize, move || {
            let (tx, rx) = mpsc::channel::<usize>();
            std::thread::spawn(move || {
                // SAFETY: the session is live (H1 runs before the first member drop and waits for this result up to
                // 5 s); the ctor is live and used by this call only
                let n = unsafe { tr_sessionLoadTorrents(sp.get(), cp.get()) };
                // SAFETY: the load returned, so nothing else holds the ctor (freed only on this path)
                tr_ctorFree(unsafe { Box::from_raw(cp.get()) });
                let _ = tx.send(n);
            });
            *o2.lock().unwrap() = Some(rx.recv_timeout(Duration::from_secs(5)));
        });
        // SAFETY: the session is live and this is not the session thread
        unsafe { tr_sessionClose(session, 1) };
        assert_eq!(
            *outcome.lock().unwrap(),
            Some(Ok(0)),
            "tr_sessionLoadTorrents after the final guard did not return the empty result within 5 s"
        );
    }
);
