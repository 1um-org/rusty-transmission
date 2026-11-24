// RW-31f S1 (D-697, D-10605; design docs/audit/batches/C100/RW-31f-design.md r4 sec. 3.5): unit tests of the Rust loop
// and evcompat in crates/libtransmission/src/ev_loop.rs. They call the evcompat `unsafe fn`s, so they live here and not
// in ev_loop.rs (D-10603 per-file counting: ev_loop.rs counts its production `unsafe` only). Not a 1:1 module.
// Every case that can hang runs under `watchdog`, so a hang fails its test instead of the run. Deadlines scale with
// TR_TEST_DEADLINE_SCALE (k).
use crate::ev_loop::evcompat::*;
use crate::ev_loop::test_hooks;
use crate::ev_loop::{ActiveEvent, EvLoop, LoopSched, KEY_BASE};
use crate::tests::test_fixtures::test_deadline_scale;
use std::ffi::{c_int, c_short, c_void};
use std::io::{Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

// ---- harness ----

fn deadline_ms(msec: u64) -> Duration {
    Duration::from_millis(msec * u64::from(test_deadline_scale()))
}
/// Runs `case` on its own thread: a case that has not ended after `limit` fails the test (its thread is left behind).
fn watchdog(name: &str, limit: Duration, case: impl FnOnce() + Send + 'static) {
    let (tx, rx) = mpsc::channel::<()>();
    let t = std::thread::Builder::new()
        .name(format!("rw31f-unit-{name}"))
        .spawn(move || {
            case();
            let _ = tx.send(());
        })
        .expect("spawn the case thread");
    match rx.recv_timeout(limit) {
        Err(mpsc::RecvTimeoutError::Timeout) => panic!("{name} did not end within {limit:?}"),
        Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => {
            if let Err(p) = t.join() {
                std::panic::resume_unwind(p);
            }
        }
    }
}
fn wait_until(limit: Duration, mut test: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + limit;
    while !test() {
        if Instant::now() > end {
            return false;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    true
}
// a connected non-blocking socket pair; one byte written to the second makes the first readable
fn readable_pair() -> (UnixStream, UnixStream) {
    let (a, b) = UnixStream::pair().expect("socketpair");
    a.set_nonblocking(true).unwrap();
    b.set_nonblocking(true).unwrap();
    (&b).write_all(b"x").unwrap();
    (a, b)
}
fn tv_of(d: Duration) -> timeval {
    timeval {
        tv_sec: d.as_secs() as _,
        tv_usec: d.subsec_micros() as _,
    }
}

type Log = Arc<Mutex<Vec<&'static str>>>;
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
// SAFETY: arg is a Ctx made by `ctx` that the calling test keeps alive until its event is freed (or the base freed);
// it is only read here.
unsafe extern "C" fn on_ctx(_fd: c_int, _what: c_short, arg: *mut c_void) {
    // SAFETY: arg is the Ctx the test keeps alive (see the function's SAFETY line); a shared read only
    let c = unsafe { &*(arg as *const Ctx) };
    c.log.lock().unwrap().push(c.name);
    // a failed assertion in `then` must not unwind out of an extern "C" fn (that aborts): it is logged instead, so the
    // test's log assertion fails
    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (c.then)())).is_err() {
        c.log.lock().unwrap().push("panic in callback");
    }
}
// an event key that can be sent to another thread or captured by a Sync closure
#[derive(Clone, Copy)]
struct Key(usize);
impl Key {
    fn ev(self) -> *mut event {
        std::ptr::without_provenance_mut(self.0)
    }
    fn base(self) -> *mut event_base {
        std::ptr::without_provenance_mut(self.0)
    }
}
fn new_event(base: *mut event_base, fd: i32, what: u32, c: &Ctx) -> *mut event {
    // SAFETY: base is the test's live base, run only by the test (or the one looper it names); c outlives the event.
    let ev = unsafe { event_new(base, fd, what as c_short, Some(on_ctx), arg_of(c)) };
    assert!(!ev.is_null(), "event_new");
    ev
}
fn add(ev: *mut event) -> i32 {
    // SAFETY: a null tv.
    unsafe { event_add(ev, std::ptr::null()) }
}
fn run(base: *mut event_base, flags: u32) -> i32 {
    // SAFETY: loop-thread contract: every callback on the test's base is registered by the test and may run on the
    // calling thread; no other thread runs the base at the same time (the tests that use a looper name it).
    unsafe { event_base_loop(base, flags as c_int) }
}

// ---- loop: Poll take-out, re-entrant and concurrent run ----

/// The Poll is taken out for the run and put back by the guard when a callback panics; the loop runs again after it.
#[test]
fn ev_loop_poll_restored_after_panicking_callback() {
    watchdog("poll-restored", deadline_ms(10_000), || {
        let lp = EvLoop::new().expect("EvLoop::new");
        let base = lp.base();
        let boom = ActiveEvent::new(
            &lp,
            Box::new(|| panic!("callback panics (expected by the test)")),
        )
        .unwrap();
        boom.activate();
        // SAFETY: loop-thread contract: the callbacks of lp are made by this test and may run here; no other thread runs it.
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
            lp.run(EVLOOP_NONBLOCK as i32)
        }));
        assert!(r.is_err(), "the panic reaches the caller of run");
        assert!(
            test_hooks::poll_present(base),
            "the Poll is back in the base"
        );
        assert!(!test_hooks::running_loop(base), "the run ended");
        let ran = Arc::new(AtomicUsize::new(0));
        let ran2 = ran.clone();
        let ok = ActiveEvent::new(
            &lp,
            Box::new(move || {
                ran2.fetch_add(1, Ordering::SeqCst);
            }),
        )
        .unwrap();
        ok.activate();
        // SAFETY: as above.
        // the pass runs the callback; the next one finds nothing left (event.c:1981-1986): 1
        assert_eq!(unsafe { lp.run(EVLOOP_NONBLOCK as i32) }, 1);
        assert_eq!(ran.load(Ordering::SeqCst), 1);
        assert!(test_hooks::poll_present(base));
        // K7 (S1 fix, addendum sec. 6): a fan-out callback panics; the sibling collected after it on the same fd and a
        // second ready fd both run in the next EVLOOP_ONCE run (re-queued at the front / re-armed by the unwind path)
        let core = crate::ev_loop::loop_of(base as usize).expect("live loop");
        let (x, _xp) = readable_pair();
        let (y, _yp) = readable_pair();
        let counter = |n: &Arc<AtomicUsize>| {
            let n = n.clone();
            Box::new(move |_fd: i32| {
                n.fetch_add(1, Ordering::SeqCst);
            }) as Box<dyn FnMut(i32) + Send>
        };
        let (sib, yran) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
        let sid = core.watch_fd(x.as_raw_fd(), counter(&sib)).unwrap();
        let armed = Arc::new(AtomicBool::new(true));
        let armed2 = armed.clone();
        // armed after the sibling: newest-armed first, so it runs before the sibling
        let pid = core
            .watch_fd(
                x.as_raw_fd(),
                Box::new(move |_fd| {
                    if armed2.swap(false, Ordering::SeqCst) {
                        panic!("fan-out callback panics (expected by the test)");
                    }
                }),
            )
            .unwrap();
        let yid = core.watch_fd(y.as_raw_fd(), counter(&yran)).unwrap();
        // SAFETY: as above.
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
            lp.run(EVLOOP_ONCE as i32)
        }));
        assert!(r.is_err(), "the fan-out panic reaches the caller of run");
        assert!(!armed.load(Ordering::SeqCst), "the panicking callback ran");
        assert_eq!(sib.load(Ordering::SeqCst), 0, "the sibling was not reached");
        let y1 = yran.load(Ordering::SeqCst);
        // SAFETY: as above.
        assert_eq!(unsafe { lp.run((EVLOOP_ONCE | EVLOOP_NONBLOCK) as i32) }, 0);
        assert!(
            sib.load(Ordering::SeqCst) >= 1,
            "the sibling collected after the panic runs in the next run"
        );
        assert!(
            yran.load(Ordering::SeqCst) > y1,
            "the second ready fd is served in the next run"
        );
        core.remove_watch(&[sid], false);
        core.remove_watch(&[pid], false);
        core.remove_watch(&[yid], false);
    });
}

/// event.c:1934-1939: a re-entrant event_base_loop returns -1; the outer one goes on (regress.c:1812 test_bad_reentrant).
#[test]
fn ev_loop_reentrant_run_returns_minus_one() {
    watchdog("reentrant", deadline_ms(10_000), || {
        let lp = EvLoop::new().expect("EvLoop::new");
        let key = Key(lp.base() as usize);
        let inner = Arc::new(Mutex::new(None));
        let inner2 = inner.clone();
        let ev = ActiveEvent::new(
            &lp,
            Box::new(move || {
                *inner2.lock().unwrap() = Some(run(key.base(), EVLOOP_NONBLOCK));
            }),
        )
        .unwrap();
        ev.activate();
        // SAFETY: loop-thread contract: lp's callbacks are this test's and may run here; no other thread runs it.
        let outer = unsafe { lp.run(0) };
        assert_eq!(
            *inner.lock().unwrap(),
            Some(-1),
            "the re-entrant run returns -1"
        );
        assert_eq!(outer, 1, "the outer run ends because nothing is left");
    });
}

/// A run on a second thread while the loop thread runs the base returns -1 and runs no callback.
#[test]
fn ev_loop_concurrent_run_returns_minus_one() {
    watchdog("concurrent", deadline_ms(10_000), || {
        let lp = Arc::new(EvLoop::new().expect("EvLoop::new"));
        let key = Key(lp.base() as usize);
        let ran_on = Arc::new(Mutex::new(Vec::new()));
        let ran_on2 = ran_on.clone();
        let ev = ActiveEvent::new(
            &lp,
            Box::new(move || ran_on2.lock().unwrap().push(std::thread::current().id())),
        )
        .unwrap();
        let lp2 = lp.clone();
        let looper = std::thread::spawn(move || {
            let me = std::thread::current().id();
            // SAFETY: loop-thread contract: this looper is the one thread that runs lp; its callbacks (the test's
            // closure) may run here.
            let r = unsafe { lp2.run(EVLOOP_NO_EXIT_ON_EMPTY as i32) };
            (me, r)
        });
        assert!(wait_until(deadline_ms(5_000), || test_hooks::polling(
            key.base()
        )));
        ev.activate();
        let second = std::thread::spawn(move || run(key.base(), EVLOOP_NONBLOCK))
            .join()
            .unwrap();
        assert_eq!(second, -1, "a concurrent run returns -1");
        assert!(wait_until(deadline_ms(5_000), || !ran_on
            .lock()
            .unwrap()
            .is_empty()));
        assert_eq!(lp.loopexit(), 0);
        let (looper_id, r) = looper.join().unwrap();
        assert_eq!(r, 0);
        assert_eq!(
            *ran_on.lock().unwrap(),
            vec![looper_id],
            "the callback ran once, on the loop thread only"
        );
    });
}

// ---- wake protocol (design sec. 2.3) ----

/// Invariant W producer step: only a polling loop is woken, once until it returned from the poll, and for a deadline
/// only when it is earlier than the one the poll sleeps to.
#[test]
fn ev_loop_waker_coalescing_rule() {
    let t = Instant::now();
    let mut s = LoopSched::default();
    assert!(
        !s.wake_needed(true, None),
        "a loop that is not polling is never woken"
    );
    s.polling = true;
    assert!(s.wake_needed(true, None), "the first activation wakes");
    assert!(!s.wake_needed(true, None), "a second activation coalesces");
    assert!(
        !s.wake_needed(false, Some(t)),
        "so does an earlier deadline while a wake is pending"
    );
    s.wake_pending = false;
    s.sleep_until = Some(t + Duration::from_secs(10));
    assert!(
        !s.wake_needed(false, Some(t + Duration::from_secs(20))),
        "a later deadline does not wake"
    );
    assert!(
        s.wake_needed(false, Some(t + Duration::from_secs(5))),
        "an earlier deadline wakes"
    );
    assert_eq!(
        s.sleep_until,
        Some(t + Duration::from_secs(5)),
        "and becomes the sleep deadline"
    );
    s.wake_pending = false;
    s.sleep_until = None;
    assert!(
        s.wake_needed(false, Some(t + Duration::from_secs(60))),
        "any deadline wakes an infinite sleep"
    );
}

/// 100 cross-thread activations made while the loop thread is held inside a callback all run afterwards, and cause no
/// wake at all (the wakes coalesce into none).
/// HK-41 part d (OWNER ruling, docs/audit/batches/C100/HK-41-note.md): exact bound 0. While the loop thread runs a
/// callback it is past the post-poll section, which cleared `polling` (ev_loop.rs, post-poll section), and `polling` is
/// set again only in the pre-poll section of its next blocking poll, which the held thread cannot reach. Both producers
/// (`activate`, `push_activation`) wake only through `LoopSched::wake_needed`, which requires `polling`; so none of the
/// 100 activations wakes. When the callback returns the queue is not empty, so the loop runs them without a blocking
/// poll (a busy pass never sets `polling`). No other producer runs in this test: wakes stay at w0 until all 100 ran.
#[test]
fn ev_loop_waker_coalesces_cross_thread_activations() {
    watchdog("coalesce", deadline_ms(10_000), || {
        let lp = Arc::new(EvLoop::new().expect("EvLoop::new"));
        let key = Key(lp.base() as usize);
        let ran = Arc::new(AtomicUsize::new(0));
        let events: Vec<ActiveEvent> = (0..100)
            .map(|_| {
                let ran = ran.clone();
                ActiveEvent::new(
                    &lp,
                    Box::new(move || {
                        ran.fetch_add(1, Ordering::SeqCst);
                    }),
                )
                .unwrap()
            })
            .collect();
        // the hold: the loop thread reports that it is inside this callback, then blocks until the burst is done (or
        // until the test dropped `release_tx`, on a failed assertion)
        let (entered_tx, entered_rx) = mpsc::channel::<()>();
        let (release_tx, release_rx) = mpsc::channel::<()>();
        let held = ActiveEvent::new(
            &lp,
            Box::new(move || {
                let _ = entered_tx.send(());
                let _ = release_rx.recv();
            }),
        )
        .unwrap();
        let lp2 = lp.clone();
        // SAFETY: loop-thread contract: this looper is the one thread that runs lp; the test's closures may run there.
        let looper = std::thread::spawn(move || unsafe { lp2.run(EVLOOP_NO_EXIT_ON_EMPTY as i32) });
        assert!(wait_until(deadline_ms(5_000), || test_hooks::polling(
            key.base()
        )));
        held.activate();
        entered_rx
            .recv_timeout(deadline_ms(5_000))
            .expect("the loop thread entered the holding callback");
        assert!(
            !test_hooks::polling(key.base()),
            "the held loop thread is not polling"
        );
        let w0 = test_hooks::wakes(key.base());
        for e in &events {
            e.activate();
        }
        let burst = test_hooks::wakes(key.base()) - w0;
        release_tx.send(()).expect("the holding callback waits");
        assert!(
            wait_until(deadline_ms(5_000), || ran.load(Ordering::SeqCst) == 100),
            "every activation ran: {} of 100",
            ran.load(Ordering::SeqCst)
        );
        let wakes = test_hooks::wakes(key.base()) - w0;
        assert_eq!(
            (burst, wakes),
            (0, 0),
            "HK-41: (wakes during the burst, wakes until all ran) for 100 activations of a loop held in a callback"
        );
        lp.loopexit();
        assert_eq!(looper.join().unwrap(), 0);
        drop(held);
        drop(events);
    });
}

/// HK-41 part c (OWNER ruling, docs/audit/batches/C100/HK-41-note.md): the design promise of invariant W (sec. 2.3,
/// ev_loop.rs `LoopSched::wake_needed`) as an inequality that holds at every moment on correct code: Waker::wake calls
/// <= returns from a blocking poll + 1. Why it can never fail: every `wake()` of ev_loop.rs (activate,
/// push_activation, the deadline producers, removal_wake, event_base_free) is called only after its caller turned
/// `wake_pending` from false to true under `state`, which needs `polling`; `polling` is set only in the pre-poll
/// section of a blocking poll and cleared, together with `wake_pending`, only in that poll's post-poll section, where
/// `sleep_returns` counts the return. So each blocking poll holds at most one such turn, every turn but the one of a
/// poll still in progress is followed by a counted return, and reading `wakes` before `sleep_returns` keeps it.
/// The burst: 50 rounds from this (non-loop) thread, each started once the loop is in its blocking poll, of 20
/// activations back to back (odd rounds `activate` of 20 ActiveEvents, even rounds 20 `once_now`); all 1000 run.
/// Kills "wake whenever `polling` is set, ignoring wake_pending" (activate / push_activation): the activations a
/// round makes before the loop's post-poll section then each wake.
#[test]
fn ev_loop_wakes_at_most_one_per_poll_return() {
    watchdog("wakes-per-poll", deadline_ms(30_000), || {
        let lp = Arc::new(EvLoop::new().expect("EvLoop::new"));
        let key = Key(lp.base() as usize);
        let ran = Arc::new(AtomicUsize::new(0));
        let events: Vec<ActiveEvent> = (0..20)
            .map(|_| {
                let ran = ran.clone();
                ActiveEvent::new(
                    &lp,
                    Box::new(move || {
                        ran.fetch_add(1, Ordering::SeqCst);
                    }),
                )
                .unwrap()
            })
            .collect();
        let lp2 = lp.clone();
        // SAFETY: loop-thread contract: this looper is the one thread that runs lp; the test's closures may run there.
        let looper = std::thread::spawn(move || unsafe { lp2.run(EVLOOP_NO_EXIT_ON_EMPTY as i32) });
        for round in 1..=50usize {
            assert!(
                wait_until(deadline_ms(5_000), || test_hooks::polling(key.base())),
                "the loop polls (round {round})"
            );
            if round % 2 == 1 {
                for e in &events {
                    e.activate();
                }
            } else {
                for _ in 0..20 {
                    let ran = ran.clone();
                    assert_eq!(
                        lp.once_now(Box::new(move || {
                            ran.fetch_add(1, Ordering::SeqCst);
                        })),
                        0
                    );
                }
            }
            assert!(
                wait_until(deadline_ms(5_000), || ran.load(Ordering::SeqCst)
                    == 20 * round),
                "every activation ran (round {round})"
            );
            // `wakes` first: a wake counted before the read of `sleep_returns` is covered by it
            let wakes = test_hooks::wakes(key.base());
            let returns = test_hooks::sleep_returns(key.base());
            assert!(
                wakes as u64 <= returns + 1,
                "wakes {wakes} > blocking-poll returns {returns} + 1 (round {round})"
            );
        }
        eprintln!(
            "wakes-per-poll: {} wakes, {} blocking-poll returns, 1000 activations",
            test_hooks::wakes(key.base()),
            test_hooks::sleep_returns(key.base())
        );
        lp.loopexit();
        assert_eq!(looper.join().unwrap(), 0);
        drop(events);
    });
}

// ---- registry ----

/// After event_base_free every key-only function misses (-1, null, 0 or nothing), for the base and for its events;
/// a key never issued misses the same way.
#[test]
fn ev_loop_registry_removal_on_event_base_free() {
    let log: Log = Arc::new(Mutex::new(Vec::new()));
    let c = ctx("t", &log, || {});
    let base = event_base_new();
    assert!(!base.is_null());
    assert_eq!(base as usize & KEY_BASE, KEY_BASE);
    let ev = new_event(base, -1, EV_TIMEOUT, &c);
    let tv = tv_of(Duration::from_secs(60));
    // SAFETY: tv is a live timeval for the call.
    assert_eq!(unsafe { event_add(ev, &tv) }, 0);
    event_base_free(base);
    let never_base = Key(KEY_BASE | 0x0fff_ffff_ffff).base();
    let never_ev = Key(KEY_BASE | 0x0fff_ffff_fffe).ev();
    for b in [base, never_base] {
        assert_eq!(run(b, EVLOOP_NONBLOCK), -1);
        // SAFETY: loop-thread contract (nothing can run: the key misses).
        assert_eq!(unsafe { event_base_dispatch(b) }, -1);
        // SAFETY: a null tv / a live timeval.
        assert_eq!(unsafe { event_base_loopexit(b, std::ptr::null()) }, -1);
        // SAFETY: as above.
        assert_eq!(unsafe { event_base_loopexit(b, &tv) }, -1);
        // SAFETY: on_ctx with a live Ctx; a null tv (the key misses, nothing is stored).
        let r = unsafe {
            event_base_once(
                b,
                -1,
                EV_TIMEOUT as c_short,
                Some(on_ctx),
                arg_of(&c),
                std::ptr::null(),
            )
        };
        assert_eq!(r, -1);
        // SAFETY: as above.
        assert!(unsafe { event_new(b, -1, 0, Some(on_ctx), arg_of(&c)) }.is_null());
        assert_eq!(event_base_got_exit(b), 0);
        assert_eq!(event_base_got_break(b), 0);
        event_base_free(b);
    }
    for e in [ev, never_ev] {
        // SAFETY: a null tv / a live timeval.
        assert_eq!(unsafe { event_add(e, std::ptr::null()) }, -1);
        // SAFETY: as above.
        assert_eq!(unsafe { event_add(e, &tv) }, -1);
        assert_eq!(event_del(e), -1);
        event_active(e, EV_READ as c_int, 0);
        assert_eq!(
            event_pending(
                e,
                (EV_TIMEOUT | EV_READ | EV_WRITE) as c_short,
                std::ptr::null_mut()
            ),
            0
        );
        event_free(e);
    }
    assert!(log.lock().unwrap().is_empty(), "nothing ran");
}

/// The key counter never reuses a key, across bases and events, freed or not.
#[test]
fn ev_loop_keys_never_reused() {
    let log: Log = Arc::new(Mutex::new(Vec::new()));
    let c = ctx("k", &log, || {});
    let mut seen = std::collections::HashSet::new();
    for _ in 0..50 {
        let base = event_base_new();
        assert!(seen.insert(base as usize), "base key reused");
        for _ in 0..4 {
            let ev = new_event(base, -1, EV_TIMEOUT, &c);
            assert!(seen.insert(ev as usize), "event key reused");
            assert_eq!(ev as usize & KEY_BASE, KEY_BASE);
            event_free(ev);
        }
        event_base_free(base);
    }
    let lp = EvLoop::new().unwrap();
    assert!(seen.insert(lp.base() as usize), "EvLoop key reused");
}

/// event_base_free (EvLoop drop) takes the queue, the once events, the events and the timeouts out under the lock and
/// drops them after it: a closure whose drop uses the same loop does not deadlock; nothing pending runs.
#[test]
fn ev_loop_event_base_free_drops_pending_outside_the_lock() {
    watchdog("free-outside-lock", deadline_ms(10_000), || {
        struct Probe(Option<Arc<ActiveEvent>>, Arc<AtomicUsize>);
        impl Drop for Probe {
            fn drop(&mut self) {
                // takes the loop's state lock: a drop under that lock would deadlock here
                if let Some(e) = &self.0 {
                    e.activate();
                }
                self.1.fetch_add(1, Ordering::SeqCst);
            }
        }
        let log: Log = Arc::new(Mutex::new(Vec::new()));
        let c = ctx("once", &log, || {});
        let (a, _b) = readable_pair();
        let lp = EvLoop::new().unwrap();
        let base = lp.base();
        let dropped = Arc::new(AtomicUsize::new(0));
        let user = Arc::new(ActiveEvent::new(&lp, Box::new(|| {})).unwrap());
        // a pending once_now closure and an ActiveEvent closure, each holding a probe
        let p1 = Probe(Some(user.clone()), dropped.clone());
        assert_eq!(lp.once_now(Box::new(move || drop(p1))), 0);
        let p2 = Probe(Some(user.clone()), dropped.clone());
        let holder = ActiveEvent::new(
            &lp,
            Box::new(move || {
                let _ = &p2;
            }),
        )
        .unwrap();
        holder.activate();
        // a pending fd once and a 60 s timeout once
        let tv = tv_of(Duration::from_secs(60));
        // SAFETY: on_ctx with c, which outlives the base; a null tv / a live timeval.
        let r = unsafe {
            event_base_once(
                base,
                a.as_raw_fd(),
                EV_READ as c_short,
                Some(on_ctx),
                arg_of(&c),
                std::ptr::null(),
            )
        };
        assert_eq!(r, 0);
        // SAFETY: as above.
        let r = unsafe {
            event_base_once(
                base,
                -1,
                EV_TIMEOUT as c_short,
                Some(on_ctx),
                arg_of(&c),
                &tv,
            )
        };
        assert_eq!(r, 0);
        let (events, fds, armed, queued) = test_hooks::counts(base);
        assert_eq!(
            (events, fds, armed, queued),
            (4, 1, 1, 2),
            "two ActiveEvents, two once events; one fd; one timeout; two activations"
        );
        drop(lp);
        assert_eq!(
            dropped.load(Ordering::SeqCst),
            2,
            "both probes dropped by the free"
        );
        assert!(log.lock().unwrap().is_empty(), "no once callback ran");
        drop(holder);
        drop(user);
    });
}

// ---- evcompat argument rules ----

/// event_new with EV_SIGNAL, EV_ET or EV_CLOSED, or a None callback, returns null (G10); event_base_once with
/// EV_SIGNAL|EV_PERSIST or no event bits returns -1 (event.c:2066-2067, 2091-2094).
#[test]
fn ev_loop_unsupported_arguments() {
    let log: Log = Arc::new(Mutex::new(Vec::new()));
    let c = ctx("u", &log, || {});
    let base = event_base_new();
    for what in [EV_SIGNAL, EV_ET | EV_READ, EV_CLOSED | EV_READ] {
        // SAFETY: on_ctx with a live Ctx (nothing is stored: null is expected).
        let ev = unsafe { event_new(base, 0, what as c_short, Some(on_ctx), arg_of(&c)) };
        assert!(ev.is_null(), "what {what}");
    }
    // SAFETY: as above.
    assert!(unsafe { event_new(base, -1, EV_TIMEOUT as c_short, None, arg_of(&c)) }.is_null());
    for what in [EV_SIGNAL, EV_PERSIST | EV_TIMEOUT, 0] {
        // SAFETY: as above; a null tv.
        let r = unsafe {
            event_base_once(
                base,
                -1,
                what as c_short,
                Some(on_ctx),
                arg_of(&c),
                std::ptr::null(),
            )
        };
        assert_eq!(r, -1, "once what {what}");
    }
    event_base_free(base);
}

/// event_pending never writes a non-null tv (G2).
#[test]
fn ev_loop_event_pending_leaves_tv_untouched() {
    let log: Log = Arc::new(Mutex::new(Vec::new()));
    let c = ctx("p", &log, || {});
    let base = event_base_new();
    let ev = new_event(base, -1, EV_TIMEOUT, &c);
    let tv = tv_of(Duration::from_secs(30));
    // SAFETY: tv is a live timeval for the call.
    assert_eq!(unsafe { event_add(ev, &tv) }, 0);
    let mut out = timeval {
        tv_sec: 123,
        tv_usec: 456,
    };
    assert_eq!(
        event_pending(ev, EV_TIMEOUT as c_short, &mut out),
        EV_TIMEOUT as c_int
    );
    assert_eq!((out.tv_sec, out.tv_usec), (123, 456));
    event_free(ev);
    event_base_free(base);
}

// ---- deletion during dispatch (G5) ----

/// Two READ events on one readable fd: the newer A runs first and event_del's the older B, which then does not run.
#[test]
fn ev_loop_event_del_of_collected_sibling_skips_it() {
    watchdog("del-sibling", deadline_ms(10_000), || {
        let log: Log = Arc::new(Mutex::new(Vec::new()));
        let (a, _b) = readable_pair();
        let base = event_base_new();
        let b_key = Arc::new(AtomicUsize::new(0));
        let cb = ctx("B", &log, || {});
        let b_key2 = b_key.clone();
        let ca = ctx("A", &log, move || {
            assert_eq!(event_del(Key(b_key2.load(Ordering::SeqCst)).ev()), 0);
        });
        let evb = new_event(base, a.as_raw_fd(), EV_READ | EV_PERSIST, &cb);
        b_key.store(evb as usize, Ordering::SeqCst);
        let eva = new_event(base, a.as_raw_fd(), EV_READ | EV_PERSIST, &ca);
        assert_eq!(add(evb), 0);
        assert_eq!(add(eva), 0);
        assert_eq!(run(base, EVLOOP_ONCE), 0);
        assert_eq!(
            *log.lock().unwrap(),
            vec!["A"],
            "B was deleted before its turn"
        );
        assert_eq!(
            event_pending(evb, EV_READ as c_short, std::ptr::null_mut()),
            0
        );
        event_free(eva);
        event_free(evb);
        event_base_free(base);
    });
}

/// event_del of an event whose activation is queued removes it: C (queued first) deletes X (queued after it).
#[test]
fn ev_loop_event_del_removes_queued_activation() {
    watchdog("del-queued", deadline_ms(10_000), || {
        let log: Log = Arc::new(Mutex::new(Vec::new()));
        let base = event_base_new();
        let x_key = Arc::new(AtomicUsize::new(0));
        let x_key2 = x_key.clone();
        let cc = ctx("C", &log, move || {
            assert_eq!(event_del(Key(x_key2.load(Ordering::SeqCst)).ev()), 0);
        });
        let cx = ctx("X", &log, || {});
        let evc = new_event(base, -1, 0, &cc);
        let evx = new_event(base, -1, 0, &cx);
        x_key.store(evx as usize, Ordering::SeqCst);
        event_active(evc, 0, 0);
        event_active(evx, 0, 0);
        assert_eq!(test_hooks::counts(base).3, 2);
        // nothing left after the pass (event.c:1981-1986): 1
        assert_eq!(run(base, EVLOOP_NONBLOCK), 1);
        assert_eq!(*log.lock().unwrap(), vec!["C"], "X was taken off the queue");
        assert_eq!(test_hooks::counts(base).3, 0);
        event_free(evc);
        event_free(evx);
        event_base_free(base);
    });
}

// ---- level re-arm (G3; r4 H2) ----

/// r4 H2 (golden F1h's case with a MOD count): a ready fd whose two persistent READ events are deleted and re-added by a
/// pre-poll activation runs no callback in pass 1, still gets the level re-arm MOD, and is reported again in pass 2
/// (A2, re-added last, first).
#[test]
fn ev_loop_ready_fd_without_callback_is_rearmed() {
    watchdog("h2-rearm", deadline_ms(10_000), || {
        let log: Log = Arc::new(Mutex::new(Vec::new()));
        let (x, _peer) = readable_pair();
        let base = event_base_new();
        let keys = Arc::new(Mutex::new((0usize, 0usize)));
        let ca = ctx("A", &log, || {});
        let ca2 = ctx("A2", &log, || {});
        let keys2 = keys.clone();
        let cc = ctx("C", &log, move || {
            let (a, a2) = *keys2.lock().unwrap();
            assert_eq!(event_del(Key(a).ev()), 0);
            assert_eq!(add(Key(a).ev()), 0);
            assert_eq!(event_del(Key(a2).ev()), 0);
            assert_eq!(add(Key(a2).ev()), 0);
        });
        let eva = new_event(base, x.as_raw_fd(), EV_READ | EV_PERSIST, &ca);
        let eva2 = new_event(base, x.as_raw_fd(), EV_READ | EV_PERSIST, &ca2);
        let evc = new_event(base, -1, 0, &cc);
        *keys.lock().unwrap() = (eva as usize, eva2 as usize);
        assert_eq!(add(eva), 0);
        assert_eq!(add(eva2), 0);
        event_active(evc, 0, 0);
        let mods0 = test_hooks::rearm_mods(base);
        assert_eq!(run(base, EVLOOP_ONCE), 0);
        assert_eq!(*log.lock().unwrap(), vec!["C"], "pass 1 runs C only");
        assert_eq!(
            test_hooks::rearm_mods(base),
            mods0 + 1,
            "the ready fd got its re-arm MOD although no callback of it ran"
        );
        assert_eq!(run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK), 0);
        assert_eq!(
            *log.lock().unwrap(),
            vec!["C", "A2", "A"],
            "pass 2 serves the fd again"
        );
        for e in [eva, eva2, evc] {
            event_free(e);
        }
        event_base_free(base);
    });
}

/// G3: the level re-arm looks the entry up by fd AND its token: a fd whose entry was removed (its event freed in its
/// own callback) and registered again under a new token (a new event on the same fd) gets no re-arm MOD; the new
/// registration's ADD reports the fd in the next pass.
#[test]
fn ev_loop_level_rearm_skips_entry_with_new_token() {
    watchdog("g3-token", deadline_ms(10_000), || {
        let log: Log = Arc::new(Mutex::new(Vec::new()));
        let (x, _peer) = readable_pair();
        let fd = x.as_raw_fd();
        let base = event_base_new();
        let bkey = Key(base as usize);
        let a_key = Arc::new(AtomicUsize::new(0));
        let b_key = Arc::new(AtomicUsize::new(0));
        let cb = ctx("B", &log, || {});
        let cb_arg = arg_of(&cb) as usize;
        let (a_key2, b_key2) = (a_key.clone(), b_key.clone());
        let ca = ctx("A", &log, move || {
            event_free(Key(a_key2.load(Ordering::SeqCst)).ev());
            // SAFETY: the test's base, run on this thread; cb (on_ctx's Ctx) outlives the event.
            let b = unsafe {
                event_new(
                    bkey.base(),
                    fd,
                    (EV_READ | EV_PERSIST) as c_short,
                    Some(on_ctx),
                    cb_arg as *mut c_void,
                )
            };
            assert_eq!(add(b), 0);
            b_key2.store(b as usize, Ordering::SeqCst);
        });
        let eva = new_event(base, fd, EV_READ | EV_PERSIST, &ca);
        a_key.store(eva as usize, Ordering::SeqCst);
        assert_eq!(add(eva), 0);
        let t0 = test_hooks::fd_token(base, fd).expect("entry");
        let mods0 = test_hooks::rearm_mods(base);
        assert_eq!(run(base, EVLOOP_ONCE), 0);
        assert_eq!(*log.lock().unwrap(), vec!["A"]);
        let t1 = test_hooks::fd_token(base, fd).expect("new entry");
        assert_ne!(t0, t1, "the fd was registered again under a new token");
        assert_eq!(
            test_hooks::rearm_mods(base),
            mods0,
            "no re-arm MOD on the new entry"
        );
        assert_eq!(run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK), 0);
        assert_eq!(
            *log.lock().unwrap(),
            vec!["A", "B"],
            "the ADD of the new entry reports the fd"
        );
        event_free(Key(b_key.load(Ordering::SeqCst)).ev());
        event_base_free(base);
    });
}

// ---- one critical section per turn (r4 H6) ----

struct Race {
    freed: AtomicBool,
    runs: AtomicU64,
    violations: AtomicU64,
}
// SAFETY: arg is the test's Arc<Race>, alive for the whole test (longer than every event and the base).
unsafe extern "C" fn on_race(_fd: c_int, _what: c_short, arg: *mut c_void) {
    // SAFETY: arg is the test's Arc<Race>, alive for the whole test; shared reads and atomics only
    let r = unsafe { &*(arg as *const Race) };
    if r.freed.load(Ordering::SeqCst) {
        r.violations.fetch_add(1, Ordering::SeqCst);
    }
    r.runs.fetch_add(1, Ordering::SeqCst);
}
// 10 000 rounds: the loop thread runs one pass while the test thread frees the round's event at a varying moment and
// then marks it freed; a callback that runs after event_free returned sees the mark
fn race_rounds(fd: Option<i32>) -> (u64, u64) {
    let race = Arc::new(Race {
        freed: AtomicBool::new(false),
        runs: AtomicU64::new(0),
        violations: AtomicU64::new(0),
    });
    let base = event_base_new();
    let bkey = Key(base as usize);
    let (go_tx, go_rx) = mpsc::channel::<bool>();
    let (done_tx, done_rx) = mpsc::channel::<()>();
    let looper = std::thread::spawn(move || {
        while go_rx.recv().unwrap() {
            run(bkey.base(), EVLOOP_ONCE | EVLOOP_NONBLOCK);
            done_tx.send(()).unwrap();
        }
    });
    let arg = Arc::as_ptr(&race) as *mut c_void;
    for round in 0..10_000u32 {
        race.freed.store(false, Ordering::SeqCst);
        let ev = match fd {
            // SAFETY: on_race on the looper (the one thread that runs the base); race outlives the event.
            Some(fd) => unsafe {
                event_new(
                    base,
                    fd,
                    (EV_READ | EV_PERSIST) as c_short,
                    Some(on_race),
                    arg,
                )
            },
            // SAFETY: as above.
            None => unsafe { event_new(base, -1, 0, Some(on_race), arg) },
        };
        assert!(!ev.is_null());
        match fd {
            Some(_) => assert_eq!(add(ev), 0),
            None => event_active(ev, 0, 0),
        }
        go_tx.send(true).unwrap();
        for _ in 0..(round % 97) * 8 {
            std::hint::spin_loop();
        }
        event_free(ev);
        race.freed.store(true, Ordering::SeqCst);
        done_rx.recv().unwrap();
    }
    go_tx.send(false).unwrap();
    looper.join().unwrap();
    event_base_free(base);
    let (runs, violations) = (
        race.runs.load(Ordering::SeqCst),
        race.violations.load(Ordering::SeqCst),
    );
    eprintln!(
        "rw31f H6 race ({}): {runs} callback runs in 10000 rounds, {violations} after event_free",
        if fd.is_some() { "fan-out" } else { "queued" }
    );
    (runs, violations)
}

/// r4 H6: a cross-thread event_free racing the turn of a collected fd event never lets the callback run after
/// event_free returned (the check, the take, the marker and the clone are one critical section; event_free waits).
#[test]
fn ev_loop_event_free_races_fan_out_turn() {
    watchdog("h6-fan-out", deadline_ms(120_000), || {
        let (x, _peer) = readable_pair();
        let (runs, violations) = race_rounds(Some(x.as_raw_fd()));
        assert_eq!(
            violations, 0,
            "a callback ran after event_free returned ({runs} runs)"
        );
    });
}

/// r4 H6: the same for a queued Activation::Event.
#[test]
fn ev_loop_event_free_races_queued_activation() {
    watchdog("h6-queued", deadline_ms(120_000), || {
        let (runs, violations) = race_rounds(None);
        assert_eq!(
            violations, 0,
            "a callback ran after event_free returned ({runs} runs)"
        );
    });
}

// ---- timers: fire gate, persistent timeout, loopexit with a tv ----

/// The fire gate (F6): a socket made readable at 25 ms wakes the loop, but a 50 ms timeout does not run before its
/// deadline (1 ms slack of `fire`).
#[test]
fn ev_loop_socket_wake_does_not_fire_timer_early() {
    watchdog("fire-gate", deadline_ms(10_000), || {
        // HK-42 (2026-11-22, docs/audit/batches/C100/HK-42-note.md): under load the writer's 25 ms write can land after
        // the 50 ms deadline; the timer's loopexit then ends the dispatch before the socket is readable (served by the
        // next dispatch). The fire gate is checked in every attempt; the ordering only in an attempt whose write
        // completed before armed + 49 ms (then the socket must have been read, and before the timer ran). Up to 5
        // attempts, each on a fresh base; none conclusive is a failure.
        let mut landed = Vec::new();
        for _attempt in 1..=5 {
            let (a, b) = UnixStream::pair().unwrap();
            a.set_nonblocking(true).unwrap();
            let base = event_base_new();
            let bkey = Key(base as usize);
            let log: Log = Arc::new(Mutex::new(Vec::new()));
            let fired_at = Arc::new(Mutex::new(None::<Instant>));
            let read_at = Arc::new(Mutex::new(None::<Instant>));
            let ra = read_at.clone();
            let reader = Arc::new(a);
            let reader2 = reader.clone();
            let cr = ctx("read", &log, move || {
                let mut buf = [0u8; 8];
                let _ = (&*reader2).read(&mut buf);
                ra.lock().unwrap().get_or_insert(Instant::now());
            });
            let fa = fired_at.clone();
            let ct = ctx("timer", &log, move || {
                *fa.lock().unwrap() = Some(Instant::now());
                // SAFETY: a null tv.
                unsafe { event_base_loopexit(bkey.base(), std::ptr::null()) };
            });
            let evr = new_event(base, reader.as_raw_fd(), EV_READ | EV_PERSIST, &cr);
            let evt = new_event(base, -1, EV_TIMEOUT, &ct);
            assert_eq!(add(evr), 0);
            let tv = tv_of(Duration::from_millis(50));
            let armed = Instant::now();
            // SAFETY: tv is a live timeval for the call.
            assert_eq!(unsafe { event_add(evt, &tv) }, 0);
            let writer = std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(25));
                (&b).write_all(b"x").unwrap();
                (b, Instant::now())
            });
            // SAFETY: loop-thread contract: the test's callbacks may run here; no other thread runs the base.
            assert_eq!(unsafe { event_base_dispatch(base) }, 0);
            let (_b, written_at) = writer.join().unwrap();
            let read = *read_at.lock().unwrap();
            let fired = fired_at.lock().unwrap().expect("the timer ran");
            assert!(
                fired >= armed + Duration::from_millis(49),
                "timer ran {:?} after arming",
                fired - armed
            );
            event_free(evr);
            event_free(evt);
            event_base_free(base);
            landed.push(written_at - armed);
            if written_at < armed + Duration::from_millis(49) {
                let read = read.expect("the socket callback ran");
                assert!(read < fired, "the socket wake came first");
                return;
            }
        }
        panic!(
            "HK-42: inconclusive: in each of 5 attempts the writer's write completed only at or after armed + 49 ms \
             (written after {landed:?})"
        );
    });
}

/// A persistent timeout fires on every interval until a loopexit with a tv (a one-shot timeout appending the exit)
/// ends the loop; got_exit is set; once(NULL) and once(zero tv) run in the first pass with EV_TIMEOUT.
#[test]
fn ev_loop_timeouts_once_and_loopexit_tv() {
    watchdog("timeouts", deadline_ms(10_000), || {
        static WHAT: AtomicUsize = AtomicUsize::new(0);
        // SAFETY: arg is unused.
        unsafe extern "C" fn on_once(_fd: c_int, what: c_short, _arg: *mut c_void) {
            WHAT.fetch_or(1 << what, Ordering::SeqCst);
        }
        let log: Log = Arc::new(Mutex::new(Vec::new()));
        let base = event_base_new();
        let ct = ctx("tick", &log, || {});
        let evt = new_event(base, -1, EV_TIMEOUT | EV_PERSIST, &ct);
        let every = tv_of(Duration::from_millis(20));
        // SAFETY: every is a live timeval for the call.
        assert_eq!(unsafe { event_add(evt, &every) }, 0);
        let zero = tv_of(Duration::ZERO);
        // SAFETY: on_once ignores its arg; a null tv / a live timeval.
        let r = unsafe {
            event_base_once(
                base,
                -1,
                EV_TIMEOUT as c_short,
                Some(on_once),
                std::ptr::null_mut(),
                std::ptr::null(),
            )
        };
        assert_eq!(r, 0);
        // SAFETY: as above.
        let r = unsafe {
            event_base_once(
                base,
                -1,
                EV_TIMEOUT as c_short,
                Some(on_once),
                std::ptr::null_mut(),
                &zero,
            )
        };
        assert_eq!(r, 0);
        let exit = tv_of(Duration::from_millis(110));
        // SAFETY: exit is a live timeval for the call.
        assert_eq!(unsafe { event_base_loopexit(base, &exit) }, 0);
        assert_eq!(event_base_got_exit(base), 0);
        // SAFETY: loop-thread contract: the test's callbacks may run here; no other thread runs the base.
        assert_eq!(unsafe { event_base_dispatch(base) }, 0);
        assert_eq!(event_base_got_exit(base), 1);
        let ticks = log.lock().unwrap().len();
        assert!(
            (1..=6).contains(&ticks),
            "{ticks} ticks of a 20 ms timer in 110 ms"
        );
        assert_eq!(
            WHAT.load(Ordering::SeqCst),
            1 << EV_TIMEOUT,
            "both once callbacks ran with EV_TIMEOUT"
        );
        assert_eq!(
            event_pending(evt, EV_TIMEOUT as c_short, std::ptr::null_mut()),
            EV_TIMEOUT as c_int,
            "still pending"
        );
        event_free(evt);
        assert_eq!(run(base, EVLOOP_NONBLOCK), 1, "nothing left");
        event_base_free(base);
    });
}

// ---- S1 fix (design addendum S1/S2 sec. 6, 7.1; review M5): helpers that hold the unsafe calls of the new tests ----

fn add_tv(ev: *mut event, d: Duration) -> i32 {
    let tv = tv_of(d);
    // SAFETY: tv is a live, aligned timeval for the call.
    unsafe { event_add(ev, &tv) }
}
/// event_base_once(base, fd, what, cb, arg, NULL)
fn once(base: *mut event_base, fd: i32, what: u32, cb: event_callback_fn, arg: *mut c_void) -> i32 {
    // SAFETY: the callers pass a callback that may run on the base's loop thread (each test names that thread) with an
    // `arg` that outlives the base; a null tv.
    unsafe { event_base_once(base, fd, what as c_short, cb, arg, std::ptr::null()) }
}

/// Review S1-r2 P1 (the L7 class "once(NULL) is an activation, not a timer", event.c:2076-2081, 2096): a once(NULL) made
/// inside a callback runs in the same pass (the final drain of the activations made in the pass); as a 0 ms timer it
/// would wait for the next pass, which one `EVLOOP_ONCE | EVLOOP_NONBLOCK` run never reaches. Mutation: N-L7.
#[test]
fn ev_loop_once_null_from_callback_runs_in_same_pass() {
    watchdog("p1-once-null", deadline_ms(10_000), || {
        let base = event_base_new();
        let log: Log = Arc::new(Mutex::new(Vec::new()));
        let b = ctx("b", &log, || {});
        let (kb, ab) = (Key(base as usize), arg_of(&b) as usize);
        let a = ctx("a", &log, move || {
            assert_eq!(
                0,
                once(kb.base(), -1, EV_TIMEOUT, Some(on_ctx), ab as *mut c_void)
            );
        });
        assert_eq!(0, once(base, -1, EV_TIMEOUT, Some(on_ctx), arg_of(&a)));
        run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK);
        assert_eq!(vec!["a", "b"], *log.lock().unwrap());
        event_base_free(base);
        drop((a, b));
    });
}

/// A callback that signals `entered`, then waits on a gate nobody opens for `hold`, then sets `returned`.
struct Block {
    entered: AtomicBool,
    returned: AtomicBool,
    gate: (Mutex<bool>, std::sync::Condvar),
    hold: Duration,
}
fn block() -> Arc<Block> {
    Arc::new(Block {
        entered: AtomicBool::new(false),
        returned: AtomicBool::new(false),
        gate: (Mutex::new(false), std::sync::Condvar::new()),
        hold: deadline_ms(300),
    })
}
// SAFETY: arg is the test's Arc<Block>, kept alive by the test until its looper has been joined.
unsafe extern "C" fn on_block(_fd: c_int, _what: c_short, arg: *mut c_void) {
    // SAFETY: arg is the test's Arc<Block>, alive until the looper is joined; shared reads and atomics only
    let b = unsafe { &*(arg as *const Block) };
    b.entered.store(true, Ordering::SeqCst);
    let (m, cv) = &b.gate;
    let _ = cv.wait_timeout_while(m.lock().unwrap(), b.hold, |open| !*open);
    b.returned.store(true, Ordering::SeqCst);
}
// K1 case: a looper runs one pass whose callback blocks; the test thread frees the base (and the event) while it runs
fn free_while_callback_runs(use_once: bool) {
    let b = block();
    let arg = Arc::as_ptr(&b) as *mut c_void;
    let base = event_base_new();
    let bkey = Key(base as usize);
    let ev = if use_once {
        assert_eq!(once(base, -1, EV_TIMEOUT, Some(on_block), arg), 0);
        None
    } else {
        // SAFETY: on_block runs on the looper below (the one thread that runs the base); b outlives the looper.
        let ev = unsafe { event_new(base, -1, 0, Some(on_block), arg) };
        assert!(!ev.is_null());
        event_active(ev, 0, 0);
        Some(Key(ev as usize))
    };
    let looper = std::thread::spawn(move || run(bkey.base(), EVLOOP_ONCE | EVLOOP_NONBLOCK));
    assert!(
        wait_until(deadline_ms(5_000), || b.entered.load(Ordering::SeqCst)),
        "the callback started"
    );
    event_base_free(base);
    if let Some(ev) = ev {
        event_free(ev.ev());
    }
    assert!(
        b.returned.load(Ordering::SeqCst),
        "event_base_free returned while the callback still ran on the loop thread"
    );
    let r = looper.join().unwrap();
    assert!(r == 0 || r == -1, "loop result {r}");
}

/// K1: event_base_free from another thread waits while the loop thread runs an event_new callback of the base;
/// after it (and event_free) returned, the callback has returned, so the caller may free `arg`.
#[test]
fn ev_loop_event_base_free_waits_for_running_event_callback() {
    watchdog("k1-event", deadline_ms(10_000), || {
        free_while_callback_runs(false)
    });
}

/// K1: the same for an event_base_once(.., NULL tv) callback (it carries the running marker too).
#[test]
fn ev_loop_event_base_free_waits_for_running_once_callback() {
    watchdog("k1-once", deadline_ms(10_000), || {
        free_while_callback_runs(true)
    });
}

/// K2: event_free of the last fd event from another thread wakes the loop blocked in its poll; loop(0) returns 1.
#[test]
fn ev_loop_cross_thread_free_of_last_fd_event_ends_loop_0() {
    watchdog("k2-del", deadline_ms(10_000), || {
        let log: Log = Arc::new(Mutex::new(Vec::new()));
        let c = ctx("idle", &log, || {});
        let (x, _peer) = UnixStream::pair().unwrap();
        x.set_nonblocking(true).unwrap();
        let base = event_base_new();
        let bkey = Key(base as usize);
        let ev = new_event(base, x.as_raw_fd(), EV_READ | EV_PERSIST, &c);
        assert_eq!(add(ev), 0);
        let (tx, rx) = mpsc::channel();
        let _looper = std::thread::spawn(move || {
            let _ = tx.send(run(bkey.base(), 0));
        });
        assert!(wait_until(deadline_ms(5_000), || test_hooks::polling(base)));
        event_free(ev);
        assert_eq!(
            rx.recv_timeout(deadline_ms(1_000)),
            Ok(1),
            "loop(0) ends when its last fd event is freed from another thread"
        );
        assert!(log.lock().unwrap().is_empty());
        event_base_free(base);
    });
}

/// K2: event_base_free from another thread wakes a loop polling with EVLOOP_NO_EXIT_ON_EMPTY; it returns -1.
#[test]
fn ev_loop_event_base_free_wakes_a_polling_loop() {
    watchdog("k2-free", deadline_ms(10_000), || {
        let base = event_base_new();
        let bkey = Key(base as usize);
        let (tx, rx) = mpsc::channel();
        let _looper = std::thread::spawn(move || {
            let _ = tx.send(run(bkey.base(), EVLOOP_NO_EXIT_ON_EMPTY));
        });
        assert!(wait_until(deadline_ms(5_000), || test_hooks::polling(base)));
        event_base_free(base);
        assert_eq!(
            rx.recv_timeout(deadline_ms(1_000)),
            Ok(-1),
            "the loop of a freed base returns -1"
        );
    });
}

/// Review M5: a callback frees its own base (then its own event): no wait on the loop thread; the loop returns -1 at
/// the top of its next pass.
#[test]
fn ev_loop_callback_frees_its_own_base_returns_minus_one() {
    watchdog("m5-own-free", deadline_ms(5_000), || {
        let log: Log = Arc::new(Mutex::new(Vec::new()));
        let base = event_base_new();
        let bkey = Key(base as usize);
        let ev_key = Arc::new(AtomicUsize::new(0));
        let ev_key2 = ev_key.clone();
        let c = ctx("free", &log, move || {
            event_base_free(bkey.base());
            event_free(Key(ev_key2.load(Ordering::SeqCst)).ev());
        });
        let ev = new_event(base, -1, 0, &c);
        ev_key.store(ev as usize, Ordering::SeqCst);
        event_active(ev, 0, 0);
        assert_eq!(run(base, 0), -1, "the loop of its freed base returns -1");
        assert_eq!(*log.lock().unwrap(), vec!["free"]);
        assert_eq!(run(base, EVLOOP_NONBLOCK), -1, "the key misses now");
    });
}

/// K6: the pre-poll snapshot is a boundary, not a count: C (queued before the poll) deletes X (queued after it) and
/// activates Y; a ready fd event F runs before Y (event.c:3393: Y joins the tail behind the fd activations).
#[test]
fn ev_loop_snapshot_is_a_boundary_not_a_count() {
    watchdog("k6-boundary", deadline_ms(10_000), || {
        let log: Log = Arc::new(Mutex::new(Vec::new()));
        let (f, _peer) = readable_pair();
        let base = event_base_new();
        let keys = Arc::new(Mutex::new((0usize, 0usize)));
        let keys2 = keys.clone();
        let cc = ctx("C", &log, move || {
            let (x, y) = *keys2.lock().unwrap();
            assert_eq!(event_del(Key(x).ev()), 0);
            event_active(Key(y).ev(), 0, 0);
        });
        let cx = ctx("X", &log, || {});
        let cy = ctx("Y", &log, || {});
        let cf = ctx("F", &log, || {});
        let evc = new_event(base, -1, 0, &cc);
        let evx = new_event(base, -1, 0, &cx);
        let evy = new_event(base, -1, 0, &cy);
        let evf = new_event(base, f.as_raw_fd(), EV_READ | EV_PERSIST, &cf);
        *keys.lock().unwrap() = (evx as usize, evy as usize);
        assert_eq!(add(evf), 0);
        event_active(evc, 0, 0);
        event_active(evx, 0, 0);
        assert_eq!(run(base, EVLOOP_ONCE), 0);
        assert_eq!(*log.lock().unwrap(), vec!["C", "F", "Y"]);
        for e in [evc, evx, evy, evf] {
            event_free(e);
        }
        event_base_free(base);
    });
}

// ---- S1 part 2 (design addendum S1/S2 sec. 7.1; review M1, M2, M4, M6): the bridge on a native base ----
mod bridge {
    use super::*;
    use crate::shim::time::milliseconds;
    use crate::timer::Timer;
    use crate::timer_ev::{EvTimerMaker, FdWatch, IoWatch, IO_READ, IO_WRITE};

    // RW-31f S2: the bridge APIs take the evcompat base type (identity; kept so the S1 test bodies stay unchanged)
    fn lt(base: *mut event_base) -> *mut event_base {
        base
    }
    fn loopexit_now(base: *mut event_base) -> i32 {
        // SAFETY: a null tv.
        unsafe { event_base_loopexit(base, std::ptr::null()) }
    }
    // the body of on_block for a Rust callback
    fn hold(b: &Block) {
        b.entered.store(true, Ordering::SeqCst);
        let (m, cv) = &b.gate;
        let _ = cv.wait_timeout_while(m.lock().unwrap(), b.hold, |open| !*open);
        b.returned.store(true, Ordering::SeqCst);
    }

    /// K3: the bridge on a freed native base's key panics with its message (never reaches libevent's event_new).
    #[test]
    #[should_panic(expected = "has no live loop")]
    fn ev_loop_for_base_on_dead_native_key_panics() {
        let base = event_base_new();
        event_base_free(base);
        // RW-31f S2 (F12, D-10601 Q-C): EvTimer::new_raw and the watches use Bridge::find, so a dead key gives a timer
        // that never starts and no watch; Bridge::for_base (the G9 guard) still panics on it
        let mut t = EvTimerMaker::new(lt(base)).create().expect("create");
        t.start_single_shot(milliseconds(1));
        assert!(FdWatch::new(lt(base), 0, Box::new(|_| {})).is_none());
        let _ = crate::timer_ev::Bridge::for_base(lt(base));
    }

    /// Review M6: a dead native key panics also while a bridge of it is still registered (an EvTimer made before the
    /// free holds it); that EvTimer's start on the freed core is a no-op.
    #[test]
    #[should_panic(expected = "has no live loop")]
    fn ev_loop_for_base_on_dead_native_key_with_live_bridge_panics() {
        let base = event_base_new();
        let mut t = EvTimerMaker::new(lt(base)).create().expect("create");
        let core = crate::ev_loop::loop_of(base as usize).expect("live core");
        event_base_free(base);
        t.start_single_shot(milliseconds(10));
        // review S1-r2 P5: the start on the freed core is a no-op, and the bridge-facing API refuses
        assert_eq!(0, core.heap_len());
        assert!(core.watch_fd(0, Box::new(|_| {})).is_err());
        assert!(core
            .add_io_watch(0, Box::new(|_| {}), Box::new(|_| {}))
            .is_none());
        // RW-31f S2: EvTimerMaker uses Bridge::find (no panic, F12); the G9 guard is Bridge::for_base
        let _second = crate::timer_ev::Bridge::for_base(lt(base));
    }

    /// K4: an EvTimer and an evcompat timer with the same delay on one native base fire in arming order, both orders
    /// (one heap, one arming sequence).
    #[test]
    fn ev_loop_ev_timer_and_event_timer_share_one_heap() {
        watchdog("k4-one-heap", deadline_ms(10_000), || {
            for ev_timer_first in [true, false] {
                let log: Log = Arc::new(Mutex::new(Vec::new()));
                let base = event_base_new();
                let ce = ctx("event", &log, || {});
                let evt = new_event(base, -1, EV_TIMEOUT, &ce);
                let mut t = EvTimerMaker::new(lt(base)).create().expect("create");
                let log2 = log.clone();
                t.set_callback(Box::new(move || log2.lock().unwrap().push("EvTimer")));
                if ev_timer_first {
                    t.start_single_shot(milliseconds(20));
                    assert_eq!(add_tv(evt, Duration::from_millis(20)), 0);
                } else {
                    assert_eq!(add_tv(evt, Duration::from_millis(20)), 0);
                    t.start_single_shot(milliseconds(20));
                }
                // HK-38: same delay != same EVLOOP_ONCE batch; only (deadline, seq) order is promised: wait past both
                std::thread::sleep(Duration::from_millis(20 + 10));
                assert_eq!(run(base, EVLOOP_ONCE), 0);
                let want = if ev_timer_first {
                    vec!["EvTimer", "event"]
                } else {
                    vec!["event", "EvTimer"]
                };
                assert_eq!(
                    *log.lock().unwrap(),
                    want,
                    "EvTimer armed first: {ev_timer_first}"
                );
                drop(t);
                event_free(evt);
                event_base_free(base);
            }
        });
    }

    /// K4 / invariant W for the bridge producer: a looper sleeps on a 30 s timeout; another thread starts a 20 ms
    /// EvTimer; it fires within 1 s x k.
    #[test]
    fn ev_loop_ev_timer_start_from_another_thread_wakes() {
        watchdog("k4-wake", deadline_ms(10_000), || {
            let log: Log = Arc::new(Mutex::new(Vec::new()));
            let base = event_base_new();
            let bkey = Key(base as usize);
            let cf = ctx("far", &log, || {});
            let far = new_event(base, -1, EV_TIMEOUT, &cf);
            assert_eq!(add_tv(far, Duration::from_secs(30)), 0);
            let (tx, rx) = mpsc::channel();
            let _looper = std::thread::spawn(move || {
                let _ = tx.send(run(bkey.base(), EVLOOP_ONCE));
            });
            assert!(wait_until(deadline_ms(5_000), || test_hooks::polling(base)));
            let fired = Arc::new(AtomicBool::new(false));
            let fired2 = fired.clone();
            let starter = std::thread::spawn(move || {
                let mut t = EvTimerMaker::new(lt(bkey.base())).create().expect("create");
                let f = fired2.clone();
                t.set_callback(Box::new(move || f.store(true, Ordering::SeqCst)));
                t.start_single_shot(milliseconds(20));
                wait_until(deadline_ms(1_000), || fired2.load(Ordering::SeqCst));
                drop(t);
            });
            assert_eq!(
                rx.recv_timeout(deadline_ms(1_000) + Duration::from_millis(20)),
                Ok(0),
                "the EvTimer started from another thread woke the loop"
            );
            starter.join().unwrap();
            assert!(fired.load(Ordering::SeqCst));
            assert!(log.lock().unwrap().is_empty());
            event_free(far);
            event_base_free(base);
        });
    }

    /// K4 / one running slot: dropping an EvTimer on another thread while the loop thread runs its callback returns
    /// only after the callback returned.
    #[test]
    fn ev_loop_ev_timer_drop_from_another_thread_waits() {
        watchdog("k4-drop", deadline_ms(10_000), || {
            let base = event_base_new();
            let bkey = Key(base as usize);
            let b = block();
            let b2 = b.clone();
            let mut t = EvTimerMaker::new(lt(base)).create().expect("create");
            t.set_callback(Box::new(move || hold(&b2)));
            t.start_single_shot(milliseconds(1));
            let looper = std::thread::spawn(move || run(bkey.base(), EVLOOP_ONCE));
            assert!(wait_until(deadline_ms(5_000), || b
                .entered
                .load(Ordering::SeqCst)));
            drop(t);
            assert!(
                b.returned.load(Ordering::SeqCst),
                "the EvTimer drop returned while its callback still ran on the loop thread"
            );
            assert_eq!(looper.join().unwrap(), 0);
            event_base_free(base);
        });
    }

    /// Review M1: a repeating 20 ms EvTimer on a native base keeps running (its entry is PERSIST, so its turn deletes
    /// nothing; `Armed.repeat` re-arms it): 3 runs within 1 s x k, then its loopexit ends loop(0) with 0.
    #[test]
    fn ev_loop_ev_timer_repeating_runs_again() {
        watchdog("m1-repeat", deadline_ms(10_000), || {
            let base = event_base_new();
            let bkey = Key(base as usize);
            let n = Arc::new(AtomicUsize::new(0));
            let n2 = n.clone();
            let mut t = EvTimerMaker::new(lt(base)).create().expect("create");
            t.set_callback(Box::new(move || {
                if n2.fetch_add(1, Ordering::SeqCst) + 1 == 3 {
                    assert_eq!(loopexit_now(bkey.base()), 0);
                }
            }));
            let start = Instant::now();
            t.start_repeating(milliseconds(20));
            assert_eq!(run(base, 0), 0, "ended by the third run's loopexit");
            assert_eq!(n.load(Ordering::SeqCst), 3);
            assert!(
                start.elapsed() < deadline_ms(1_000),
                "{:?}",
                start.elapsed()
            );
            drop(t);
            event_base_free(base);
        });
    }

    /// K4 / review M4: the epoll call sequence of one watch per fd is today's bridge's (timer_ev.rs:780, 962, 807 for a
    /// FdWatch; 865-867, 940 for an IoWatch, whose `set_armed` always ends in a re-registration).
    #[test]
    fn ev_loop_watch_epoll_sequences_match_bridge() {
        watchdog("m4-epoll", deadline_ms(10_000), || {
            let base = event_base_new();
            // (i) FdWatch: add, two readable passes, drop
            let (x, _xp) = readable_pair();
            let fx = x.as_raw_fd();
            let n = Arc::new(AtomicUsize::new(0));
            let n2 = n.clone();
            let w = FdWatch::new(
                lt(base),
                fx,
                Box::new(move |_| {
                    n2.fetch_add(1, Ordering::SeqCst);
                }),
            )
            .expect("watch");
            assert_eq!(run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK), 0);
            assert_eq!(run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK), 0);
            assert_eq!(n.load(Ordering::SeqCst), 2);
            drop(w);
            assert_eq!(
                test_hooks::epoll_log(base, fx),
                vec![
                    ("ADD", fx, true, false), // register READABLE (timer_ev.rs:780)
                    ("MOD", fx, true, false), // re-register after the callback (962)
                    ("MOD", fx, true, false),
                    ("DEL", fx, false, false), // remove_source (807)
                ],
                "FdWatch"
            );
            // (ii) IoWatch: arm READ, fire, re-arm READ+WRITE in the callback, disarm WRITE, arm READ while armed, disarm
            // WRITE while not armed, drop
            let (y, _yp) = readable_pair();
            let fy = y.as_raw_fd();
            let slot: Arc<Mutex<Option<IoWatch>>> = Arc::new(Mutex::new(None));
            let slot2 = slot.clone();
            let first = Arc::new(AtomicBool::new(true));
            let w = IoWatch::new(
                lt(base),
                fy,
                Box::new(move |_| {
                    if first.swap(false, Ordering::SeqCst) {
                        let g = slot2.lock().unwrap();
                        let w = g.as_ref().expect("watch");
                        w.set_armed(IO_READ, true);
                        w.set_armed(IO_WRITE, true);
                    }
                }),
                Box::new(|_| {}),
            )
            .expect("io watch");
            w.set_armed(IO_READ, true);
            *slot.lock().unwrap() = Some(w);
            assert_eq!(run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK), 0);
            {
                let g = slot.lock().unwrap();
                let w = g.as_ref().unwrap();
                w.set_armed(IO_WRITE, false);
                w.set_armed(IO_READ, true);
                w.set_armed(IO_WRITE, false);
            }
            drop(slot.lock().unwrap().take());
            assert_eq!(
                test_hooks::epoll_log(base, fy),
                vec![
                    ("ADD", fy, true, false), // set_armed(READ): (None, R) register (timer_ev.rs:865)
                    ("DEL", fy, false, false), // fired: disarmed before the callback, nothing armed (940, 867)
                    ("ADD", fy, true, false),  // callback: set_armed(READ)
                    ("MOD", fy, true, true),   // callback: set_armed(WRITE) (866)
                    ("MOD", fy, true, false),  // set_armed(WRITE, false)
                    ("MOD", fy, true, false), // set_armed(READ, true) while READ is armed: still a MOD
                    ("MOD", fy, true, false), // set_armed(WRITE, false) while WRITE is not armed: still a MOD
                    ("DEL", fy, false, false), // drop (807)
                ],
                "IoWatch"
            );
            event_base_free(base);
        });
    }

    /// Io rule 2 (DEV timer_ev.007, review M2): READ and WRITE fire together; the first callback (WRITE, armed last)
    /// re-arms READ, which is active: READ runs at its turn in this pass and stays armed after it.
    #[test]
    fn ev_loop_io_watch_rearm_while_active_runs_and_stays_armed() {
        watchdog("m2-rearm-active", deadline_ms(10_000), || {
            let log: Log = Arc::new(Mutex::new(Vec::new()));
            let base = event_base_new();
            let (x, _xp) = readable_pair();
            let slot: Arc<Mutex<Option<IoWatch>>> = Arc::new(Mutex::new(None));
            let slot2 = slot.clone();
            let (lr, lw) = (log.clone(), log.clone());
            let w = IoWatch::new(
                lt(base),
                x.as_raw_fd(),
                Box::new(move |_| lr.lock().unwrap().push("R")),
                Box::new(move |_| {
                    lw.lock().unwrap().push("W");
                    let g = slot2.lock().unwrap();
                    g.as_ref().expect("watch").set_armed(IO_READ, true);
                }),
            )
            .expect("io watch");
            w.set_armed(IO_READ, true);
            w.set_armed(IO_WRITE, true);
            *slot.lock().unwrap() = Some(w);
            assert_eq!(run(base, EVLOOP_ONCE | EVLOOP_NONBLOCK), 0);
            assert_eq!(*log.lock().unwrap(), vec!["W", "R"], "READ ran at its turn");
            assert_eq!(
                slot.lock().unwrap().as_ref().unwrap().registered_for_test(),
                Some((true, false)),
                "READ stays armed after its turn; WRITE was not re-armed"
            );
            drop(slot.lock().unwrap().take());
            event_base_free(base);
        });
    }

    /// Io rule 5: an IoWatch with nothing armed keeps loop(0) running (as the bridge's poll event does today).
    #[test]
    fn ev_loop_io_watch_with_nothing_armed_keeps_loop_0_alive() {
        watchdog("io-keepalive", deadline_ms(10_000), || {
            let base = event_base_new();
            let bkey = Key(base as usize);
            let (x, _xp) = UnixStream::pair().unwrap();
            let w = IoWatch::new(lt(base), x.as_raw_fd(), Box::new(|_| {}), Box::new(|_| {}))
                .expect("io watch");
            assert_eq!(test_hooks::io_watches(base), 1);
            let (tx, rx) = mpsc::channel();
            let _looper = std::thread::spawn(move || {
                let _ = tx.send(run(bkey.base(), 0));
            });
            assert_eq!(
                rx.recv_timeout(Duration::from_millis(200)),
                Err(mpsc::RecvTimeoutError::Timeout),
                "loop(0) keeps running while the IoWatch lives"
            );
            assert_eq!(loopexit_now(base), 0);
            assert_eq!(rx.recv_timeout(deadline_ms(1_000)), Ok(0));
            drop(w);
            assert_eq!(test_hooks::io_watches(base), 0);
            event_base_free(base);
        });
    }

    /// K2 for an IoWatch: the drop of the last one (nothing armed) from another thread wakes loop(0), which returns 1.
    #[test]
    fn ev_loop_removal_of_last_io_watch_ends_loop_0() {
        watchdog("k2-io", deadline_ms(10_000), || {
            let base = event_base_new();
            let bkey = Key(base as usize);
            let (x, _xp) = UnixStream::pair().unwrap();
            let w = IoWatch::new(lt(base), x.as_raw_fd(), Box::new(|_| {}), Box::new(|_| {}))
                .expect("io watch");
            let (tx, rx) = mpsc::channel();
            let _looper = std::thread::spawn(move || {
                let _ = tx.send(run(bkey.base(), 0));
            });
            assert!(wait_until(deadline_ms(5_000), || test_hooks::polling(base)));
            drop(w);
            assert_eq!(
                rx.recv_timeout(deadline_ms(1_000)),
                Ok(1),
                "loop(0) ends when its last IoWatch is dropped from another thread"
            );
            event_base_free(base);
        });
    }
}
