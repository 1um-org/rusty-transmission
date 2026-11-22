// RW-31f S0 golden cases L1-L10 (D-697, D-10600; design docs/audit/batches/C100/RW-31f-design.md sec. 3.2): the loop
// control flow of the libevent subset that the 1:1 tests, the daemon and difftest call (event.c event_base_loop
// 1923-2025, event_base_once 2051-2110, event_loopexit_cb 1830-1833, libevent 2.1.12 as vendored in
// upstream/third-party/libevent). Written and passing on the old driver first; the Rust loop must pass them unmodified.
// This file never changes: an instance (rw31f_golden.rs) supplies the API through `super::ev`. Each case runs on its
// own thread under `watchdog`, so a case that hangs fails by its time limit instead of hanging the run. Bases are made
// after tr_evthread_init (locking on, as the session and the daemon; timer_test.rs:47-50). Deadlines are scaled by
// TR_TEST_DEADLINE_SCALE (k). Mutation that kills each case: docs/audit/batches/C100/S0-goldens.md.
use super::ev::*;
use crate::tests::test_fixtures::test_deadline_scale;
use std::ffi::{c_int, c_short, c_void};
use std::io::{Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

// ---- harness (shared with rw31f_thread_cases.rs) ----

// TR_TEST_DEADLINE_SCALE
pub(super) fn k() -> u32 {
    test_deadline_scale()
}
// a deadline of msec * k
pub(super) fn deadline_ms(msec: u64) -> Duration {
    Duration::from_millis(msec * u64::from(k()))
}
/// Runs `case` on its own thread with the test thread as the watchdog: a case that has not ended after `limit` fails
/// the test, and its thread (with whatever it holds) is left behind so that the run goes on. A panic of the case is
/// the test's panic.
pub(super) fn watchdog(name: &str, limit: Duration, case: impl FnOnce() + Send + 'static) {
    let (tx, rx) = mpsc::channel::<()>();
    let case_thread = std::thread::Builder::new()
        .name(format!("rw31f-{name}"))
        .spawn(move || {
            case();
            let _ = tx.send(());
        })
        .expect("spawn the case thread");
    match rx.recv_timeout(limit) {
        Err(mpsc::RecvTimeoutError::Timeout) => {
            panic!(
                "RW-31f watchdog: {name} did not end within {limit:?} (its thread is left behind)"
            )
        }
        Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => {
            if let Err(p) = case_thread.join() {
                std::panic::resume_unwind(p);
            }
        }
    }
}
/// Polls `test` every millisecond until it holds or `limit` has passed; returns the last value.
pub(super) fn wait_until(limit: Duration, mut test: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + limit;
    loop {
        if test() {
            return true;
        }
        if Instant::now() > end {
            return false;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}
// a connected non-blocking socket pair (regress.c basic_test_setup)
pub(super) fn pair() -> (Arc<UnixStream>, Arc<UnixStream>) {
    let (a, b) = UnixStream::pair().expect("socketpair");
    a.set_nonblocking(true).unwrap();
    b.set_nonblocking(true).unwrap();
    (Arc::new(a), Arc::new(b))
}
// reads what is readable now
pub(super) fn drain(s: &UnixStream) {
    let mut buf = [0u8; 64];
    while matches!((&*s).read(&mut buf), Ok(n) if n > 0) {}
}

type Log = Arc<Mutex<Vec<&'static str>>>;
fn new_log() -> Log {
    Arc::new(Mutex::new(Vec::new()))
}
fn logged(log: &Log) -> Vec<&'static str> {
    log.lock().unwrap().clone()
}
/// The argument of `on_ctx`: the callback appends `name` to `log`, then runs `then`.
struct Ctx {
    name: &'static str,
    log: Log,
    then: Box<dyn Fn() + Send + Sync>,
}
fn ctx(name: &'static str, log: &Log, then: impl Fn() + Send + Sync + 'static) -> Box<Ctx> {
    Box::new(Ctx {
        name,
        log: Arc::clone(log),
        then: Box::new(then),
    })
}
fn arg_of(c: &Ctx) -> *mut c_void {
    c as *const Ctx as *mut c_void
}
// SAFETY: arg is a Ctx made by `ctx` that the calling case keeps alive until its event is freed (or the base has run
// the once event); it is only read here.
unsafe extern "C" fn on_ctx(_fd: c_int, _what: c_short, arg: *mut c_void) {
    let c = &*(arg as *const Ctx);
    c.log.lock().unwrap().push(c.name);
    (c.then)();
}

// ---- the libevent calls (one unsafe block each) ----

// a fresh base with libevent locking on (tr_session_thread::tr_evthread_init first, as timer_test.rs:47-50)
fn new_base() -> *mut event_base {
    <dyn crate::session_thread::tr_session_thread>::tr_evthread_init();
    // SAFETY: event_base_new takes no arguments; the case owns the new base and frees it with free_base.
    let base = unsafe { event_base_new() };
    assert!(!base.is_null(), "event_base_new");
    base
}
fn free_base(base: *mut event_base) {
    // SAFETY: base is the case's live base; its events were freed before.
    unsafe { event_base_free(base) };
}
// event_base_loop(base, flags)
fn run(base: *mut event_base, flags: u32) -> i32 {
    // SAFETY: base is the case's live base.
    unsafe { event_base_loop(base, flags as c_int) }
}
// event_new(base, fd, what, on_ctx, c): fd -1 for a timer or a plain activatable event
fn new_event(base: *mut event_base, fd: i32, what: u32, c: &Ctx) -> *mut event {
    // SAFETY: base is the case's live base; c outlives the event (see on_ctx).
    let ev = unsafe { event_new(base, fd, what as c_short, Some(on_ctx), arg_of(c)) };
    assert!(!ev.is_null(), "event_new");
    ev
}
// event_add(ev, tv): None adds with no timeout
fn add(ev: *mut event, tv: Option<Duration>) -> i32 {
    let tv = tv.map(|d| timeval {
        tv_sec: d.as_secs() as _,
        tv_usec: d.subsec_micros() as _,
    });
    let p = tv
        .as_ref()
        .map_or(std::ptr::null(), |t| t as *const timeval);
    // SAFETY: ev is a live event of the case; tv (when given) outlives the call.
    unsafe { event_add(ev, p) }
}
// event_active(ev, 0, 0)
fn activate(ev: *mut event) {
    // SAFETY: ev is a live event of the case.
    unsafe { event_active(ev, 0, 0) };
}
// event_del(ev) (blocking form: waits for a callback of ev that runs on another thread)
fn del(ev: *mut event) -> i32 {
    // SAFETY: ev is a live event of the case.
    unsafe { event_del(ev) }
}
fn free_event(ev: *mut event) {
    // SAFETY: ev is a live event of the case, not used after this call.
    unsafe { event_free(ev) };
}
// event_base_loopexit(base, NULL)
fn loopexit(base: *mut event_base) -> i32 {
    // SAFETY: base is a live base (the loop may run it on another thread: the base is lock-enabled).
    unsafe { event_base_loopexit(base, std::ptr::null()) }
}
// event_base_once(base, -1, EV_TIMEOUT, on_ctx, c, NULL)
fn once_now(base: *mut event_base, c: &Ctx) -> i32 {
    // SAFETY: base is the case's live base; c outlives the base's run of the once event.
    unsafe {
        event_base_once(
            base,
            -1,
            EV_TIMEOUT as c_short,
            Some(on_ctx),
            arg_of(c),
            std::ptr::null(),
        )
    }
}

// =====================================================================================================================

// L1: event.c:1981-1986 (empty base: retval 1) and 2011-2012 (NONBLOCK pass with nothing active: done, retval 0)
#[test]
fn l1_nonblock_returns_1_when_empty_and_0_with_a_pending_timer() {
    watchdog("L1", deadline_ms(10_000), || {
        let base = new_base();
        assert_eq!(run(base, EVLOOP_NONBLOCK), 1, "empty base");
        let log = new_log();
        let far = ctx("far", &log, || {});
        let ev = new_event(base, -1, 0, &far);
        assert_eq!(add(ev, Some(Duration::from_secs(60))), 0);
        assert_eq!(run(base, EVLOOP_NONBLOCK), 0, "one far timer pending");
        assert!(logged(&log).is_empty());
        free_event(ev);
        free_base(base);
    });
}

// L2: EVLOOP_ONCE|EVLOOP_NONBLOCK (waitFor__3's pass) runs every active callback and the ones they activate, then
// returns 0 (event.c:2005-2012), also while a timer keeps the base non-empty
#[test]
fn l2_once_nonblock_runs_all_active_and_newly_activated_then_returns() {
    watchdog("L2", deadline_ms(10_000), || {
        let base = new_base();
        let log = new_log();
        let far = ctx("far", &log, || {});
        let ev_far = new_event(base, -1, 0, &far);
        assert_eq!(add(ev_far, Some(Duration::from_secs(60))), 0);
        let c3 = ctx("e3", &log, || {});
        let e3 = new_event(base, -1, 0, &c3);
        let e3_addr = e3 as usize;
        let c1 = ctx("e1", &log, move || activate(e3_addr as *mut event));
        let e1 = new_event(base, -1, 0, &c1);
        let c2 = ctx("e2", &log, || {});
        let e2 = new_event(base, -1, 0, &c2);
        activate(e1);
        activate(e2);
        assert_eq!(run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK), 0);
        assert_eq!(logged(&log), ["e1", "e2", "e3"]);
        assert_eq!(
            run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK),
            0,
            "nothing active, the timer still pending"
        );
        assert_eq!(logged(&log), ["e1", "e2", "e3"]);
        for ev in [e1, e2, e3, ev_far] {
            free_event(ev);
        }
        free_base(base);
    });
}

// L3: active callbacks run in activation order; one activated by a callback runs in the same pass, after those
// already active (event_queue_insert_active, event.c:3393 TAILQ_INSERT_TAIL)
#[test]
fn l3_active_callbacks_run_in_activation_order() {
    watchdog("L3", deadline_ms(10_000), || {
        let base = new_base();
        let log = new_log();
        let c4 = ctx("e4", &log, || {});
        let e4 = new_event(base, -1, 0, &c4);
        let e4_addr = e4 as usize;
        let c1 = ctx("e1", &log, || {});
        let c2 = ctx("e2", &log, move || activate(e4_addr as *mut event));
        let c3 = ctx("e3", &log, || {});
        let e1 = new_event(base, -1, 0, &c1);
        let e2 = new_event(base, -1, 0, &c2);
        let e3 = new_event(base, -1, 0, &c3);
        activate(e1);
        activate(e2);
        activate(e3);
        assert_eq!(run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK), 0);
        assert_eq!(logged(&log), ["e1", "e2", "e3", "e4"]);
        for ev in [e1, e2, e3, e4] {
            free_event(ev);
        }
        free_base(base);
    });
}

// L4: a readable persistent fd event and an expired timer, both ready at one dispatch: the fd callback runs first
// (event.c:1992 dispatch activates the fd, then 2003 timeout_process appends the timer)
#[test]
fn l4_ready_fd_runs_before_expired_timer_in_one_pass() {
    watchdog("L4", deadline_ms(10_000), || {
        let base = new_base();
        let log = new_log();
        let (a, b) = pair();
        let a2 = Arc::clone(&a);
        let cfd = ctx("fd", &log, move || drain(&a2));
        let evfd = new_event(base, a.as_raw_fd(), EV_READ | EV_PERSIST, &cfd);
        assert_eq!(add(evfd, None), 0);
        let ct = ctx("timer", &log, || {});
        let evt = new_event(base, -1, 0, &ct);
        assert_eq!(add(evt, Some(Duration::from_millis(1))), 0);
        (&*b).write_all(b"x").unwrap();
        std::thread::sleep(Duration::from_millis(20)); // the timer is expired, the fd readable
        assert_eq!(run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK), 0);
        assert_eq!(logged(&log), ["fd", "timer"]);
        free_event(evfd);
        free_event(evt);
        free_base(base);
    });
}

// L5: event_base_loopexit(NULL) inside a callback (event_base_once with a NULL tv: the exit callback is activated at
// once, event.c:2076-2096, behind the callbacks already active). The pass in progress completes: the callbacks active
// in it still run, and so does one activated after the exit (event_loopexit_cb sets event_gotterm, which is checked
// only at the top of the loop, event.c:1833, 1960). The loop returns 0 without another dispatch, so an fd made
// readable in that pass is served only by the next run of the loop.
#[test]
fn l5_loopexit_in_callback_completes_the_pass_then_returns() {
    watchdog("L5", deadline_ms(10_000), || {
        let base = new_base();
        let log = new_log();
        let (a, b) = pair();
        let a2 = Arc::clone(&a);
        let cfd = ctx("fd", &log, move || drain(&a2));
        let evfd = new_event(base, a.as_raw_fd(), EV_READ | EV_PERSIST, &cfd);
        assert_eq!(add(evfd, None), 0);
        let c4 = ctx("e4", &log, || {});
        let e4 = new_event(base, -1, 0, &c4);
        let (base_addr, e4_addr) = (base as usize, e4 as usize);
        let b2 = Arc::clone(&b);
        // no assert inside a C callback (a panic there aborts): a failed loopexit shows as a hang (watchdog)
        let c1 = ctx("e1", &log, move || {
            loopexit(base_addr as *mut event_base);
            let _ = (&*b2).write_all(b"x");
        });
        let c2 = ctx("e2", &log, move || activate(e4_addr as *mut event));
        let c3 = ctx("e3", &log, || {});
        let e1 = new_event(base, -1, 0, &c1);
        let e2 = new_event(base, -1, 0, &c2);
        let e3 = new_event(base, -1, 0, &c3);
        activate(e1);
        activate(e2);
        activate(e3);
        assert_eq!(run(base, 0), 0, "ended by loopexit");
        assert_eq!(logged(&log), ["e1", "e2", "e3", "e4"]);
        assert_eq!(run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK), 0);
        assert_eq!(logged(&log), ["e1", "e2", "e3", "e4", "fd"]);
        for ev in [e1, e2, e3, e4, evfd] {
            free_event(ev);
        }
        free_base(base);
    });
}

// L6: event_base_loopexit(NULL) from another thread ends an EVLOOP_NO_EXIT_ON_EMPTY loop that is blocked with no
// events (a lock-enabled base is notifiable: the add from another thread wakes the loop)
#[test]
fn l6_loopexit_from_another_thread_ends_a_blocked_loop() {
    watchdog("L6", deadline_ms(10_000), || {
        let base = new_base();
        let base_addr = base as usize;
        let (started_tx, started_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        let looper = std::thread::spawn(move || {
            started_tx.send(()).unwrap();
            let ret = run(base_addr as *mut event_base, EVLOOP_NO_EXIT_ON_EMPTY);
            let _ = done_tx.send(ret);
        });
        started_rx.recv().unwrap();
        std::thread::sleep(Duration::from_millis(100)); // the loop is now blocked in its dispatch
        assert_eq!(loopexit(base), 0);
        // on failure the loop thread and the base are left behind
        let ret = done_rx
            .recv_timeout(deadline_ms(1_000))
            .expect("the loop did not end within 1 s x k of loopexit");
        assert_eq!(ret, 0);
        looper.join().unwrap();
        free_base(base);
    });
}

// L7: event_base_once(EV_TIMEOUT, NULL tv) is activated at once (event.c:2076-2082, 2095-2096): it runs exactly once,
// in the first pass
#[test]
fn l7_event_base_once_with_null_tv_runs_once_in_the_first_pass() {
    watchdog("L7", deadline_ms(10_000), || {
        let base = new_base();
        let log = new_log();
        let c = ctx("once", &log, || {});
        assert_eq!(once_now(base, &c), 0);
        assert_eq!(run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK), 0);
        assert_eq!(logged(&log), ["once"]);
        assert_eq!(run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK), 1, "nothing left");
        assert_eq!(logged(&log), ["once"]);
        free_base(base);
    });
}

// L8: event_base_loop(base, 0) returns 1 at once on an empty base, and with pending one-shot timers returns 1 only
// after the last of them fired (event.c:1981-1986)
#[test]
fn l8_loop_0_exits_when_empty_after_the_last_timer() {
    watchdog("L8", deadline_ms(10_000), || {
        let base = new_base();
        assert_eq!(run(base, 0), 1, "empty base");
        let log = new_log();
        let c20 = ctx("t20", &log, || {});
        let c60 = ctx("t60", &log, || {});
        let t20 = new_event(base, -1, 0, &c20);
        let t60 = new_event(base, -1, 0, &c60);
        let start = Instant::now();
        assert_eq!(add(t60, Some(Duration::from_millis(60))), 0);
        assert_eq!(add(t20, Some(Duration::from_millis(20))), 0);
        assert_eq!(run(base, 0), 1);
        let elapsed = start.elapsed();
        assert_eq!(logged(&log), ["t20", "t60"]);
        assert!(
            elapsed >= Duration::from_millis(55),
            "returned after {elapsed:?}, before the 60 ms timer"
        );
        free_event(t20);
        free_event(t60);
        free_base(base);
    });
}

// L9: crates/tr-libevent-sys/tests/link.rs `zero_timeout_timer_fires_once` (D-10600 Q3: it continues here). The
// callback and the body are those of link.rs, byte-identical except the SAFETY line that scripts/count-unsafe.sh needs
// above the unsafe block (link.rs is outside the count).
// SAFETY: arg is the case's `count`, live for the loop runs that fire this event.
unsafe extern "C" fn on_timer(_fd: c_int, _what: c_short, arg: *mut c_void) {
    *(arg as *mut c_int) += 1;
}

#[test]
fn l9_zero_timeout_timer_fires_once() {
    // SAFETY: base and ev are made and freed here; `count` outlives both loop runs that can fire the event.
    unsafe {
        let base = event_base_new();
        assert!(!base.is_null());
        let mut count: c_int = 0;
        let ev = event_new(
            base,
            -1,
            0,
            Some(on_timer),
            (&mut count as *mut c_int).cast(),
        );
        assert!(!ev.is_null());
        let tv = timeval {
            tv_sec: 0,
            tv_usec: 0,
        };
        assert_eq!(event_add(ev, &tv), 0);
        // returns 1: loop ran and no events remain pending
        assert_eq!(event_base_loop(base, EVLOOP_NONBLOCK as c_int), 1);
        // Second pass: nothing pending, must not fire again.
        event_base_loop(base, EVLOOP_NONBLOCK as c_int);
        assert_eq!(count, 1);
        event_free(ev);
        event_base_free(base);
    }
}

// L10: event_del from another thread while the event's callback runs returns only after the callback returned (the
// blocking event_del of a lock-enabled base, event.c:2884-2894)
#[test]
fn l10_event_del_from_another_thread_waits_for_the_running_callback() {
    watchdog("L10", deadline_ms(10_000), || {
        let base = new_base();
        let log = new_log();
        let inside = Arc::new(AtomicBool::new(false));
        let done = Arc::new(AtomicBool::new(false));
        let (in2, done2) = (Arc::clone(&inside), Arc::clone(&done));
        let c = ctx("slow", &log, move || {
            in2.store(true, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(300));
            done2.store(true, Ordering::SeqCst);
        });
        let ev = new_event(base, -1, 0, &c);
        activate(ev);
        let base_addr = base as usize;
        let looper = std::thread::spawn(move || run(base_addr as *mut event_base, 0));
        assert!(
            wait_until(deadline_ms(5_000), || inside.load(Ordering::SeqCst)),
            "the callback did not start"
        );
        assert_eq!(del(ev), 0);
        assert!(
            done.load(Ordering::SeqCst),
            "event_del returned while the callback was still running"
        );
        assert_eq!(looper.join().unwrap(), 1, "the loop ends when empty");
        assert_eq!(logged(&log), ["slow"]);
        free_event(ev);
        free_base(base);
    });
}
