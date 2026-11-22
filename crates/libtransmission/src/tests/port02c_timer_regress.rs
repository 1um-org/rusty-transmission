// PORT-02c (D-695, D-697, D-19021): libevent's own regress cases (upstream/third-party/libevent/test/regress.c,
// regress_et.c, regress_minheap.c; libevent 2.1.12) for the timer and fd-watch behaviour transmission relies on,
// migrated to the timer_ev API (EvTimerMaker, Timer) and to the read-watch API of port02c_ev_adapter.rs (bridge
// build: FdWatch; libevent build: event_new EV_READ|EV_PERSIST + event_add, see
// docs/audit/batches/P02/C84-P02c-ev-adapter-lev.rs). This file is byte-identical on both builds and runs unmodified
// on both. Writable events stay raw libevent on both builds: peer_io.rs arms EV_WRITE with event_new on both, and the
// bridge watches reads only. Above each case: the C function and its key lines as `//|` comments (not a 1:1 module:
// no `//@ upstream:` marker). Timing bounds that depend on load are deadlines scaled with TR_TEST_DEADLINE_SCALE (k).
// Case list, in/out reasons and findings: docs/audit/batches/P02/C84-P02c-timer-note.md.
use super::test_fixtures::{test_deadline_scale, waitFor__3};
use crate::ev_loop::evcompat::*;
use crate::shim::time::*;
use crate::timer::*;
use crate::timer_ev::*;
use crate::utils_ev::evhelpers;
use std::cell::{Cell, RefCell};
use std::ffi::{c_short, c_void};
use std::io::{Read, Write};
use std::net::{Shutdown, UdpSocket};
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[path = "port02c_ev_adapter.rs"]
mod adapter;
use adapter::{watch_read, ReadWatch};

//| #define TEST1	"this is a test"
const TEST1: &[u8] = b"this is a test\0"; // written with strlen(TEST1)+1

// ---- harness (regress_main.c basic_test_setup / legacy_test_setup) ----

// a fresh event_base with libevent locking on (as the daemon: tr_session_thread::tr_evthread_init)
fn new_base() -> evhelpers::evbase_unique_ptr {
    <dyn crate::session_thread::tr_session_thread>::tr_evthread_init();
    // SAFETY: event_base_new() takes no arguments; the new base is owned by the handle alone.
    unsafe { evhelpers::evbase_unique_ptr::new(event_base_new()) }
}
// TR_TEST_DEADLINE_SCALE
fn k() -> i64 {
    i64::from(test_deadline_scale())
}
//| 		if (evutil_socketpair(AF_UNIX, SOCK_STREAM, 0, spair) == -1) {
//| 		if (evutil_make_socket_nonblocking(spair[0]) == -1) {
//| 		if (evutil_make_socket_nonblocking(spair[1]) == -1) {
fn pair() -> (Arc<UnixStream>, Arc<UnixStream>) {
    let (a, b) = UnixStream::pair().expect("socketpair");
    a.set_nonblocking(true).unwrap();
    b.set_nonblocking(true).unwrap();
    (Arc::new(a), Arc::new(b))
}
// event_base_loop(base, flags)
fn run_loop(base: *mut event_base, flags: u32) -> i32 {
    // SAFETY: base is the live base of the calling case.
    unsafe { event_base_loop(base, flags as i32) }
}
// one non-blocking pass of the loop
fn pass(base: *mut event_base) -> i32 {
    run_loop(base, EVLOOP_ONCE | EVLOOP_NONBLOCK)
}
// run the loop until test() holds; deadline msec * k
fn run_until(base: *mut event_base, test: &mut dyn FnMut() -> bool, msec: i64) -> bool {
    waitFor__3(base, test, milliseconds(msec * k()))
}
// run the loop for msec (nothing expected to happen)
fn run_for(base: *mut event_base, msec: i64) {
    waitFor__3(base, &mut || false, milliseconds(msec));
}
fn msec_between(a: Instant, b: Instant) -> i64 {
    b.saturating_duration_since(a).as_millis() as i64
}
//| #define test_timeval_diff_leq(tv1, tv2, diff, tolerance)		\
//| 	tt_int_op(labs(timeval_msec_diff((tv1), (tv2)) - diff), <=, tolerance)
//| #define test_timeval_diff_eq(tv1, tv2, diff)				\
//| 	test_timeval_diff_leq((tv1), (tv2), (diff), 50)
// the lower bound as in C; the upper bound is a deadline, so it is scaled (k)
fn expect_diff_eq(what: &str, actual: i64, diff: i64) {
    assert!(
        actual >= diff - 50,
        "{what}: {actual} ms, expected {diff} +- 50 ms (lower bound)"
    );
    assert!(
        actual <= diff + 50 * k(),
        "{what}: {actual} ms, expected {diff} +- 50 ms (upper bound scaled by k={})",
        k()
    );
}
type Slot = Arc<Mutex<Option<ReadWatch>>>;
// event_del(ev) of a read watch, also from inside its own callback
fn del(slot: &Slot) {
    let w = slot.lock().unwrap().take();
    drop(w);
}
fn new_timer(maker: &mut EvTimerMaker, cb: impl FnMut() + 'static) -> Box<dyn Timer> {
    let mut t = maker.create().expect("EvTimerMaker::create");
    t.set_callback(crate::tests::bug95_regress::local_callback(cb));
    t
}
fn new_timer_send(maker: &mut EvTimerMaker, cb: impl FnMut() + Send + 'static) -> Box<dyn Timer> {
    let mut t = maker.create().expect("EvTimerMaker::create");
    t.set_callback(Box::new(cb));
    t
}

// =====================================================================================================================
// Timers
// =====================================================================================================================

//| static void
//| timeout_cb(evutil_socket_t fd, short event, void *arg)
//| {
//| 	evutil_gettimeofday(&tcalled, NULL);
//| }
//| static void
//| test_simpletimeout(void)
//| 	tv.tv_usec = 200*1000;
//| 	evutil_timerclear(&tcalled);
//| 	evtimer_set(&ev, timeout_cb, NULL);
//| 	evtimer_add(&ev, &tv);
//| 	evutil_gettimeofday(&tset, NULL);
//| 	event_dispatch();
//| 	test_timeval_diff_eq(&tset, &tcalled, 200);
// one-shot: fires once, 200 ms after it was armed
#[test]
fn test_simpletimeout() {
    let base = new_base();
    let mut maker = EvTimerMaker::new(base.get());
    let tcalled: Rc<Cell<Option<Instant>>> = Default::default();
    let ncalls = Rc::new(Cell::new(0usize));
    let (tc, n) = (tcalled.clone(), ncalls.clone());
    let mut ev = new_timer(&mut maker, move || {
        tc.set(Some(Instant::now()));
        n.set(n.get() + 1);
    });
    ev.start_single_shot(milliseconds(200));
    let tset = Instant::now();
    // event_dispatch() returns once no event is left: the one-shot timer fired and is not pending any more
    assert!(run_until(base.get(), &mut || tcalled.get().is_some(), 5000));
    run_for(base.get(), 100);
    expect_diff_eq("timeout", msec_between(tset, tcalled.get().unwrap()), 200);
    assert_eq!(1, ncalls.get());
}

//| static void
//| periodic_timeout_cb(evutil_socket_t fd, short event, void *arg)
//| 	(*count)++;
//| 	if (*count == 6) {
//| 		test_ok = 1;
//| 		event_base_loopexit(global_base, NULL);
//| static void
//| test_persistent_timeout(void)
//| 	tv.tv_usec = 10000;
//| 	event_assign(&ev, global_base, -1, EV_TIMEOUT|EV_PERSIST,
//| 	    periodic_timeout_cb, &count);
//| 	event_add(&ev, &tv);
//| 	event_dispatch();
//| 	event_del(&ev);
// repeating (EV_PERSIST): fires every 10 ms until deleted. The Timer API has no loop exit: the callback stops its own
// timer at the 6th call (delete inside the callback), and the count stays 6 afterwards
#[test]
fn test_persistent_timeout() {
    let base = new_base();
    let mut maker = EvTimerMaker::new(base.get());
    let count = Rc::new(Cell::new(0usize));
    let test_ok = Rc::new(Cell::new(false));
    let ev: Rc<RefCell<Option<Box<dyn Timer>>>> = Default::default();
    let (c, ok, me) = (count.clone(), test_ok.clone(), Rc::downgrade(&ev));
    *ev.borrow_mut() = Some(new_timer(&mut maker, move || {
        c.set(c.get() + 1);
        if c.get() == 6 {
            ok.set(true);
            me.upgrade().unwrap().borrow_mut().as_mut().unwrap().stop();
        }
    }));
    ev.borrow_mut()
        .as_mut()
        .unwrap()
        .start_repeating(milliseconds(10));
    assert!(run_until(base.get(), &mut || test_ok.get(), 5000));
    run_for(base.get(), 100);
    ev.borrow_mut().as_mut().unwrap().stop();
    assert!(test_ok.get());
    assert_eq!(6, count.get());
}

//| static void
//| test_persistent_timeout_jump(void *ptr)
//| 	struct timeval msec100 = { 0, 100 * 1000 };
//| 	struct timeval msec50 = { 0, 50 * 1000 };
//| 	struct timeval msec300 = { 0, 300 * 1000 };
//| 	event_assign(&ev, data->base, -1, EV_PERSIST, periodic_timeout_cb, &count);
//| 	event_add(&ev, &msec100);
//| 	/* Wait for a bit */
//| 	evutil_usleep_(&msec300);
//| 	event_base_loopexit(data->base, &msec50);
//| 	event_base_dispatch(data->base);
//| 	tt_int_op(count, ==, 1);
// a repeating timer whose loop did not run for 3 intervals fires once, not once per missed interval
// (event_persist_closure: run_at in the past -> now + interval). Times scaled by k, ratio kept.
#[test]
fn test_persistent_timeout_jump() {
    let base = new_base();
    let mut maker = EvTimerMaker::new(base.get());
    let count = Rc::new(Cell::new(0usize));
    let c = count.clone();
    let mut ev = new_timer(&mut maker, move || c.set(c.get() + 1));
    ev.start_repeating(milliseconds(100 * k()));
    std::thread::sleep(Duration::from_millis((300 * k()) as u64));
    run_for(base.get(), 50 * k());
    assert_eq!(1, count.get());
    ev.stop();
}

//| static void
//| simple_read_cb(evutil_socket_t fd, short event, void *arg)
//| 	if (len) {
//| 		if (!called) {
//| 			if (event_add(arg, NULL) == -1)
//| 				exit(1);
//| 		}
//| 	} else if (called == 1)
//| 		test_ok = 1;
//| 	called++;
// re-arm inside the callback: a one-shot event added again from its own callback fires again, in a later pass of the
// loop (timeout_process ran before the callbacks of this pass), and not a third time
#[test]
fn simple_read_cb_readd_in_callback() {
    let base = new_base();
    let mut maker = EvTimerMaker::new(base.get());
    let called = Rc::new(Cell::new(0usize));
    let ev: Rc<RefCell<Option<Box<dyn Timer>>>> = Default::default();
    let (c, me) = (called.clone(), Rc::downgrade(&ev));
    *ev.borrow_mut() = Some(new_timer(&mut maker, move || {
        if c.get() == 0 {
            me.upgrade()
                .unwrap()
                .borrow_mut()
                .as_mut()
                .unwrap()
                .start_single_shot(milliseconds(0));
        }
        c.set(c.get() + 1);
    }));
    ev.borrow_mut()
        .as_mut()
        .unwrap()
        .start_single_shot(milliseconds(0));
    let deadline = Instant::now() + Duration::from_millis((5000 * k()) as u64);
    while called.get() == 0 && Instant::now() < deadline {
        pass(base.get());
    }
    assert_eq!(1, called.get()); // the pass that ran the first call did not run the re-added one
    assert!(run_until(base.get(), &mut || called.get() == 2, 5000));
    run_for(base.get(), 100);
    assert_eq!(2, called.get());
}

//| static void incr_arg_cb(evutil_socket_t fd, short what, void *arg)
//| 	++*intptr;
//| static void remove_timers_cb(evutil_socket_t fd, short what, void *arg)
//| 	event_remove_timer(ep[0]);
//| 	event_remove_timer(ep[1]);
//| static void
//| test_event_remove_timeout(void *ptr)
//| 	ev[1] = evtimer_new(base, incr_arg_cb, &ev1_fired);
//| 	ev[2] = evtimer_new(base, remove_timers_cb, ev);
//| 	event_add(ev[2], &ms25); /* remove timers */
//| 	event_add(ev[1], &ms75); /* timer */
//| 	event_add(ev[3], &ms125); /* timeout. */
//| 	event_base_dispatch(base);
//| 	tt_int_op(ev1_fired, ==, 0);
// delete inside a callback: a timer stopped from another timer's callback before its deadline never fires
// (the fd half of the C case, ev[0] with a read timeout, is out: FdWatch has no timeout)
#[test]
fn test_event_remove_timeout() {
    let base = new_base();
    let mut maker = EvTimerMaker::new(base.get());
    let ev1_fired = Rc::new(Cell::new(0usize));
    let ev3_fired = Rc::new(Cell::new(false));
    let f1 = ev1_fired.clone();
    let ev1 = Rc::new(RefCell::new(new_timer(&mut maker, move || {
        f1.set(f1.get() + 1)
    })));
    let e1 = ev1.clone();
    let mut ev2 = new_timer(&mut maker, move || e1.borrow_mut().stop());
    let f3 = ev3_fired.clone();
    let mut ev3 = new_timer(&mut maker, move || f3.set(true));
    ev2.start_single_shot(milliseconds(25));
    ev1.borrow_mut().start_single_shot(milliseconds(75));
    ev3.start_single_shot(milliseconds(125));
    assert!(run_until(base.get(), &mut || ev3_fired.get(), 5000));
    run_for(base.get(), 100);
    assert_eq!(0, ev1_fired.get());
}

//| static void
//| timeout_called_once_cb(evutil_socket_t fd, short event, void *arg)
//| 	called += 100;
//| static void
//| immediate_called_twice_cb(evutil_socket_t fd, short event, void *arg)
//| 	called += 1000;
//| static void
//| read_called_once_cb(evutil_socket_t fd, short event, void *arg)
//| 	called += 1;
//| static void
//| test_event_once(void *ptr)
//| 	tv.tv_usec = 50*1000;
//| 	r = event_base_once(data->base, data->pair[0], EV_READ,
//| 	    read_called_once_cb, NULL, NULL);
//| 	r = event_base_once(data->base, -1, EV_TIMEOUT,
//| 	    timeout_called_once_cb, NULL, &tv);
//| 	r = event_base_once(data->base, -1, 0, NULL, NULL, NULL);
//| 	tt_int_op(r, <, 0);
//| 	r = event_base_once(data->base, -1, EV_TIMEOUT,
//| 	    immediate_called_twice_cb, NULL, NULL);
//| 	tv.tv_usec = 0;
//| 	r = event_base_once(data->base, -1, EV_TIMEOUT,
//| 	    immediate_called_twice_cb, NULL, &tv);
//| 	if (write(data->pair[1], TEST1, strlen(TEST1)+1) < 0) {
//| 	shutdown(data->pair[1], EVUTIL_SHUT_WR);
//| 	event_base_dispatch(data->base);
//| 	tt_int_op(called, ==, 2101);
// zero timeouts: a timer armed with 0 ms (NULL tv and a zero tv in C) fires once, as do a 50 ms one-shot and a one-shot
// read watch (the persistent watch deletes itself in its callback). The event_base_once(-1, 0, NULL) error line has no
// counterpart at the Timer API (out).
#[test]
fn test_event_once() {
    let base = new_base();
    let mut maker = EvTimerMaker::new(base.get());
    let (p0, p1) = pair();
    let called = Arc::new(AtomicUsize::new(0));
    let slot: Slot = Default::default();
    let (c, s) = (called.clone(), slot.clone());
    *slot.lock().unwrap() = watch_read(
        base.get(),
        p0.as_raw_fd(),
        Box::new(move |_| {
            c.fetch_add(1, Ordering::SeqCst);
            del(&s);
        }),
    );
    assert!(slot.lock().unwrap().is_some());
    let c = called.clone();
    let mut t50 = new_timer(&mut maker, move || {
        c.fetch_add(100, Ordering::SeqCst);
    });
    t50.start_single_shot(milliseconds(50));
    let c = called.clone();
    let mut imm1 = new_timer(&mut maker, move || {
        c.fetch_add(1000, Ordering::SeqCst);
    });
    imm1.start_single_shot(milliseconds(0));
    let c = called.clone();
    let mut imm2 = new_timer(&mut maker, move || {
        c.fetch_add(1000, Ordering::SeqCst);
    });
    imm2.start_single_shot(milliseconds(0));
    (&*p1).write_all(TEST1).unwrap();
    p1.shutdown(Shutdown::Write).unwrap();
    assert!(run_until(
        base.get(),
        &mut || called.load(Ordering::SeqCst) >= 2101,
        5000
    ));
    run_for(base.get(), 100);
    assert_eq!(2101, called.load(Ordering::SeqCst));
}

//| static void
//| test_heap_randomized(void *ptr)
//| 	for (i = 0; i < 1024; ++i) {
//| 		inserted[i] = malloc(sizeof(struct event));
//| 		set_random_timeout(inserted[i]);
//| 		min_heap_push_(&heap, inserted[i]);
//| 	last_e = min_heap_pop_(&heap);
//| 	while (1) {
//| 		e = min_heap_pop_(&heap);
//| 		tt_want(evutil_timercmp(&last_e->ev_timeout,
//| 			&e->ev_timeout, <=));
// (regress_minheap.c) deadline order at the timer API: timers armed in a pseudo-random order fire in deadline order;
// four zero-timeout timers come first (their order among themselves is not asserted: DEV timer_ev.004, libevent runs
// ties in heap order, the bridge in start order). Deadlines 10*k ms apart; the C case's erase half is not at the API.
#[test]
fn test_heap_randomized_fire_order() {
    let base = new_base();
    let mut maker = EvTimerMaker::new(base.get());
    let log: Rc<RefCell<Vec<i64>>> = Default::default();
    let mut intervals: Vec<i64> = vec![0, 0, 0, 0];
    intervals.extend((1..=60).map(|i| i * 10 * k()));
    // test_weakrand-style shuffle (deterministic)
    let mut seed: u32 = 12345;
    for i in (1..intervals.len()).rev() {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        intervals.swap(i, (seed >> 16) as usize % (i + 1));
    }
    let mut timers = Vec::new();
    for &iv in &intervals {
        let l = log.clone();
        timers.push(new_timer(&mut maker, move || l.borrow_mut().push(iv)));
    }
    for (t, &iv) in timers.iter_mut().zip(&intervals) {
        t.start_single_shot(milliseconds(iv));
    }
    assert!(run_until(
        base.get(),
        &mut || log.borrow().len() >= intervals.len(),
        5000
    ));
    let got = log.borrow().clone();
    assert_eq!(intervals.len(), got.len());
    for w in got.windows(2) {
        assert!(w[0] <= w[1], "fire order not by deadline: {got:?}");
    }
}

//| static void* del_wait_thread(void *arg)
//| 	event_dispatch();
//| static void
//| del_wait_cb(evutil_socket_t fd, short event, void *arg)
//| 	struct timeval delay = { 0, 300*1000 };
//| 	evutil_usleep_(&delay);
//| 	++test_ok;
//| static void
//| test_del_wait(void)
//| 		evutil_gettimeofday(&tv_start, NULL);
//| 		event_del(&ev);
//| 		evutil_gettimeofday(&tv_end, NULL);
//| 		test_timeval_diff_eq(&tv_start, &tv_end, 270);
//| 	tt_int_op(test_ok, ==, 1);
// timer half: stopping a timer from another thread while its callback runs on the loop thread waits for the callback
// to return. The C case sleeps 30 ms for the callback to start; here the deleting thread waits for the callback's
// start, so the delete waits about 300 ms (the C 270 + its 30 ms sleep), lower bound 300 - 50.
#[test]
fn test_del_wait_timer() {
    let base = new_base();
    let b = base.get() as usize;
    let in_cb = Arc::new(AtomicBool::new(false));
    let test_ok = Arc::new(AtomicUsize::new(0));
    let del_ms = Arc::new(AtomicI64::new(-1));
    let (in2, ok2, d2) = (in_cb.clone(), test_ok.clone(), del_ms.clone());
    let deleter = std::thread::spawn(move || {
        let mut maker = EvTimerMaker::new(b as *mut event_base);
        let (in3, ok3) = (in2.clone(), ok2.clone());
        let mut ev = new_timer_send(&mut maker, move || {
            in3.store(true, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(300));
            ok3.fetch_add(1, Ordering::SeqCst);
        });
        ev.start_repeating(milliseconds(10));
        let deadline = Instant::now() + Duration::from_millis((5000 * k()) as u64);
        while !in2.load(Ordering::SeqCst) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(1));
        }
        let tv_start = Instant::now();
        ev.stop();
        d2.store(msec_between(tv_start, Instant::now()), Ordering::SeqCst);
        drop(ev);
    });
    let finished = run_until(base.get(), &mut || del_ms.load(Ordering::SeqCst) >= 0, 5000);
    deleter.join().unwrap();
    assert!(finished);
    run_for(base.get(), 50);
    expect_diff_eq(
        "stop while the callback runs",
        del_ms.load(Ordering::SeqCst),
        300,
    );
    assert_eq!(1, test_ok.load(Ordering::SeqCst));
}

//| static void
//| test_event_once_never(void *ptr)
//| 	/* Have one trigger in 10 seconds (don't worry, because) */
//| 	tv.tv_sec = 10;
//| 	event_base_once(data->base, -1, EV_TIMEOUT,
//| 	    timeout_called_once_cb, NULL, &tv);
//| 	/* But shut down the base in 75 msec. */
//| 	tv.tv_usec = 75*1000;
//| 	event_base_loopexit(data->base, &tv);
//| 	event_base_dispatch(data->base);
//| 	tt_int_op(called, ==, 0);
// close while armed (timer): a 10 s timer does not fire in 75 ms, and once dropped while armed it never fires
#[test]
fn test_event_once_never() {
    let base = new_base();
    let mut maker = EvTimerMaker::new(base.get());
    let called = Rc::new(Cell::new(0usize));
    let c = called.clone();
    let mut ev = new_timer(&mut maker, move || c.set(c.get() + 100));
    ev.start_single_shot(milliseconds(10_000));
    run_for(base.get(), 75);
    assert_eq!(0, called.get());
    drop(ev);
    run_for(base.get(), 50);
    assert_eq!(0, called.get());
}

// =====================================================================================================================
// Read watches (adapter) and writable events (raw libevent on both builds)
// =====================================================================================================================

//| static void
//| test_simpleread(void)
//| 	if (write(pair[0], TEST1, strlen(TEST1)+1) < 0) {
//| 	shutdown(pair[0], EVUTIL_SHUT_WR);
//| 	event_set(&ev, pair[1], EV_READ, simple_read_cb, &ev);
//| 	if (event_add(&ev, NULL) == -1)
//| 	event_dispatch();
//| (simple_read_cb above: data on the first call, EOF on the second: test_ok)
// readable: the watch reports the data, then the EOF. The C event is one-shot and re-added once in its callback; the
// watch is persistent, so the callback deletes it at EOF (or it would report the EOF on every pass)
#[test]
fn test_simpleread() {
    let base = new_base();
    let (p0, p1) = pair();
    let called = Arc::new(AtomicUsize::new(0));
    let test_ok = Arc::new(AtomicBool::new(false));
    (&*p0).write_all(TEST1).unwrap();
    p0.shutdown(Shutdown::Write).unwrap();
    let slot: Slot = Default::default();
    let (c, ok, s, rd) = (called.clone(), test_ok.clone(), slot.clone(), p1.clone());
    *slot.lock().unwrap() = watch_read(
        base.get(),
        p1.as_raw_fd(),
        Box::new(move |_| {
            let mut buf = [0u8; 256];
            let len = (&*rd).read(&mut buf).map_or(-1, |n| n as i64);
            // len != 0: the C one-shot event is re-added here; the watch stays armed
            if len == 0 {
                if c.load(Ordering::SeqCst) == 1 {
                    ok.store(true, Ordering::SeqCst);
                }
                del(&s);
            }
            c.fetch_add(1, Ordering::SeqCst);
        }),
    );
    assert!(slot.lock().unwrap().is_some());
    assert!(run_until(
        base.get(),
        &mut || slot.lock().unwrap().is_none(),
        5000
    ));
    run_for(base.get(), 50);
    assert!(test_ok.load(Ordering::SeqCst));
    assert_eq!(2, called.load(Ordering::SeqCst));
}

//| static void
//| simple_write_cb(evutil_socket_t fd, short event, void *arg)
//| 	len = write(fd, TEST1, strlen(TEST1) + 1);
//| 	if (len == -1)
//| 		test_ok = 0;
//| 	else
//| 		test_ok = 1;
extern "C" fn simple_write_cb(fd: std::ffi::c_int, _event: c_short, arg: *mut c_void) {
    // SAFETY: arg is the AtomicUsize of the calling case, alive until after event_free.
    let test_ok = unsafe { &*(arg as *const AtomicUsize) };
    // SAFETY: fd is the case's live socket; TEST1 is a valid buffer of that length.
    let len = unsafe { libc::write(fd, TEST1.as_ptr() as *const c_void, TEST1.len()) };
    test_ok.store(if len == -1 { 0 } else { 1 }, Ordering::SeqCst);
}
//| static void
//| test_simplewrite(void)
//| 	event_set(&ev, pair[0], EV_WRITE, simple_write_cb, &ev);
//| 	if (event_add(&ev, NULL) == -1)
//| 	event_dispatch();
// writable (raw libevent EV_WRITE, as peer_io.rs uses it on both builds)
#[test]
fn test_simplewrite() {
    let base = new_base();
    let (p0, _p1) = pair();
    let test_ok = AtomicUsize::new(2);
    // SAFETY: base and the socket are live; test_ok outlives the event (freed below).
    let ev = unsafe {
        event_new(
            base.get(),
            p0.as_raw_fd(),
            EV_WRITE as c_short,
            Some(simple_write_cb),
            &test_ok as *const AtomicUsize as *mut c_void,
        )
    };
    assert!(!ev.is_null());
    // SAFETY: ev is the event made above.
    assert_eq!(0, unsafe { event_add(ev, std::ptr::null()) });
    assert!(run_until(
        base.get(),
        &mut || test_ok.load(Ordering::SeqCst) != 2,
        5000
    ));
    // SAFETY: ev is freed once, here.
    unsafe { event_free(ev) };
    assert_eq!(1, test_ok.load(Ordering::SeqCst));
}

//| static char wbuf[4096];
//| static char rbuf[4096];
//| static int woff;
//| static int roff;
//| static int usepersist;
//| static void
//| multiple_write_cb(evutil_socket_t fd, short event, void *arg)
struct Writer {
    ev: *mut event,
    sock: Arc<UnixStream>,
    wbuf: Vec<u8>,
    woff: usize,
    usepersist: bool,
}
extern "C" fn multiple_write_cb(_fd: std::ffi::c_int, _event: c_short, arg: *mut c_void) {
    // SAFETY: arg is the Writer of the calling case, alive until after event_free of w.ev.
    let w = unsafe { &mut *(arg as *mut Writer) };
    //| 	len = 128;
    let mut len = 128;
    //| 	if (woff + len >= (int)sizeof(wbuf))
    //| 		len = sizeof(wbuf) - woff;
    if w.woff + len >= w.wbuf.len() {
        len = w.wbuf.len() - w.woff;
    }
    //| 	len = write(fd, wbuf + woff, len);
    //| 	if (len == -1) {
    //| 		fprintf(stderr, "%s: write\n", __func__);
    //| 		if (usepersist)
    //| 			event_del(ev);
    //| 		return;
    let n = match (&*w.sock).write(&w.wbuf[w.woff..w.woff + len]) {
        Ok(n) => n,
        Err(e) => {
            eprintln!("multiple_write_cb: write: {e}");
            if w.usepersist {
                // SAFETY: w.ev is the live event of this callback.
                unsafe { event_del(w.ev) };
            }
            return;
        }
    };
    //| 	woff += len;
    w.woff += n;
    //| 	if (woff >= (int)sizeof(wbuf)) {
    //| 		shutdown(fd, EVUTIL_SHUT_WR);
    //| 		if (usepersist)
    //| 			event_del(ev);
    //| 		return;
    if w.woff >= w.wbuf.len() {
        let _ = w.sock.shutdown(Shutdown::Write);
        if w.usepersist {
            // SAFETY: w.ev is the live event of this callback.
            unsafe { event_del(w.ev) };
        }
        return;
    }
    //| 	if (!usepersist) {
    //| 		if (event_add(ev, NULL) == -1)
    //| 			exit(1);
    if !w.usepersist {
        // SAFETY: w.ev is the live event of this callback.
        assert_eq!(0, unsafe { event_add(w.ev, std::ptr::null()) });
    }
}
//| static void
//| multiple_read_cb(evutil_socket_t fd, short event, void *arg)
//| 	len = read(fd, rbuf + roff, sizeof(rbuf) - roff);
//| 	if (len == -1)
//| 		fprintf(stderr, "%s: read\n", __func__);
//| 	if (len <= 0) {
//| 		if (usepersist)
//| 			event_del(ev);
//| 		return;
//| 	roff += len;
//| static void
//| test_persistent(void)
//| 	for (i = 0; i < (int)sizeof(wbuf); i++)
//| 		wbuf[i] = i;
//| 	roff = woff = 0;
//| 	usepersist = 1;
//| 	event_set(&ev, pair[0], EV_WRITE|EV_PERSIST, multiple_write_cb, &ev);
//| 	event_set(&ev2, pair[1], EV_READ|EV_PERSIST, multiple_read_cb, &ev2);
//| 	event_dispatch();
//| 	if (roff == woff)
//| 		test_ok = memcmp(rbuf, wbuf, sizeof(wbuf)) == 0;
// persistent read watch fed by a persistent writable event: 4096 bytes arrive whole and in order, the watch deletes
// itself at EOF
#[test]
fn test_persistent() {
    let base = new_base();
    let (p0, p1) = pair();
    let wbuf: Vec<u8> = (0..4096).map(|i| i as u8).collect();
    // the raw pointer is the only path to the Writer while the event lives (callback and test alike)
    let warg: *mut Writer = Box::into_raw(Box::new(Writer {
        ev: std::ptr::null_mut(),
        sock: p0.clone(),
        wbuf: wbuf.clone(),
        woff: 0,
        usepersist: true,
    }));
    // SAFETY: warg comes from Box::into_raw and is used only through the raw pointer until Box::from_raw below;
    // base and the socket are live, and the Writer outlives the event (event_free comes first).
    unsafe {
        (*warg).ev = event_new(
            base.get(),
            p0.as_raw_fd(),
            (EV_WRITE | EV_PERSIST) as c_short,
            Some(multiple_write_cb),
            warg as *mut c_void,
        );
        assert!(!(*warg).ev.is_null());
        assert_eq!(0, event_add((*warg).ev, std::ptr::null()));
    }
    let rbuf = Arc::new(Mutex::new(Vec::<u8>::new()));
    let slot: Slot = Default::default();
    let (r, s, rd) = (rbuf.clone(), slot.clone(), p1.clone());
    *slot.lock().unwrap() = watch_read(
        base.get(),
        p1.as_raw_fd(),
        Box::new(move |_| {
            let mut buf = [0u8; 4096];
            let room = 4096 - r.lock().unwrap().len();
            let len = match (&*rd).read(&mut buf[..room]) {
                Ok(n) => n as i64,
                Err(e) => {
                    eprintln!("multiple_read_cb: read: {e}");
                    -1
                }
            };
            if len <= 0 {
                del(&s);
                return;
            }
            r.lock().unwrap().extend_from_slice(&buf[..len as usize]);
        }),
    );
    assert!(slot.lock().unwrap().is_some());
    let finished = run_until(base.get(), &mut || slot.lock().unwrap().is_none(), 5000);
    // SAFETY: warg is still the Box::into_raw pointer; the event is freed once, here, so the callback can no longer
    // run, and Box::from_raw then takes the Writer back exactly once.
    let w = unsafe {
        event_free((*warg).ev);
        Box::from_raw(warg)
    };
    assert!(finished);
    let roff = rbuf.lock().unwrap().len();
    assert_eq!(w.woff, roff);
    assert_eq!(wbuf, *rbuf.lock().unwrap());
}

//| struct both {
//| 	struct event ev;
//| 	int nread;
//| };
//| static void
//| combined_write_cb(evutil_socket_t fd, short event, void *arg)
struct Both {
    ev: *mut event,
    sock: Arc<UnixStream>,
    nread: usize,
}
extern "C" fn combined_write_cb(_fd: std::ffi::c_int, _event: c_short, arg: *mut c_void) {
    // SAFETY: arg is a Both of the calling case, alive until after event_free of both.ev.
    let both = unsafe { &mut *(arg as *mut Both) };
    //| 	len = sizeof(buf);
    //| 	if (len > both->nread)
    //| 		len = both->nread;
    //| 	memset(buf, 'q', len);
    let len = both.nread.min(128);
    let buf = [b'q'; 128];
    //| 	len = write(fd, buf, len);
    //| 	if (len == -1)
    //| 		fprintf(stderr, "%s: write\n", __func__);
    //| 	if (len <= 0) {
    //| 		shutdown(fd, EVUTIL_SHUT_WR);
    //| 		return;
    let n = match (&*both.sock).write(&buf[..len]) {
        Ok(n) => n,
        Err(e) => {
            eprintln!("combined_write_cb: write: {e}");
            0
        }
    };
    if n == 0 {
        let _ = both.sock.shutdown(Shutdown::Write);
        return;
    }
    //| 	both->nread -= len;
    //| 	if (event_add(&both->ev, NULL) == -1)
    //| 		exit(1);
    both.nread -= n;
    // SAFETY: both.ev is the live event of this callback.
    assert_eq!(0, unsafe { event_add(both.ev, std::ptr::null()) });
}
//| static void
//| combined_read_cb(evutil_socket_t fd, short event, void *arg)
//| 	len = read(fd, buf, sizeof(buf));
//| 	if (len <= 0)
//| 		return;
//| 	both->nread += len;
//| 	if (event_add(&both->ev, NULL) == -1)
fn combined_reader(
    base: *mut event_base,
    sock: &Arc<UnixStream>,
    nread: &Arc<AtomicUsize>,
) -> Slot {
    let slot: Slot = Default::default();
    let (s, rd, nr) = (slot.clone(), sock.clone(), nread.clone());
    *slot.lock().unwrap() = watch_read(
        base,
        sock.as_raw_fd(),
        Box::new(move |_| {
            let mut buf = [0u8; 128];
            let len = (&*rd).read(&mut buf).map_or(-1, |n| n as i64);
            if len <= 0 {
                // the C one-shot event is not re-added at EOF: the persistent watch is deleted instead
                del(&s);
                return;
            }
            nr.fetch_add(len as usize, Ordering::SeqCst);
        }),
    );
    assert!(slot.lock().unwrap().is_some());
    slot
}
//| static void
//| test_combined(void)
//| 	w1.nread = 4096;
//| 	w2.nread = 8192;
//| 	event_set(&r1.ev, pair[0], EV_READ, combined_read_cb, &r1);
//| 	event_set(&w1.ev, pair[0], EV_WRITE, combined_write_cb, &w1);
//| 	event_set(&r2.ev, pair[1], EV_READ, combined_read_cb, &r2);
//| 	event_set(&w2.ev, pair[1], EV_WRITE, combined_write_cb, &w2);
//| 	event_dispatch();
//| 	if (r1.nread == 8192 && r2.nread == 4096)
//| 		test_ok = 1;
// a read watch and a writable event on the same socket, both directions at once
#[test]
fn test_combined() {
    let base = new_base();
    let (p0, p1) = pair();
    let (r1, r2) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    // raw pointers are the only path to the two Both values while their events live
    let w1: *mut Both = Box::into_raw(Box::new(Both {
        ev: std::ptr::null_mut(),
        sock: p0.clone(),
        nread: 4096,
    }));
    let w2: *mut Both = Box::into_raw(Box::new(Both {
        ev: std::ptr::null_mut(),
        sock: p1.clone(),
        nread: 8192,
    }));
    let slot1 = combined_reader(base.get(), &p0, &r1);
    for (w, sock) in [(w1, &p0), (w2, &p1)] {
        // SAFETY: w comes from Box::into_raw above and is used only through the raw pointer until Box::from_raw
        // below; base and the socket are live, and the Both outlives the event (event_free comes first).
        unsafe {
            (*w).ev = event_new(
                base.get(),
                sock.as_raw_fd(),
                EV_WRITE as c_short,
                Some(combined_write_cb),
                w as *mut c_void,
            );
            assert!(!(*w).ev.is_null());
        }
    }
    let slot2 = combined_reader(base.get(), &p1, &r2);
    // SAFETY: w1 and w2 are the live Box::into_raw pointers and their events were made above.
    unsafe {
        assert_eq!(0, event_add((*w1).ev, std::ptr::null()));
        assert_eq!(0, event_add((*w2).ev, std::ptr::null()));
    }
    let finished = run_until(
        base.get(),
        &mut || slot1.lock().unwrap().is_none() && slot2.lock().unwrap().is_none(),
        5000,
    );
    // SAFETY: each event is freed once, here, so no callback can run after; Box::from_raw then takes each Both back
    // exactly once.
    unsafe {
        event_free((*w1).ev);
        event_free((*w2).ev);
        drop(Box::from_raw(w1));
        drop(Box::from_raw(w2));
    }
    assert!(finished);
    assert_eq!(8192, r1.load(Ordering::SeqCst));
    assert_eq!(4096, r2.load(Ordering::SeqCst));
}

//| static int have_closed = 0;
//| static int premature_event = 0;
//| static void
//| simpleclose_close_fd_cb(evutil_socket_t s, short what, void *ptr)
//| 	evutil_closesocket(*fds[0]);
//| 	evutil_closesocket(*fds[1]);
//| 	have_closed = 1;
//| static void
//| record_event_cb(evutil_socket_t s, short what, void *ptr)
//| 	if (!have_closed)
//| 		premature_event = 1;
//| 	*whatp = what;
extern "C" fn record_write_cb(_s: std::ffi::c_int, what: c_short, ptr: *mut c_void) {
    // SAFETY: ptr is the Record of the calling case, alive until after event_free.
    let r = unsafe { &*(ptr as *const Record) };
    if !r.have_closed.load(Ordering::SeqCst) {
        r.premature_event.store(true, Ordering::SeqCst);
    }
    r.what.store(what as usize, Ordering::SeqCst);
}
#[derive(Default)]
struct Record {
    have_closed: Arc<AtomicBool>,
    premature_event: Arc<AtomicBool>,
    what: AtomicUsize,
}
//| static void
//| test_simpleclose_rw(void *ptr)
//| 	/* Test that a close of FD is detected as a read and as a write. */
//| 	if (evutil_make_socket_nonblocking(pair1[1]) < 0)
//| 	if (evutil_make_socket_nonblocking(pair2[1]) < 0)
//| 	/** Stuff pair2[1] full of data, until write fails */
//| 	closeev = event_new(base, -1, EV_TIMEOUT, simpleclose_close_fd_cb,
//| 	rev = event_new(base, pair1[1], EV_READ, record_event_cb,
//| 	wev = event_new(base, pair2[1], EV_WRITE, record_event_cb,
//| 	tv.tv_usec = 100*1000; /* Close pair1[0] after a little while, and make
//| 			       * sure we get a read event. */
//| 	event_add(closeev, &tv);
//| 	tv.tv_usec = 200*1000;
//| 	event_base_loopexit(base, &tv);
//| 	event_base_loop(base, 0);
//| 	tt_int_op(got_read_on_close, ==, EV_READ);
//| 	tt_int_op(got_write_on_close, ==, EV_WRITE);
//| 	tt_int_op(premature_event, ==, 0);
// close of the peer while armed: detected as readable by the read watch and as writable by the EV_WRITE event, and
// nothing reported before the close. The 200 ms loop exit is a deadline here (scaled); the watch is persistent, so it
// is deleted at the end (the C read event is one-shot). The read watch reports no `what`: got_read_on_close is a flag.
#[test]
fn test_simpleclose_rw() {
    let base = new_base();
    let mut maker = EvTimerMaker::new(base.get());
    let (a0, a1) = UnixStream::pair().unwrap();
    let (b0, b1) = UnixStream::pair().unwrap();
    a1.set_nonblocking(true).unwrap();
    b1.set_nonblocking(true).unwrap();
    let buf = [99u8; 1024];
    loop {
        match (&b1).write(&buf) {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
            Err(e) => panic!("write failed strangely: {e}"),
        }
    }
    let rec = Box::new(Record::default());
    let to_close: Rc<RefCell<Option<(UnixStream, UnixStream)>>> =
        Rc::new(RefCell::new(Some((a0, b0))));
    let (tc, hc) = (to_close.clone(), rec.have_closed.clone());
    let mut closeev = new_timer(&mut maker, move || {
        drop(tc.borrow_mut().take());
        hc.store(true, Ordering::SeqCst);
    });
    let got_read_on_close = Arc::new(AtomicBool::new(false));
    let (g, hc, pe) = (
        got_read_on_close.clone(),
        rec.have_closed.clone(),
        rec.premature_event.clone(),
    );
    let rev = watch_read(
        base.get(),
        a1.as_raw_fd(),
        Box::new(move |_| {
            if !hc.load(Ordering::SeqCst) {
                pe.store(true, Ordering::SeqCst);
            }
            g.store(true, Ordering::SeqCst);
        }),
    );
    assert!(rev.is_some());
    // SAFETY: base and the socket are live; rec outlives the event (freed below).
    let wev = unsafe {
        event_new(
            base.get(),
            b1.as_raw_fd(),
            EV_WRITE as c_short,
            Some(record_write_cb),
            &*rec as *const Record as *mut c_void,
        )
    };
    assert!(!wev.is_null());
    closeev.start_single_shot(milliseconds(100));
    // SAFETY: wev is the event made above.
    assert_eq!(0, unsafe { event_add(wev, std::ptr::null()) });
    let finished = run_until(
        base.get(),
        &mut || got_read_on_close.load(Ordering::SeqCst) && rec.what.load(Ordering::SeqCst) != 0,
        200,
    );
    drop(rev);
    // SAFETY: wev is freed once, here.
    unsafe { event_free(wev) };
    assert!(got_read_on_close.load(Ordering::SeqCst));
    assert_eq!(EV_WRITE as usize, rec.what.load(Ordering::SeqCst));
    assert!(!rec.premature_event.load(Ordering::SeqCst));
    assert!(
        finished,
        "run_until timed out before read and write were both seen"
    );
}

//| static void
//| read_cb(evutil_socket_t fd, short event, void *arg)
//| 	len = recv(fd, &buf, sizeof(buf), 0);
//| 	called++;
//| 	if (!len)
//| 		event_del(arg);
//| static void
//| test_edgetriggered(void *data_)
//| 	tt_int_op(send(pair[0], test, (int)strlen(test)+1, 0), >, 0);
//| 	tt_int_op(shutdown(pair[0], EVUTIL_SHUT_WR), ==, 0);
//| 	ev = event_new(base, pair[1], EV_READ|EV_ET|EV_PERSIST, read_cb, &ev);
//| 	tt_int_op(event_base_loop(base,EVLOOP_NONBLOCK|EVLOOP_ONCE), ==, 0);
//| 	tt_int_op(event_base_loop(base,EVLOOP_NONBLOCK|EVLOOP_ONCE), ==, 0);
//| 	} else {
//| 		tt_int_op(called, ==, 2);
//| 		tt_assert(!was_et);
// (regress_et.c) level-triggered, the non-ET branch: transmission's watches are EV_READ|EV_PERSIST without EV_ET, so
// data left unread after a callback is reported again on the next pass: one byte read per pass, two passes, two calls
#[test]
fn test_edgetriggered_level_branch() {
    let base = new_base();
    let (p0, p1) = pair();
    assert!((&*p0).write(b"test string\0").unwrap() > 0);
    p0.shutdown(Shutdown::Write).unwrap();
    let called = Arc::new(AtomicUsize::new(0));
    let slot: Slot = Default::default();
    let (c, s, rd) = (called.clone(), slot.clone(), p1.clone());
    *slot.lock().unwrap() = watch_read(
        base.get(),
        p1.as_raw_fd(),
        Box::new(move |_| {
            let mut one = [0u8; 1];
            let len = (&*rd).read(&mut one).unwrap_or(0);
            c.fetch_add(1, Ordering::SeqCst);
            if len == 0 {
                del(&s);
            }
        }),
    );
    assert!(slot.lock().unwrap().is_some());
    assert_eq!(0, pass(base.get()));
    assert_eq!(0, pass(base.get()));
    assert_eq!(2, called.load(Ordering::SeqCst));
    del(&slot);
}

//| static void
//| many_event_cb(evutil_socket_t fd, short event, void *arg)
//| 	*calledp += 1;
//| static void
//| test_many_events(void *arg)
//| 	/* Try 70 events that should all be ready at once.  This will
//| 	 * exercise the "resize" code on most of the backends, and will make
//| 	 * sure that we can get past the 64-handle limit of some windows
//| 	 * functions. */
//| #define MANY 70
//| 	int loopflags = EVLOOP_NONBLOCK, evflags=0;
//| 	if (one_at_a_time) {
//| 		loopflags |= EVLOOP_ONCE;
//| 		evflags = EV_PERSIST;
//| 		sock[i] = socket(AF_INET, SOCK_DGRAM, 0);
//| 		ev[i] = event_new(base, sock[i], EV_WRITE|evflags,
//| 		    many_event_cb, &called[i]);
//| 		event_add(ev[i], NULL);
//| 		if (one_at_a_time)
//| 			event_base_loop(base, EVLOOP_NONBLOCK|EVLOOP_ONCE);
//| 	event_base_loop(base, loopflags);
//| 		if (one_at_a_time)
//| 			tt_int_op(called[i], ==, MANY - i + 1);
//| 		else
//| 			tt_int_op(called[i], ==, 1);
// 70 sockets ready at once, at the read watch: each UDP socket holds one datagram ("ready immediately", as the C case's
// writable datagram sockets). Plain: the callback reads its datagram, one non-blocking loop reports every socket once.
const MANY: usize = 70;
fn many_events(one_at_a_time: bool) {
    let base = new_base();
    let tx = UdpSocket::bind("127.0.0.1:0").unwrap();
    let mut socks = Vec::new();
    let mut watches = Vec::new();
    let called: Arc<Vec<AtomicUsize>> = Arc::new((0..MANY).map(|_| AtomicUsize::new(0)).collect());
    for i in 0..MANY {
        let sock = Arc::new(UdpSocket::bind("127.0.0.1:0").unwrap());
        sock.set_nonblocking(true).unwrap();
        tx.send_to(b"x", sock.local_addr().unwrap()).unwrap();
        let (c, rd) = (called.clone(), sock.clone());
        let w = watch_read(
            base.get(),
            sock.as_raw_fd(),
            Box::new(move |_| {
                if !one_at_a_time {
                    let mut one = [0u8; 8];
                    let _ = rd.recv(&mut one);
                }
                c[i].fetch_add(1, Ordering::SeqCst);
            }),
        );
        assert!(w.is_some());
        watches.push(w);
        socks.push(sock);
        if one_at_a_time {
            pass(base.get());
        }
    }
    if one_at_a_time {
        pass(base.get());
    } else {
        run_loop(base.get(), EVLOOP_NONBLOCK);
    }
    let got: Vec<usize> = called.iter().map(|c| c.load(Ordering::SeqCst)).collect();
    for (i, n) in got.iter().enumerate() {
        let want = if one_at_a_time { MANY - i + 1 } else { 1 };
        assert_eq!(
            want, *n,
            "socket {i}: called {n} times, want {want}; all: {got:?}"
        );
    }
    drop(watches);
}
#[test]
fn test_many_events() {
    many_events(false);
}
// one_at_a_time: the datagrams stay unread (level-triggered, persistent), a pass after each add: socket i is reported
// once per pass from its add on, MANY - i + 1 times in all
#[test]
fn test_many_events_one_at_a_time() {
    many_events(true);
}

//| static void
//| test_del_wait(void)
//| 	event_set(&ev, pair[1], EV_READ|EV_PERSIST, del_wait_cb, &ev);
//| 	event_add(&ev, NULL);
//| 	THREAD_START(thread, del_wait_thread, NULL);
//| 	if (write(pair[0], TEST1, strlen(TEST1)+1) < 0) {
//| 		struct timeval delay = { 0, 30*1000 };
//| 		evutil_usleep_(&delay);
//| 		evutil_gettimeofday(&tv_start, NULL);
//| 		event_del(&ev);
//| 		evutil_gettimeofday(&tv_end, NULL);
//| 		test_timeval_diff_eq(&tv_start, &tv_end, 270);
//| 	THREAD_JOIN(thread);
//| 	tt_int_op(test_ok, ==, 1);
//| (del_wait_thread: event_dispatch(); test_timeval_diff_eq(&tv_start, &tv_end, 300);)
// fd half: deleting a read watch from another thread while its callback runs on the loop thread waits for the callback
// to return; the loop (event_base_dispatch on its own thread) then has no event left and returns. As in the timer half,
// the deleting thread waits for the callback's start instead of a 30 ms sleep, so the delete waits about 300 ms.
#[test]
fn test_del_wait_fd() {
    let base = new_base();
    let b = base.get() as usize;
    let (p0, p1) = pair();
    let in_cb = Arc::new(AtomicBool::new(false));
    let test_ok = Arc::new(AtomicUsize::new(0));
    let (in2, ok2) = (in_cb.clone(), test_ok.clone());
    let ev = watch_read(
        base.get(),
        p1.as_raw_fd(),
        Box::new(move |_| {
            in2.store(true, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(300));
            ok2.fetch_add(1, Ordering::SeqCst);
        }),
    );
    assert!(ev.is_some());
    let thread = std::thread::spawn(move || {
        let tv_start = Instant::now();
        // SAFETY: the base outlives this thread (joined below, before the base is freed).
        unsafe { event_base_dispatch(b as *mut event_base) };
        msec_between(tv_start, Instant::now())
    });
    (&*p0).write_all(TEST1).unwrap();
    let deadline = Instant::now() + Duration::from_millis((5000 * k()) as u64);
    while !in_cb.load(Ordering::SeqCst) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(1));
    }
    let started = in_cb.load(Ordering::SeqCst);
    let tv_start = Instant::now();
    drop(ev);
    let del_ms = msec_between(tv_start, Instant::now());
    let loop_ms = thread.join().unwrap();
    assert!(started);
    expect_diff_eq("delete while the callback runs", del_ms, 300);
    assert!(
        loop_ms >= 300 - 50,
        "event_dispatch returned after {loop_ms} ms, before the callback ended"
    );
    assert_eq!(1, test_ok.load(Ordering::SeqCst));
}

//| static void
//| test_event_closed_fd_poll(void *arg)
//| 	if (strcmp(event_base_get_method(data->base), "poll")) {
//| 		tinytest_set_test_skipped_();
//| 	e = event_new(data->base, data->pair[0], EV_READ, dfd_cb, &i);
//| 	event_add(e, &tv);
//| 	close(data->pair[0]);
//| 	event_base_loop(data->base, EVLOOP_ONCE);
//| 	tt_int_op(i, ==, EV_READ);
// close while armed (fd): the C case runs on the poll backend only (poll reports the closed fd as readable) and is
// skipped on epoll, the backend both builds use. At epoll, a watched socket closed while armed is dropped from the
// interest set by the kernel: no callback, and deleting the watch afterwards is harmless.
#[test]
fn test_event_closed_fd_epoll() {
    let base = new_base();
    let (_p0, p1) = pair();
    let i = Arc::new(AtomicUsize::new(0));
    let c = i.clone();
    let p1 = Arc::into_inner(p1).unwrap();
    let e = watch_read(
        base.get(),
        p1.as_raw_fd(),
        Box::new(move |_| {
            c.fetch_add(1, Ordering::SeqCst);
        }),
    );
    assert!(e.is_some());
    drop(p1);
    run_for(base.get(), 50);
    assert_eq!(0, i.load(Ordering::SeqCst));
    drop(e);
    run_for(base.get(), 20);
    assert_eq!(0, i.load(Ordering::SeqCst));
}
