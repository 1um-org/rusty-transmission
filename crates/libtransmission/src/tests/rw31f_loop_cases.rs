// RW-31f S0 golden cases L1-L13 and F1a-F1h (D-697, D-10600; design docs/audit/batches/C100/RW-31f-design.md
// sec. 3.2 r4, Appendices B and C): the loop control flow of the libevent subset that the 1:1 tests, the daemon and difftest call (event.c event_base_loop
// 1923-2025, event_base_once 2051-2110, event_loopexit_cb 1830-1833, libevent 2.1.12 as vendored in
// upstream/third-party/libevent). Written and passing on the old driver first; the Rust loop must pass them unmodified.
// This file never changes: an instance (rw31f_golden.rs) supplies the API through `super::ev`. Each case runs on its
// own thread under `watchdog`, so a case that hangs fails by its time limit instead of hanging the run. Bases are made
// after tr_evthread_init (locking on, as the session and the daemon; timer_test.rs:47-50). Deadlines are scaled by
// TR_TEST_DEADLINE_SCALE (k). Mutation that kills each case: docs/audit/batches/C100/S0-goldens.md.
// 2026-11-22: L12 changed once by OWNER ruling HK-42 (test assumption, not loop behaviour), see
// docs/audit/batches/C100/HK-42-note.md.
// 2026-11-24 RS-01 (D-12001): `on_ctx` and `on_timer` bodies wrapped in `unsafe { }` blocks (unsafe_op_in_unsafe_fn); no
// token outside the added blocks and SAFETY lines changed, no case and no assertion touched.
// 2026-11-22: the harness k() (not a case) calibrated once per binary by OWNER ruling HK-41 part a, see
// docs/audit/batches/C100/HK-41-note.md.
// 2026-11-22: L6 (its "loop is now blocked" wait: the 100 ms sleep became a wait on the polling test hook) and the
// harness k() (ceil -> floor) changed again by OWNER ruling HK-41 part b, see docs/audit/batches/C100/HK-41-note.md.
use super::ev::*;
use crate::ev_loop::test_hooks;
use crate::shim::time::milliseconds;
use crate::tests::test_fixtures::test_deadline_scale;
use crate::timer::{Timer, TimerMaker};
use std::ffi::{c_int, c_short, c_void};
use std::io::{Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

// ---- harness (shared with rw31f_thread_cases.rs) ----

// TR_TEST_DEADLINE_SCALE, raised once per test binary by a calibration (HK-41 part a, OWNER ruling option 1; part b: floor
// instead of ceil): the worst overshoot o (whole ms) of 20 sleeps of 10 ms; k = max(env, clamp(1 + floor(o / 50 ms), 1, 4)),
// so k is 1 unless the worst overshoot reaches 50 ms; logged once
pub(crate) fn k() -> u32 {
    static K: OnceLock<u32> = OnceLock::new();
    *K.get_or_init(|| {
        let env = test_deadline_scale();
        let tick = Duration::from_millis(10);
        let mut worst = Duration::ZERO;
        for _ in 0..20 {
            let t = Instant::now();
            std::thread::sleep(tick);
            worst = worst.max(t.elapsed().saturating_sub(tick));
        }
        let o = u32::try_from(worst.as_millis()).unwrap_or(u32::MAX);
        let calibrated = 1u32.saturating_add(o / 50).clamp(1, 4);
        let k = env.max(calibrated);
        // straight to stderr (not eprintln!, which the test harness captures), so every run shows it
        let _ = writeln!(
            std::io::stderr(),
            "rw31f k={k} (env {env}, overshoot {o} ms)"
        );
        k
    })
}
// a deadline of msec * k
pub(crate) fn deadline_ms(msec: u64) -> Duration {
    Duration::from_millis(msec * u64::from(k()))
}
/// Runs `case` on its own thread with the test thread as the watchdog: a case that has not ended after `limit` fails
/// the test, and its thread (with whatever it holds) is left behind so that the run goes on. A panic of the case is
/// the test's panic.
pub(crate) fn watchdog(name: &str, limit: Duration, case: impl FnOnce() + Send + 'static) {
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
/// The argument of `on_ctx`: the callback appends `name` to `log` and its `what` to `whats`, then runs `then`.
struct Ctx {
    name: &'static str,
    log: Log,
    whats: Mutex<Vec<c_short>>,
    then: Box<dyn Fn() + Send + Sync>,
}
fn ctx(name: &'static str, log: &Log, then: impl Fn() + Send + Sync + 'static) -> Box<Ctx> {
    Box::new(Ctx {
        name,
        log: Arc::clone(log),
        whats: Mutex::new(Vec::new()),
        then: Box::new(then),
    })
}
fn arg_of(c: &Ctx) -> *mut c_void {
    c as *const Ctx as *mut c_void
}
// SAFETY: arg is a Ctx made by `ctx` that the calling case keeps alive until its event is freed (or the base has run
// the once event); it is only read here.
unsafe extern "C" fn on_ctx(_fd: c_int, what: c_short, arg: *mut c_void) {
    // SAFETY: arg is the Ctx the case keeps alive (see the function's SAFETY line); a shared read only
    let c = unsafe { &*(arg as *const Ctx) };
    c.log.lock().unwrap().push(c.name);
    c.whats.lock().unwrap().push(what);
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
    // SAFETY: base is the case's live base. Loop-thread contract (RW-31f design sec. 2.1, r4): every callback
    // registered on base may be run on the calling thread (the cases' callbacks capture only Send data: logs behind
    // Arc<Mutex>, socket handles, base and event addresses), and no other thread runs base at the same time (a case
    // runs its base on one thread only: the case thread, or the one looper thread it names).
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
// event_pending(ev, what, NULL): non-zero when ev is pending (added or active) for one of `what`
fn pending(ev: *mut event, what: u32) -> i32 {
    // SAFETY: ev is a live event of the case; tv is NULL (event_pending does not touch it then).
    unsafe { event_pending(ev, what as c_short, std::ptr::null_mut()) }
}
// event_base_loopexit(base, NULL)
fn loopexit(base: *mut event_base) -> i32 {
    // SAFETY: base is a live base (the loop may run it on another thread: the base is lock-enabled).
    unsafe { event_base_loopexit(base, std::ptr::null()) }
}
// event_base_once(base, -1, EV_TIMEOUT, on_ctx, c, NULL)
fn once_now(base: *mut event_base, c: &Ctx) -> i32 {
    once_tv(base, c, None)
}
// event_base_once(base, -1, EV_TIMEOUT, on_ctx, c, tv): None passes a NULL tv
fn once_tv(base: *mut event_base, c: &Ctx, tv: Option<Duration>) -> i32 {
    let tv = tv.map(|d| timeval {
        tv_sec: d.as_secs() as _,
        tv_usec: d.subsec_micros() as _,
    });
    let p = tv
        .as_ref()
        .map_or(std::ptr::null(), |t| t as *const timeval);
    // SAFETY: base is the case's live base; c outlives the base's run of the once event; tv (when given) outlives
    // the call.
    unsafe { event_base_once(base, -1, EV_TIMEOUT as c_short, Some(on_ctx), arg_of(c), p) }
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
        // the loop is now blocked in its dispatch (HK-41 part b: was a 100 ms sleep)
        assert!(
            wait_until(deadline_ms(5_000), || test_hooks::polling(base)),
            "the loop did not reach its poll"
        );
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
// in the first pass. r2: so does one with a zero tv (`! evutil_timerisset(tv)`, event.c:2076), and both callbacks get
// `what == EV_TIMEOUT` (event.c:2096 event_active_nolock_(&eonce->ev, EV_TIMEOUT, 1))
#[test]
fn l7_event_base_once_with_null_tv_runs_once_in_the_first_pass() {
    watchdog("L7", deadline_ms(10_000), || {
        let base = new_base();
        let log = new_log();
        let c = ctx("once", &log, || {});
        let cz = ctx("zero", &log, || {});
        assert_eq!(once_now(base, &c), 0);
        assert_eq!(once_tv(base, &cz, Some(Duration::ZERO)), 0);
        assert_eq!(run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK), 0);
        assert_eq!(logged(&log), ["once", "zero"]);
        assert_eq!(run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK), 1, "nothing left");
        assert_eq!(logged(&log), ["once", "zero"]);
        assert_eq!(*c.whats.lock().unwrap(), [EV_TIMEOUT as c_short]);
        assert_eq!(*cz.whats.lock().unwrap(), [EV_TIMEOUT as c_short]);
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
    // SAFETY: arg is the case's `count`, live for the loop runs that fire this event; only this callback writes it then
    unsafe { *(arg as *mut c_int) += 1; }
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

// ---- r2 goldens (design sec. 3.2 r2, review 2 G4 and G7) ----

// L5b: event_base_loopexit(NULL) inside a timer callback: the other timers due in the same batch (timeout_process
// activates every expired timer before the queue runs, event.c:2003, 3181-3200) and the activation the callback made
// after the exit still run in that pass; the loop then returns 0 at the top (event.c:1960-1963) with no further
// dispatch, so an fd made readable in the callback is served only by the next run of the loop
#[test]
fn l5b_loopexit_in_timer_callback_completes_the_batch_then_returns() {
    watchdog("L5b", deadline_ms(10_000), || {
        let base = new_base();
        let log = new_log();
        let (a, b) = pair();
        let a2 = Arc::clone(&a);
        let cfd = ctx("fd", &log, move || drain(&a2));
        let evfd = new_event(base, a.as_raw_fd(), EV_READ | EV_PERSIST, &cfd);
        assert_eq!(add(evfd, None), 0);
        let cd = ctx("D", &log, || {});
        let d = new_event(base, -1, 0, &cd);
        let (base_addr, d_addr) = (base as usize, d as usize);
        let b2 = Arc::clone(&b);
        // no assert inside a C callback (a panic there aborts): a failed loopexit shows as a hang (watchdog)
        let c1 = ctx("t1", &log, move || {
            loopexit(base_addr as *mut event_base);
            let _ = (&*b2).write_all(b"x");
            activate(d_addr as *mut event);
        });
        let c2 = ctx("t2", &log, || {});
        let c3 = ctx("t3", &log, || {});
        let t1 = new_event(base, -1, 0, &c1);
        let t2 = new_event(base, -1, 0, &c2);
        let t3 = new_event(base, -1, 0, &c3);
        assert_eq!(add(t1, Some(Duration::from_millis(10))), 0);
        assert_eq!(add(t2, Some(Duration::from_millis(11))), 0);
        assert_eq!(add(t3, Some(Duration::from_millis(12))), 0);
        std::thread::sleep(Duration::from_millis(30)); // all three are expired: one batch
        assert_eq!(run(base, 0), 0, "ended by loopexit");
        assert_eq!(logged(&log), ["t1", "t2", "t3", "D"]);
        assert_eq!(run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK), 0);
        assert_eq!(logged(&log), ["t1", "t2", "t3", "D", "fd"]);
        for ev in [t1, t2, t3, d, evfd] {
            free_event(ev);
        }
        free_base(base);
    });
}

// L11: event_base_loopexit(NULL) made before the loop runs is honoured: the exit callback is an activation
// (event_base_once, event.c:2076-2096) that survives into the next event_base_loop (which clears only event_gotterm
// and event_break at entry, event.c:1954), so an EVLOOP_NO_EXIT_ON_EMPTY loop with a far timer pending returns 0 after
// one pass; an event_active made before the loopexit runs in that pass too
#[test]
fn l11_loopexit_before_the_loop_is_honoured() {
    watchdog("L11", deadline_ms(10_000), || {
        let base = new_base();
        let log = new_log();
        let far = ctx("far", &log, || {});
        let ev_far = new_event(base, -1, 0, &far);
        assert_eq!(add(ev_far, Some(Duration::from_secs(60))), 0);
        let ca = ctx("active", &log, || {});
        let e = new_event(base, -1, 0, &ca);
        activate(e);
        assert_eq!(loopexit(base), 0);
        let base_addr = base as usize;
        let (done_tx, done_rx) = mpsc::channel();
        let looper = std::thread::spawn(move || {
            let ret = run(base_addr as *mut event_base, EVLOOP_NO_EXIT_ON_EMPTY);
            let _ = done_tx.send(ret);
        });
        // on failure the loop thread and the base are left behind
        let ret = done_rx
            .recv_timeout(deadline_ms(1_000))
            .expect("the loop did not end within 1 s x k: the loopexit made before it was lost");
        assert_eq!(ret, 0);
        looper.join().unwrap();
        assert_eq!(logged(&log), ["active"]);
        free_event(e);
        free_event(ev_far);
        free_base(base);
    });
}

// L12: a socket wake before a timer's deadline never runs the timer early: a 50 ms timer and a socket made readable
// at 25 ms on one base (bridge timer and watch through the adapter): the socket callback runs first, at about 25 ms,
// and the timer not before 50 - 1 ms after it was armed (the bridge's 1 ms due_by, timer_ev.rs:721)
#[test]
fn l12_socket_wake_does_not_fire_a_timer_early() {
    watchdog("L12", deadline_ms(10_000), || {
        // HK-42 (2026-11-22, docs/audit/batches/C100/HK-42-note.md): under load the writer's 25 ms write can land after
        // the 50 ms deadline; the timer's loopexit then ends the run before the socket is readable (served by the next
        // run). The fire gate is checked in every attempt; the ordering only in an attempt whose write completed before
        // start + 49 ms (then the socket must have been served, and before the timer fired). Up to 5 attempts, each on
        // a fresh base; none conclusive is a failure.
        let mut landed = Vec::new();
        for _attempt in 1..=5 {
            let base = new_base();
            let (a, b) = pair();
            let served: Arc<Mutex<Option<Instant>>> = Arc::new(Mutex::new(None));
            let fired: Arc<Mutex<Option<Instant>>> = Arc::new(Mutex::new(None));
            let (a2, served2) = (Arc::clone(&a), Arc::clone(&served));
            let watch = watch_read(
                base,
                a.as_raw_fd(),
                Box::new(move |_| {
                    drain(&a2);
                    served2.lock().unwrap().get_or_insert_with(Instant::now);
                }),
            );
            assert!(watch.is_some(), "watch_read");
            let mut t = timer_maker(base).create().expect("timer_maker.create");
            let (fired2, base_addr) = (Arc::clone(&fired), base as usize);
            t.set_callback(Box::new(move || {
                fired2.lock().unwrap().get_or_insert_with(Instant::now);
                loopexit(base_addr as *mut event_base);
            }));
            let start = Instant::now();
            t.start_single_shot(milliseconds(50));
            let writer = std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(25));
                let _ = (&*b).write_all(b"x");
                (b, Instant::now())
            });
            assert_eq!(run(base, 0), 0, "ended by the timer's loopexit");
            drop(t);
            drop(watch);
            let (b, written_at) = writer.join().unwrap();
            drop(b);
            free_base(base);
            let served = *served.lock().unwrap();
            let fired = fired.lock().unwrap().expect("the timer did not fire");
            let f = fired.duration_since(start);
            let s = served.map(|s| s.duration_since(start));
            assert!(
                f >= Duration::from_millis(49),
                "the timer fired early, after {f:?} (socket served after {s:?})"
            );
            let w = written_at.duration_since(start);
            landed.push(w);
            if w < Duration::from_millis(49) {
                let s = s.expect("the socket was not served");
                assert!(s < f, "socket served after {s:?}, timer fired after {f:?}");
                return;
            }
        }
        panic!(
            "HK-42: inconclusive: in each of 5 attempts the writer's write completed only at or after start + 49 ms \
             (written after {landed:?})"
        );
    });
}

// L13 (review 2 G4): an activation made before the loop runs is at the head of the active queue, ahead of the fd
// events the pass's dispatch activates (evmap_io_active_ -> event_active_nolock_ appends at the tail, event.c:3393):
// C made active before the run, fd A readable: C runs before A
#[test]
fn l13_activation_made_before_the_pass_runs_before_a_ready_fd() {
    watchdog("L13", deadline_ms(10_000), || {
        let base = new_base();
        let log = new_log();
        let (a, b) = pair();
        let a2 = Arc::clone(&a);
        let ca = ctx("A", &log, move || drain(&a2));
        let ev_a = new_event(base, a.as_raw_fd(), EV_READ | EV_PERSIST, &ca);
        assert_eq!(add(ev_a, None), 0);
        let cc = ctx("C", &log, || {});
        let c = new_event(base, -1, 0, &cc);
        (&*b).write_all(b"x").unwrap();
        activate(c);
        assert_eq!(run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK), 0);
        assert_eq!(logged(&log), ["C", "A"]);
        free_event(c);
        free_event(ev_a);
        free_base(base);
    });
}

// F1a: a read watch (adapter: the bridge's FdWatch) and an EV_WRITE event on one socket both fire
#[test]
fn f1a_read_watch_and_write_event_on_one_fd_both_fire() {
    watchdog("F1a", deadline_ms(10_000), || {
        let base = new_base();
        let log = new_log();
        let (a, b) = pair();
        (&*b).write_all(b"x").unwrap();
        let (a2, log2) = (Arc::clone(&a), Arc::clone(&log));
        let watch = watch_read(
            base,
            a.as_raw_fd(),
            Box::new(move |_| {
                drain(&a2);
                log2.lock().unwrap().push("read");
            }),
        );
        assert!(watch.is_some(), "watch_read");
        let cw = ctx("write", &log, || {});
        let w = new_event(base, a.as_raw_fd(), EV_WRITE, &cw);
        assert_eq!(add(w, None), 0);
        let both = wait_until(deadline_ms(1_000), || {
            run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK);
            let l = logged(&log);
            l.contains(&"read") && l.contains(&"write")
        });
        assert!(both, "not both fired: {:?}", logged(&log));
        drop(watch);
        free_event(w);
        free_base(base);
    });
}

// F1b: two EV_READ events on one fd both run in one pass, the later-added first (evmap_io_add_ inserts at the head of
// the fd's list, evmap.c:346; evmap_io_active_ activates in list order, evmap.c:434)
#[test]
fn f1b_two_read_events_on_one_fd_run_newest_first() {
    watchdog("F1b", deadline_ms(10_000), || {
        let base = new_base();
        let log = new_log();
        let (a, b) = pair();
        (&*b).write_all(b"x").unwrap();
        let c1 = ctx("r1", &log, || {});
        let c2 = ctx("r2", &log, || {});
        let r1 = new_event(base, a.as_raw_fd(), EV_READ, &c1);
        let r2 = new_event(base, a.as_raw_fd(), EV_READ, &c2);
        assert_eq!(add(r1, None), 0);
        assert_eq!(add(r2, None), 0);
        assert_eq!(run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK), 0);
        assert_eq!(logged(&log), ["r2", "r1"]);
        free_event(r1);
        free_event(r2);
        free_base(base);
    });
}

// F1c: READ and WRITE events on one fd; event_del of the WRITE one keeps the READ one registered: it still fires on
// new data, and the WRITE one no more (evmap_io_del_ removes only the directions no event wants any more)
#[test]
fn f1c_del_of_one_event_keeps_the_other_on_the_fd() {
    watchdog("F1c", deadline_ms(10_000), || {
        let base = new_base();
        let log = new_log();
        let (a, b) = pair();
        let a2 = Arc::clone(&a);
        let cr = ctx("read", &log, move || drain(&a2));
        let cw = ctx("write", &log, || {});
        let r = new_event(base, a.as_raw_fd(), EV_READ | EV_PERSIST, &cr);
        let w = new_event(base, a.as_raw_fd(), EV_WRITE | EV_PERSIST, &cw);
        assert_eq!(add(r, None), 0);
        assert_eq!(add(w, None), 0);
        assert_eq!(run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK), 0);
        assert_eq!(
            logged(&log),
            ["write"],
            "the socket is writable, not readable"
        );
        assert_eq!(del(w), 0);
        (&*b).write_all(b"x").unwrap();
        let read = wait_until(deadline_ms(1_000), || {
            run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK);
            logged(&log).contains(&"read")
        });
        assert!(
            read,
            "the READ event did not fire after the del of the WRITE one"
        );
        assert_eq!(logged(&log), ["write", "read"]);
        free_event(r);
        free_event(w);
        free_base(base);
    });
}

// F1d: a read watch and an EV_READ event on one fd; dropping the watch keeps the event firing; with a new watch,
// freeing the event keeps the watch firing
#[test]
fn f1d_dropping_one_watcher_keeps_the_other_on_the_fd() {
    watchdog("F1d", deadline_ms(10_000), || {
        let base = new_base();
        let log = new_log();
        let (a, b) = pair();
        let (a2, log2) = (Arc::clone(&a), Arc::clone(&log));
        let watch = watch_read(
            base,
            a.as_raw_fd(),
            Box::new(move |_| {
                drain(&a2);
                log2.lock().unwrap().push("watch");
            }),
        );
        assert!(watch.is_some(), "watch_read");
        let a3 = Arc::clone(&a);
        let ce = ctx("event", &log, move || drain(&a3));
        let e = new_event(base, a.as_raw_fd(), EV_READ | EV_PERSIST, &ce);
        assert_eq!(add(e, None), 0);
        drop(watch);
        let _ = (&*b).write_all(b"x");
        let fired = wait_until(deadline_ms(1_000), || {
            run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK);
            logged(&log).contains(&"event")
        });
        assert!(fired, "the event stopped with the dropped watch");
        assert_eq!(logged(&log), ["event"]);
        let (a4, log4) = (Arc::clone(&a), Arc::clone(&log));
        let watch2 = watch_read(
            base,
            a.as_raw_fd(),
            Box::new(move |_| {
                drain(&a4);
                log4.lock().unwrap().push("watch2");
            }),
        );
        assert!(watch2.is_some(), "watch_read (second)");
        free_event(e);
        let _ = (&*b).write_all(b"y");
        let fired = wait_until(deadline_ms(1_000), || {
            run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK);
            logged(&log).contains(&"watch2")
        });
        assert!(fired, "the watch stopped with the freed event");
        assert_eq!(logged(&log), ["event", "watch2"]);
        drop(watch2);
        free_base(base);
    });
}

// F1f (review 2 G4): a READ event added on a ready fd by an earlier callback of the pass runs in the next pass, not in
// this one: the pass's dispatch activated only the events registered when it polled (event.c:1992, evmap.c:434). C
// (made active before the run) adds R on fd a, which is readable and already watched by the persistent A: the pass
// runs C, A; the next one R, A (R is the newer event on the fd)
#[test]
fn f1f_event_added_during_a_pass_runs_in_the_next_pass() {
    watchdog("F1f", deadline_ms(10_000), || {
        let base = new_base();
        let log = new_log();
        let (a, b) = pair();
        (&*b).write_all(b"x").unwrap(); // never drained: a stays readable
        let ca = ctx("A", &log, || {});
        let ev_a = new_event(base, a.as_raw_fd(), EV_READ | EV_PERSIST, &ca);
        assert_eq!(add(ev_a, None), 0);
        let cr = ctx("R", &log, || {});
        let r = new_event(base, a.as_raw_fd(), EV_READ, &cr);
        let r_addr = r as usize;
        // no assert inside a C callback: a failed add shows as a missing "R"
        let cc = ctx("C", &log, move || {
            add(r_addr as *mut event, None);
        });
        let c = new_event(base, -1, 0, &cc);
        activate(c);
        assert_eq!(run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK), 0);
        assert_eq!(logged(&log), ["C", "A"]);
        assert_eq!(run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK), 0);
        assert_eq!(logged(&log), ["C", "A", "R", "A"]);
        for ev in [c, r, ev_a] {
            free_event(ev);
        }
        free_base(base);
    });
}

// F1e-W (review 2 G3, review 3 H4): the epoll backend is level-triggered without EV_ET: an EV_WRITE|EV_PERSIST event on
// a writable socket (no reader, free send buffer; the callback writes nothing) runs in every pass
// (epoll.c:284-285 adds EPOLLET only for EV_ET; port02c test_persistent pattern)
#[test]
fn f1e_w_persistent_write_event_runs_in_every_pass_while_writable() {
    watchdog("F1e-W", deadline_ms(10_000), || {
        let base = new_base();
        let log = new_log();
        let (a, _b) = pair();
        let cw = ctx("W", &log, || {});
        let w = new_event(base, a.as_raw_fd(), EV_WRITE | EV_PERSIST, &cw);
        assert_eq!(add(w, None), 0);
        for _ in 0..5 {
            assert_eq!(run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK), 0);
        }
        assert_eq!(logged(&log), ["W"; 5], "one run per pass");
        free_event(w);
        free_base(base);
    });
}

// F1e-R (review 3 H4): the READ half of F1e: an EV_READ|EV_PERSIST event on a socket with 1 unread byte (the callback
// reads nothing) runs in every pass
#[test]
fn f1e_r_persistent_read_event_runs_in_every_pass_while_data_is_left() {
    watchdog("F1e-R", deadline_ms(10_000), || {
        let base = new_base();
        let log = new_log();
        let (a, b) = pair();
        (&*b).write_all(b"x").unwrap(); // never read
        let cr = ctx("R", &log, || {});
        let r = new_event(base, a.as_raw_fd(), EV_READ | EV_PERSIST, &cr);
        assert_eq!(add(r, None), 0);
        for _ in 0..5 {
            assert_eq!(run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK), 0);
        }
        assert_eq!(logged(&log), ["R"; 5], "one run per pass");
        free_event(r);
        free_base(base);
    });
}

// F1g (review 2 G5): same-fd one-shot re-add. One-shot READ events B, then A (A newer: runs first, evmap.c:346, 434)
// on one readable socket; A's callback calls event_add(B) while B is still inserted and active: a no-op
// (event.c:2647-2648); B runs and is deleted at its own turn (event.c:1647-1650), so after the pass neither is pending
// and a further pass runs neither (regress.c:2141-2160 re_add_read_cb pattern, same-fd variant)
#[test]
fn f1g_one_shot_sibling_re_added_mid_dispatch_runs_once_and_is_not_pending() {
    watchdog("F1g", deadline_ms(10_000), || {
        let base = new_base();
        let log = new_log();
        let (a, b) = pair();
        (&*b).write_all(b"x").unwrap(); // never read: a stays readable
        let cb = ctx("B", &log, || {});
        let ev_b = new_event(base, a.as_raw_fd(), EV_READ, &cb);
        let b_addr = ev_b as usize;
        // no assert inside a C callback: the add's result is recorded
        let added = Arc::new(Mutex::new(None));
        let added2 = Arc::clone(&added);
        let ca = ctx("A", &log, move || {
            *added2.lock().unwrap() = Some(add(b_addr as *mut event, None));
        });
        let ev_a = new_event(base, a.as_raw_fd(), EV_READ, &ca);
        assert_eq!(add(ev_b, None), 0);
        assert_eq!(add(ev_a, None), 0);
        assert_eq!(run(base, EVLOOP_ONCE), 0);
        assert_eq!(logged(&log), ["A", "B"], "A (newer) first, B once");
        assert_eq!(*added.lock().unwrap(), Some(0), "event_add(B) in A");
        assert_eq!(pending(ev_b, EV_READ), 0, "B pending after its run");
        assert_eq!(pending(ev_a, EV_READ), 0, "A pending after its run");
        assert_eq!(
            run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK),
            1,
            "no events left"
        );
        assert_eq!(
            logged(&log),
            ["A", "B"],
            "a further pass ran a one-shot again"
        );
        free_event(ev_a);
        free_event(ev_b);
        free_base(base);
    });
}

// F1h (review 3 H2): a ready fd whose events are all deleted and re-added in the pass, before their turn, runs none of
// them in that pass (event_del takes them off the active queue, event.c:2854-2855; the re-add does not activate) and
// is reported again in the next pass (level-triggered epoll): persistent READ events A, then A2 on socket X with 1
// unread byte (callbacks read nothing); C made active before the run does del(A), add(A), del(A2), add(A2). Pass 1
// (EVLOOP_ONCE): queue [C, A2, A], only C runs; pass 2 (ONCE|NONBLOCK): A2 (re-added last: head) then A, once each
#[test]
fn f1h_ready_fd_with_all_events_re_added_in_the_pass_is_served_in_the_next_pass() {
    watchdog("F1h", deadline_ms(10_000), || {
        let base = new_base();
        let log = new_log();
        let (x, b) = pair();
        (&*b).write_all(b"x").unwrap(); // never read
        let ca = ctx("A", &log, || {});
        let ca2 = ctx("A2", &log, || {});
        let ev_a = new_event(base, x.as_raw_fd(), EV_READ | EV_PERSIST, &ca);
        let ev_a2 = new_event(base, x.as_raw_fd(), EV_READ | EV_PERSIST, &ca2);
        assert_eq!(add(ev_a, None), 0);
        assert_eq!(add(ev_a2, None), 0);
        let (a_addr, a2_addr) = (ev_a as usize, ev_a2 as usize);
        // no assert inside a C callback: the four results are recorded
        let res = Arc::new(Mutex::new(Vec::new()));
        let res2 = Arc::clone(&res);
        let cc = ctx("C", &log, move || {
            let (a, a2) = (a_addr as *mut event, a2_addr as *mut event);
            let mut r = res2.lock().unwrap();
            r.push(del(a));
            r.push(add(a, None));
            r.push(del(a2));
            r.push(add(a2, None));
        });
        let c = new_event(base, -1, 0, &cc);
        activate(c);
        assert_eq!(run(base, EVLOOP_ONCE), 0);
        assert_eq!(logged(&log), ["C"], "pass 1: only C");
        assert_eq!(*res.lock().unwrap(), [0, 0, 0, 0], "del/add results in C");
        assert_eq!(run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK), 0);
        assert_eq!(
            logged(&log),
            ["C", "A2", "A"],
            "pass 2: A2 then A, once each"
        );
        for ev in [c, ev_a2, ev_a] {
            free_event(ev);
        }
        free_base(base);
    });
}
