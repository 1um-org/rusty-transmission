// RW-31f S0 (D-698 (1), D-10600 Q3; design docs/audit/batches/C100/RW-31f-design.md sec. 3.3, 3.4): tests migrated to
// this crate so that they keep running when S3 removes tr-libevent-sys.
// - `mod regress`: libevent's own regress.c tests (upstream/third-party/libevent/test/regress.c, libevent 2.1.12) for
//   the API subset evcompat re-implements (R1-R15), on the libevent-subset names of the golden adapter
//   (rw31f_golden.rs `ev`), so they flip with it. Each keeps the C test's structure and assertions, with the C test and
//   its callbacks quoted above it as `//|` lines (not a 1:1 module: no `//@ upstream:` marker).
// - `mod link`: the two tests of crates/tr-libevent-sys/tests/link.rs that test the C library alone, migrated to the
//   Rust code that replaced that C (link.rs stays byte-identical until S3 deletes the crate; its third test,
//   zero_timeout_timer_fires_once, continues as golden L9 in rw31f_loop_cases.rs).
// Evidence: docs/audit/batches/C100/S0-goldens.md.
// 2026-11-24 RS-01 (D-12001): the file-level allow below is the only change; every body stays byte-identical (D-697).
#![allow(
    unsafe_op_in_unsafe_fn,
    reason = "D-697: migrated C test bodies, `unsafe extern \"C\" fn` callback bodies kept 1:1"
)]

// =====================================================================================================================
// regress.c (R1-R15)
// =====================================================================================================================
// Translation rules (design sec. 3.3), the same on both builds: the legacy global base (event_set, event_dispatch,
// event_loopexit, event_loop, global_base) becomes an explicit base made by `new_base` (tr_evthread_init first, as every
// base of this process); event_assign/event_set on stack storage becomes event_new + event_free; the globals the
// callbacks write (test_ok, called, roff, woff, ...) become a state struct passed as the callback's argument (with the
// event pointer the C callback got, where it got one); evutil_gettimeofday becomes Instant; test_timeval_diff_eq keeps
// its 50 ms tolerance with the upper bound scaled by k (port02c rule); the legacy wrapper's "test_ok must be set"
// (regress_main.c:379-396) is an assertion at the end. A tt_* check inside a callback records its failure in the state
// (a panic inside a C callback aborts the process) and the test asserts on it after the loop. Every test runs under
// the golden watchdog, so a hang fails the test instead of the run.
mod regress {
    use super::super::rw31f_golden::ev::*;
    use super::super::rw31f_golden::loop_cases::{deadline_ms, k, watchdog};
    use std::ffi::{c_int, c_short, c_void};
    use std::io::Write;
    use std::net::Shutdown;
    use std::os::fd::AsRawFd;
    use std::os::unix::net::UnixStream;
    use std::ptr::{null, null_mut};
    use std::time::{Duration, Instant};

    //| #define TEST1	"this is a test"
    const TEST1: &[u8] = b"this is a test\0";

    // a fresh base with libevent locking on (tr_session_thread::tr_evthread_init first, as timer_test.rs:47-50)
    fn new_base() -> *mut event_base {
        <dyn crate::session_thread::tr_session_thread>::tr_evthread_init();
        // SAFETY: event_base_new takes no arguments; the test owns the new base and frees it last.
        let base = unsafe { event_base_new() };
        assert!(!base.is_null(), "event_base_new");
        base
    }
    //| 		if (evutil_socketpair(AF_UNIX, SOCK_STREAM, 0, spair) == -1) {
    //| 		if (evutil_make_socket_nonblocking(spair[0]) == -1) {
    //| 		if (evutil_make_socket_nonblocking(spair[1]) == -1) {
    fn pair() -> (UnixStream, UnixStream) {
        let (a, b) = UnixStream::pair().expect("socketpair");
        a.set_nonblocking(true).unwrap();
        b.set_nonblocking(true).unwrap();
        (a, b)
    }
    fn tv_of(d: Duration) -> timeval {
        timeval {
            tv_sec: d.as_secs() as _,
            tv_usec: d.subsec_micros() as _,
        }
    }
    // read(fd, buf, len) on a raw fd, as the C callbacks do
    fn read_fd(fd: c_int, buf: &mut [u8]) -> isize {
        // SAFETY: buf is a live, writable buffer of buf.len() bytes for the call.
        unsafe { libc::read(fd, buf.as_mut_ptr().cast(), buf.len()) }
    }
    // write(fd, buf, len) on a raw fd, as the C callbacks do
    fn write_fd(fd: c_int, buf: &[u8]) -> isize {
        // SAFETY: buf is a live buffer of buf.len() bytes for the call.
        unsafe { libc::write(fd, buf.as_ptr().cast(), buf.len()) }
    }
    //| #define test_timeval_diff_leq(tv1, tv2, diff, tolerance)		\
    //| 	tt_int_op(labs(timeval_msec_diff((tv1), (tv2)) - diff), <=, tolerance)
    //| #define test_timeval_diff_eq(tv1, tv2, diff)				\
    //| 	test_timeval_diff_leq((tv1), (tv2), (diff), 50)
    // the lower bound as in C; the upper bound is a deadline, so it is scaled (k)
    fn test_timeval_diff_eq(tv1: Instant, tv2: Instant, diff: i64) {
        let actual = tv2.saturating_duration_since(tv1).as_millis() as i64;
        assert!(
            actual >= diff - 50,
            "{actual} ms, expected {diff} +- 50 ms (lower bound)"
        );
        assert!(
            actual <= diff + 50 * i64::from(k()),
            "{actual} ms, expected {diff} +- 50 ms (upper bound scaled by k={})",
            k()
        );
    }

    // ---- R1 ----
    //| struct basic_cb_args
    //| {
    //| 	struct event_base *eb;
    //| 	struct event *ev;
    //| 	unsigned int callcount;
    //| };
    //|
    //| static void
    //| basic_read_cb(evutil_socket_t fd, short event, void *data)
    //| {
    //| 	char buf[256];
    //| 	int len;
    //| 	struct basic_cb_args *arg = data;
    //|
    //| 	len = read(fd, buf, sizeof(buf));
    //|
    //| 	if (len < 0) {
    //| 		tt_fail_perror("read (callback)");
    //| 	} else {
    //| 		switch (arg->callcount++) {
    //| 		case 0:	 /* first call: expect to read data; cycle */
    //| 			if (len > 0)
    //| 				return;
    //|
    //| 			tt_fail_msg("EOF before data read");
    //| 			break;
    //|
    //| 		case 1:	 /* second call: expect EOF; stop */
    //| 			if (len > 0)
    //| 				tt_fail_msg("not all data read on first cycle");
    //| 			break;
    //|
    //| 		default:  /* third call: should not happen */
    //| 			tt_fail_msg("too many cycles");
    //| 		}
    //| 	}
    //|
    //| 	event_del(arg->ev);
    //| 	event_base_loopexit(arg->eb, NULL);
    //| }
    struct BasicCbArgs {
        eb: *mut event_base,
        ev: *mut event,
        callcount: u32,
        fails: Vec<&'static str>,
    }
    // SAFETY: data is the test's BasicCbArgs, live until after the loop returned; only this callback touches it then.
    unsafe extern "C" fn basic_read_cb(fd: c_int, _event: c_short, data: *mut c_void) {
        let mut buf = [0u8; 256];
        let arg = &mut *(data as *mut BasicCbArgs);

        let len = read_fd(fd, &mut buf);

        if len < 0 {
            arg.fails.push("read (callback)");
        } else {
            let callcount = arg.callcount;
            arg.callcount += 1;
            match callcount {
                0 => {
                    // first call: expect to read data; cycle
                    if len > 0 {
                        return;
                    }
                    arg.fails.push("EOF before data read");
                }
                1 => {
                    // second call: expect EOF; stop
                    if len > 0 {
                        arg.fails.push("not all data read on first cycle");
                    }
                }
                _ => arg.fails.push("too many cycles"), // third call: should not happen
            }
        }

        event_del(arg.ev);
        event_base_loopexit(arg.eb, null());
    }
    //| static void
    //| test_event_base_new(void *ptr)
    //| {
    //| 	struct basic_test_data *data = ptr;
    //| 	struct event_base *base = 0;
    //| 	struct event ev1;
    //| 	struct basic_cb_args args;
    //|
    //| 	int towrite = (int)strlen(TEST1)+1;
    //| 	int len = write(data->pair[0], TEST1, towrite);
    //|
    //| 	if (len < 0)
    //| 		tt_abort_perror("initial write");
    //| 	else if (len != towrite)
    //| 		tt_abort_printf(("initial write fell short (%d of %d bytes)",
    //| 				 len, towrite));
    //|
    //| 	if (shutdown(data->pair[0], EVUTIL_SHUT_WR))
    //| 		tt_abort_perror("initial write shutdown");
    //|
    //| 	base = event_base_new();
    //| 	if (!base)
    //| 		tt_abort_msg("failed to create event base");
    //|
    //| 	args.eb = base;
    //| 	args.ev = &ev1;
    //| 	args.callcount = 0;
    //| 	event_assign(&ev1, base, data->pair[1],
    //| 		     EV_READ|EV_PERSIST, basic_read_cb, &args);
    //|
    //| 	if (event_add(&ev1, NULL))
    //| 		tt_abort_perror("initial event_add");
    //|
    //| 	if (event_base_loop(base, 0))
    //| 		tt_abort_msg("unsuccessful exit from event loop");
    //|
    //| end:
    //| 	if (base)
    //| 		event_base_free(base);
    //| }
    #[test]
    fn test_event_base_new() {
        watchdog("R1", deadline_ms(10_000), || {
            let (p0, p1) = pair();

            let towrite = TEST1.len();
            let len = (&p0).write(TEST1).expect("initial write");
            assert_eq!(len, towrite, "initial write fell short");

            p0.shutdown(Shutdown::Write)
                .expect("initial write shutdown");

            let base = new_base();

            let args = Box::into_raw(Box::new(BasicCbArgs {
                eb: base,
                ev: null_mut(),
                callcount: 0,
                fails: Vec::new(),
            }));
            // SAFETY: base is live until event_base_free below; args lives (as a raw Box) until after the loop and the
            // event's free, and the event is the only user of it while the loop runs.
            unsafe {
                let ev1 = event_new(
                    base,
                    p1.as_raw_fd(),
                    (EV_READ | EV_PERSIST) as c_short,
                    Some(basic_read_cb),
                    args.cast(),
                );
                assert!(!ev1.is_null(), "event_new");
                (*args).ev = ev1;

                assert_eq!(event_add(ev1, null()), 0, "initial event_add");

                assert_eq!(
                    event_base_loop(base, 0),
                    0,
                    "unsuccessful exit from event loop"
                );

                event_free(ev1);
                event_base_free(base);
                let args = Box::from_raw(args);
                assert_eq!(args.fails, Vec::<&str>::new());
            }
        });
    }

    // ---- shared by R2, R12 ----
    //| static void
    //| timeout_cb(evutil_socket_t fd, short event, void *arg)
    //| {
    //| 	evutil_gettimeofday(&tcalled, NULL);
    //| }
    // SAFETY: arg is the test's `tcalled` (Option<Instant>), live until after the loop returned.
    unsafe extern "C" fn timeout_cb(_fd: c_int, _event: c_short, arg: *mut c_void) {
        *(arg as *mut Option<Instant>) = Some(Instant::now());
    }

    // ---- R2 ----
    //| static void
    //| test_loopexit(void)
    //| {
    //| 	struct timeval tv, tv_start, tv_end;
    //| 	struct event ev;
    //|
    //| 	setup_test("Loop exit: ");
    //|
    //| 	tv.tv_usec = 0;
    //| 	tv.tv_sec = 60*60*24;
    //| 	evtimer_set(&ev, timeout_cb, NULL);
    //| 	evtimer_add(&ev, &tv);
    //|
    //| 	tv.tv_usec = 300*1000;
    //| 	tv.tv_sec = 0;
    //| 	event_loopexit(&tv);
    //|
    //| 	evutil_gettimeofday(&tv_start, NULL);
    //| 	event_dispatch();
    //| 	evutil_gettimeofday(&tv_end, NULL);
    //|
    //| 	evtimer_del(&ev);
    //|
    //| 	tt_assert(event_base_got_exit(global_base));
    //| 	tt_assert(!event_base_got_break(global_base));
    //|
    //| 	test_timeval_diff_eq(&tv_start, &tv_end, 300);
    //|
    //| 	test_ok = 1;
    //| end:
    //| 	cleanup_test();
    //| }
    #[test]
    fn test_loopexit() {
        watchdog("R2", deadline_ms(10_000), || {
            let global_base = new_base();
            let tcalled = Box::into_raw(Box::new(None::<Instant>));
            // SAFETY: global_base is live until event_base_free below; tcalled (the timer's argument, never fired
            // here) is freed after the event; tv outlives each call that reads it.
            unsafe {
                let mut tv = tv_of(Duration::from_secs(60 * 60 * 24));
                let ev = event_new(global_base, -1, 0, Some(timeout_cb), tcalled.cast());
                assert!(!ev.is_null(), "evtimer_set");
                assert_eq!(event_add(ev, &tv), 0);

                tv = tv_of(Duration::from_millis(300));
                assert_eq!(event_base_loopexit(global_base, &tv), 0);

                let tv_start = Instant::now();
                event_base_dispatch(global_base);
                let tv_end = Instant::now();

                event_del(ev);

                assert!(event_base_got_exit(global_base) != 0);
                assert!(event_base_got_break(global_base) == 0);

                test_timeval_diff_eq(tv_start, tv_end, 300);

                event_free(ev);
                event_base_free(global_base);
                drop(Box::from_raw(tcalled));
            }
        });
    }

    // ---- R3 ----
    //| static void
    //| test_loopexit_multiple(void)
    //| {
    //| 	struct timeval tv, tv_start, tv_end;
    //| 	struct event_base *base;
    //|
    //| 	setup_test("Loop Multiple exit: ");
    //|
    //| 	base = event_base_new();
    //|
    //| 	tv.tv_usec = 200*1000;
    //| 	tv.tv_sec = 0;
    //| 	event_base_loopexit(base, &tv);
    //|
    //| 	tv.tv_usec = 0;
    //| 	tv.tv_sec = 3;
    //| 	event_base_loopexit(base, &tv);
    //|
    //| 	evutil_gettimeofday(&tv_start, NULL);
    //| 	event_base_dispatch(base);
    //| 	evutil_gettimeofday(&tv_end, NULL);
    //|
    //| 	tt_assert(event_base_got_exit(base));
    //| 	tt_assert(!event_base_got_break(base));
    //|
    //| 	event_base_free(base);
    //|
    //| 	test_timeval_diff_eq(&tv_start, &tv_end, 200);
    //|
    //| 	test_ok = 1;
    //|
    //| end:
    //| 	cleanup_test();
    //| }
    #[test]
    fn test_loopexit_multiple() {
        watchdog("R3", deadline_ms(10_000), || {
            let base = new_base();
            // SAFETY: base is live until event_base_free below; tv outlives each call that reads it.
            unsafe {
                let mut tv = tv_of(Duration::from_millis(200));
                event_base_loopexit(base, &tv);

                tv = tv_of(Duration::from_secs(3));
                event_base_loopexit(base, &tv);

                let tv_start = Instant::now();
                event_base_dispatch(base);
                let tv_end = Instant::now();

                assert!(event_base_got_exit(base) != 0);
                assert!(event_base_got_break(base) == 0);

                event_base_free(base);

                test_timeval_diff_eq(tv_start, tv_end, 200);
            }
        });
    }

    // ---- R4, R5 ----
    //| static void
    //| read_called_once_cb(evutil_socket_t fd, short event, void *arg)
    //| {
    //| 	tt_int_op(event, ==, EV_READ);
    //| 	called += 1;
    //| end:
    //| 	;
    //| }
    //|
    //| static void
    //| timeout_called_once_cb(evutil_socket_t fd, short event, void *arg)
    //| {
    //| 	tt_int_op(event, ==, EV_TIMEOUT);
    //| 	called += 100;
    //| end:
    //| 	;
    //| }
    //|
    //| static void
    //| immediate_called_twice_cb(evutil_socket_t fd, short event, void *arg)
    //| {
    //| 	tt_int_op(event, ==, EV_TIMEOUT);
    //| 	called += 1000;
    //| end:
    //| 	;
    //| }
    struct Called {
        called: i32,
        fails: Vec<(&'static str, c_short)>,
    }
    // SAFETY: (the three callbacks) arg is the test's Called, live until after the base is freed.
    unsafe extern "C" fn read_called_once_cb(_fd: c_int, event: c_short, arg: *mut c_void) {
        let st = &mut *(arg as *mut Called);
        if event != EV_READ as c_short {
            st.fails.push(("read_called_once_cb", event));
            return;
        }
        st.called += 1;
    }
    // SAFETY: as read_called_once_cb.
    unsafe extern "C" fn timeout_called_once_cb(_fd: c_int, event: c_short, arg: *mut c_void) {
        let st = &mut *(arg as *mut Called);
        if event != EV_TIMEOUT as c_short {
            st.fails.push(("timeout_called_once_cb", event));
            return;
        }
        st.called += 100;
    }
    // SAFETY: as read_called_once_cb.
    unsafe extern "C" fn immediate_called_twice_cb(_fd: c_int, event: c_short, arg: *mut c_void) {
        let st = &mut *(arg as *mut Called);
        if event != EV_TIMEOUT as c_short {
            st.fails.push(("immediate_called_twice_cb", event));
            return;
        }
        st.called += 1000;
    }

    // ---- R4 ----
    //| static void
    //| test_event_once(void *ptr)
    //| {
    //| 	struct basic_test_data *data = ptr;
    //| 	struct timeval tv;
    //| 	int r;
    //|
    //| 	tv.tv_sec = 0;
    //| 	tv.tv_usec = 50*1000;
    //| 	called = 0;
    //| 	r = event_base_once(data->base, data->pair[0], EV_READ,
    //| 	    read_called_once_cb, NULL, NULL);
    //| 	tt_int_op(r, ==, 0);
    //| 	r = event_base_once(data->base, -1, EV_TIMEOUT,
    //| 	    timeout_called_once_cb, NULL, &tv);
    //| 	tt_int_op(r, ==, 0);
    //| 	r = event_base_once(data->base, -1, 0, NULL, NULL, NULL);
    //| 	tt_int_op(r, <, 0);
    //| 	r = event_base_once(data->base, -1, EV_TIMEOUT,
    //| 	    immediate_called_twice_cb, NULL, NULL);
    //| 	tt_int_op(r, ==, 0);
    //| 	tv.tv_sec = 0;
    //| 	tv.tv_usec = 0;
    //| 	r = event_base_once(data->base, -1, EV_TIMEOUT,
    //| 	    immediate_called_twice_cb, NULL, &tv);
    //| 	tt_int_op(r, ==, 0);
    //|
    //| 	if (write(data->pair[1], TEST1, strlen(TEST1)+1) < 0) {
    //| 		tt_fail_perror("write");
    //| 	}
    //|
    //| 	shutdown(data->pair[1], EVUTIL_SHUT_WR);
    //|
    //| 	event_base_dispatch(data->base);
    //|
    //| 	tt_int_op(called, ==, 2101);
    //| end:
    //| 	;
    //| }
    #[test]
    fn test_event_once() {
        watchdog("R4", deadline_ms(10_000), || {
            let base = new_base();
            let (p0, p1) = pair();
            let called = Box::into_raw(Box::new(Called {
                called: 0,
                fails: Vec::new(),
            }));
            // SAFETY: base is live until event_base_free below; `called` (every callback's argument) is freed after
            // the base; tv outlives each call that reads it.
            unsafe {
                let mut tv = tv_of(Duration::from_millis(50));
                let mut r = event_base_once(
                    base,
                    p0.as_raw_fd(),
                    EV_READ as c_short,
                    Some(read_called_once_cb),
                    called.cast(),
                    null(),
                );
                assert_eq!(r, 0);
                r = event_base_once(
                    base,
                    -1,
                    EV_TIMEOUT as c_short,
                    Some(timeout_called_once_cb),
                    called.cast(),
                    &tv,
                );
                assert_eq!(r, 0);
                r = event_base_once(base, -1, 0, None, null_mut(), null());
                assert!(r < 0, "event_base_once with no events returned {r}");
                r = event_base_once(
                    base,
                    -1,
                    EV_TIMEOUT as c_short,
                    Some(immediate_called_twice_cb),
                    called.cast(),
                    null(),
                );
                assert_eq!(r, 0);
                tv = tv_of(Duration::ZERO);
                r = event_base_once(
                    base,
                    -1,
                    EV_TIMEOUT as c_short,
                    Some(immediate_called_twice_cb),
                    called.cast(),
                    &tv,
                );
                assert_eq!(r, 0);

                (&p1).write_all(TEST1).expect("write");

                let _ = p1.shutdown(Shutdown::Write);

                event_base_dispatch(base);

                event_base_free(base);
                let called = Box::from_raw(called);
                assert_eq!(called.fails, Vec::new());
                assert_eq!(called.called, 2101);
            }
        });
    }

    // ---- R5 ----
    //| static void
    //| test_event_once_never(void *ptr)
    //| {
    //| 	struct basic_test_data *data = ptr;
    //| 	struct timeval tv;
    //|
    //| 	/* Have one trigger in 10 seconds (don't worry, because) */
    //| 	tv.tv_sec = 10;
    //| 	tv.tv_usec = 0;
    //| 	called = 0;
    //| 	event_base_once(data->base, -1, EV_TIMEOUT,
    //| 	    timeout_called_once_cb, NULL, &tv);
    //|
    //| 	/* But shut down the base in 75 msec. */
    //| 	tv.tv_sec = 0;
    //| 	tv.tv_usec = 75*1000;
    //| 	event_base_loopexit(data->base, &tv);
    //|
    //| 	event_base_dispatch(data->base);
    //|
    //| 	tt_int_op(called, ==, 0);
    //| end:
    //| 	;
    //| }
    #[test]
    fn test_event_once_never() {
        watchdog("R5", deadline_ms(10_000), || {
            let base = new_base();
            let called = Box::into_raw(Box::new(Called {
                called: 0,
                fails: Vec::new(),
            }));
            // SAFETY: base is live until event_base_free below (which frees the pending once event); `called` is
            // freed after the base; tv outlives each call that reads it.
            unsafe {
                // Have one trigger in 10 seconds (don't worry, because)
                let mut tv = tv_of(Duration::from_secs(10));
                event_base_once(
                    base,
                    -1,
                    EV_TIMEOUT as c_short,
                    Some(timeout_called_once_cb),
                    called.cast(),
                    &tv,
                );

                // But shut down the base in 75 msec.
                tv = tv_of(Duration::from_millis(75));
                event_base_loopexit(base, &tv);

                event_base_dispatch(base);

                assert_eq!((*called).called, 0);
                event_base_free(base);
                drop(Box::from_raw(called));
            }
        });
    }

    // ---- R6 ----
    //| static void
    //| read_once_cb(evutil_socket_t fd, short event, void *arg)
    //| {
    //| 	char buf[256];
    //| 	int len;
    //|
    //| 	len = read(fd, buf, sizeof(buf));
    //|
    //| 	if (called) {
    //| 		test_ok = 0;
    //| 	} else if (len) {
    //| 		/* Assumes global pair[0] can be used for writing */
    //| 		if (write(pair[0], TEST1, strlen(TEST1)+1) < 0) {
    //| 			tt_fail_perror("write");
    //| 			test_ok = 0;
    //| 		} else {
    //| 			test_ok = 1;
    //| 		}
    //| 	}
    //|
    //| 	called++;
    //| }
    //|
    //| static void
    //| test_want_only_once(void)
    //| {
    //| 	struct event ev;
    //| 	struct timeval tv;
    //|
    //| 	/* Very simple read test */
    //| 	setup_test("Want read only once: ");
    //|
    //| 	if (write(pair[0], TEST1, strlen(TEST1)+1) < 0) {
    //| 		tt_fail_perror("write");
    //| 	}
    //|
    //| 	/* Setup the loop termination */
    //| 	evutil_timerclear(&tv);
    //| 	tv.tv_usec = 300*1000;
    //| 	event_loopexit(&tv);
    //|
    //| 	event_set(&ev, pair[1], EV_READ, read_once_cb, &ev);
    //| 	if (event_add(&ev, NULL) == -1)
    //| 		exit(1);
    //| 	event_dispatch();
    //|
    //| 	cleanup_test();
    //| }
    struct WantOnce {
        pair0: c_int,
        called: i32,
        test_ok: i32,
    }
    // SAFETY: arg is the test's WantOnce, live until after the loop returned.
    unsafe extern "C" fn read_once_cb(fd: c_int, _event: c_short, arg: *mut c_void) {
        let st = &mut *(arg as *mut WantOnce);
        let mut buf = [0u8; 256];

        let len = read_fd(fd, &mut buf);

        if st.called != 0 {
            st.test_ok = 0;
        } else if len != 0 {
            // Assumes global pair[0] can be used for writing
            if write_fd(st.pair0, TEST1) < 0 {
                st.test_ok = 0;
            } else {
                st.test_ok = 1;
            }
        }

        st.called += 1;
    }
    #[test]
    fn test_want_only_once() {
        watchdog("R6", deadline_ms(10_000), || {
            let global_base = new_base();
            let (p0, p1) = pair();
            let st = Box::into_raw(Box::new(WantOnce {
                pair0: p0.as_raw_fd(),
                called: 0,
                test_ok: 0,
            }));
            // SAFETY: global_base is live until event_base_free below; st (the callback's argument) is freed after
            // the event; tv outlives the call that reads it.
            unsafe {
                // Very simple read test
                (&p0).write_all(TEST1).expect("write");

                // Setup the loop termination
                let tv = tv_of(Duration::from_millis(300));
                event_base_loopexit(global_base, &tv);

                let ev = event_new(
                    global_base,
                    p1.as_raw_fd(),
                    EV_READ as c_short,
                    Some(read_once_cb),
                    st.cast(),
                );
                assert!(!ev.is_null(), "event_set");
                assert_ne!(event_add(ev, null()), -1);
                event_base_dispatch(global_base);

                event_free(ev);
                event_base_free(global_base);
                let st = Box::from_raw(st);
                assert_eq!(st.test_ok, 1, "test_ok (called {} times)", st.called);
            }
        });
    }

    // ---- R7 ----
    //| static void
    //| test_multiple_cb(evutil_socket_t fd, short event, void *arg)
    //| {
    //| 	if (event & EV_READ)
    //| 		test_ok |= 1;
    //| 	else if (event & EV_WRITE)
    //| 		test_ok |= 2;
    //| }
    //|
    //| static void
    //| test_multiple_events_for_same_fd(void)
    //| {
    //|    struct event e1, e2;
    //|
    //|    setup_test("Multiple events for same fd: ");
    //|
    //|    event_set(&e1, pair[0], EV_READ, test_multiple_cb, NULL);
    //|    event_add(&e1, NULL);
    //|    event_set(&e2, pair[0], EV_WRITE, test_multiple_cb, NULL);
    //|    event_add(&e2, NULL);
    //|    event_loop(EVLOOP_ONCE);
    //|    event_del(&e2);
    //|
    //|    if (write(pair[1], TEST1, strlen(TEST1)+1) < 0) {
    //| 	   tt_fail_perror("write");
    //|    }
    //|
    //|    event_loop(EVLOOP_ONCE);
    //|    event_del(&e1);
    //|
    //|    if (test_ok != 3)
    //| 	   test_ok = 0;
    //|
    //|    cleanup_test();
    //| }
    // SAFETY: arg is the test's test_ok (i32), live until after the events are freed.
    unsafe extern "C" fn test_multiple_cb(_fd: c_int, event: c_short, arg: *mut c_void) {
        let test_ok = &mut *(arg as *mut i32);
        if event & EV_READ as c_short != 0 {
            *test_ok |= 1;
        } else if event & EV_WRITE as c_short != 0 {
            *test_ok |= 2;
        }
    }
    #[test]
    fn test_multiple_events_for_same_fd() {
        watchdog("R7", deadline_ms(10_000), || {
            let global_base = new_base();
            let (p0, p1) = pair();
            let test_ok = Box::into_raw(Box::new(0i32));
            // SAFETY: global_base is live until event_base_free below; test_ok (both callbacks' argument) is freed
            // after the events.
            unsafe {
                let e1 = event_new(
                    global_base,
                    p0.as_raw_fd(),
                    EV_READ as c_short,
                    Some(test_multiple_cb),
                    test_ok.cast(),
                );
                event_add(e1, null());
                let e2 = event_new(
                    global_base,
                    p0.as_raw_fd(),
                    EV_WRITE as c_short,
                    Some(test_multiple_cb),
                    test_ok.cast(),
                );
                event_add(e2, null());
                event_base_loop(global_base, EVLOOP_ONCE as c_int);
                event_del(e2);

                (&p1).write_all(TEST1).expect("write");

                event_base_loop(global_base, EVLOOP_ONCE as c_int);
                event_del(e1);

                event_free(e1);
                event_free(e2);
                event_base_free(global_base);
                let test_ok = Box::from_raw(test_ok);
                assert_eq!(*test_ok, 3);
            }
        });
    }

    // ---- R8 ----
    //| static void
    //| simpleread_multiple_cb(evutil_socket_t fd, short event, void *arg)
    //| {
    //| 	if (++called == 2)
    //| 		test_ok = 1;
    //| }
    //|
    //| static void
    //| test_simpleread_multiple(void)
    //| {
    //| 	struct event one, two;
    //|
    //| 	/* Very simple read test */
    //| 	setup_test("Simple read to multiple evens: ");
    //|
    //| 	if (write(pair[0], TEST1, strlen(TEST1)+1) < 0) {
    //| 		tt_fail_perror("write");
    //| 	}
    //|
    //| 	shutdown(pair[0], EVUTIL_SHUT_WR);
    //|
    //| 	event_set(&one, pair[1], EV_READ, simpleread_multiple_cb, NULL);
    //| 	if (event_add(&one, NULL) == -1)
    //| 		exit(1);
    //| 	event_set(&two, pair[1], EV_READ, simpleread_multiple_cb, NULL);
    //| 	if (event_add(&two, NULL) == -1)
    //| 		exit(1);
    //| 	event_dispatch();
    //|
    //| 	cleanup_test();
    //| }
    struct CalledOk {
        called: i32,
        test_ok: i32,
    }
    // SAFETY: arg is the test's CalledOk, live until after the events are freed.
    unsafe extern "C" fn simpleread_multiple_cb(_fd: c_int, _event: c_short, arg: *mut c_void) {
        let st = &mut *(arg as *mut CalledOk);
        st.called += 1;
        if st.called == 2 {
            st.test_ok = 1;
        }
    }
    #[test]
    fn test_simpleread_multiple() {
        watchdog("R8", deadline_ms(10_000), || {
            let global_base = new_base();
            let (p0, p1) = pair();
            let st = Box::into_raw(Box::new(CalledOk {
                called: 0,
                test_ok: 0,
            }));
            // SAFETY: global_base is live until event_base_free below; st (both callbacks' argument) is freed after
            // the events.
            unsafe {
                // Very simple read test
                (&p0).write_all(TEST1).expect("write");

                let _ = p0.shutdown(Shutdown::Write);

                let one = event_new(
                    global_base,
                    p1.as_raw_fd(),
                    EV_READ as c_short,
                    Some(simpleread_multiple_cb),
                    st.cast(),
                );
                assert_ne!(event_add(one, null()), -1);
                let two = event_new(
                    global_base,
                    p1.as_raw_fd(),
                    EV_READ as c_short,
                    Some(simpleread_multiple_cb),
                    st.cast(),
                );
                assert_ne!(event_add(two, null()), -1);
                event_base_dispatch(global_base);

                event_free(one);
                event_free(two);
                event_base_free(global_base);
                let st = Box::from_raw(st);
                assert_eq!(st.test_ok, 1, "test_ok (called {} times)", st.called);
            }
        });
    }

    // ---- R9 ----
    //| static struct event *readd_test_event_last_added = NULL;
    //| static void
    //| re_add_read_cb(evutil_socket_t fd, short event, void *arg)
    //| {
    //| 	char buf[256];
    //| 	struct event *ev_other = arg;
    //| 	ev_ssize_t n_read;
    //|
    //| 	readd_test_event_last_added = ev_other;
    //|
    //| 	n_read = read(fd, buf, sizeof(buf));
    //|
    //| 	if (n_read < 0) {
    //| 		tt_fail_perror("read");
    //| 		event_base_loopbreak(event_get_base(ev_other));
    //| 	} else {
    //| 		event_add(ev_other, NULL);
    //| 		++test_ok;
    //| 	}
    //| }
    //| static void
    //| test_nonpersist_readd(void *_data)
    //| {
    //| 	struct event ev1, ev2;
    //| 	struct basic_test_data *data = _data;
    //|
    //| 	memset(&ev1, 0, sizeof(ev1));
    //| 	memset(&ev2, 0, sizeof(ev2));
    //|
    //| 	tt_assert(!event_assign(&ev1, data->base, data->pair[0], EV_READ, re_add_read_cb, &ev2));
    //| 	tt_assert(!event_assign(&ev2, data->base, data->pair[1], EV_READ, re_add_read_cb, &ev1));
    //|
    //| 	tt_int_op(write(data->pair[0], "Hello", 5), ==, 5);
    //| 	tt_int_op(write(data->pair[1], "Hello", 5), ==, 5);
    //|
    //| 	tt_int_op(event_add(&ev1, NULL), ==, 0);
    //| 	tt_int_op(event_add(&ev2, NULL), ==, 0);
    //| 	tt_int_op(event_base_loop(data->base, EVLOOP_ONCE), ==, 0);
    //| 	tt_int_op(test_ok, ==, 2);
    //|
    //| 	/* At this point, we executed both callbacks.  Whichever one got
    //| 	 * called first added the second, but the second then immediately got
    //| 	 * deleted before its callback was called.  At this point, though, it
    //| 	 * re-added the first.
    //| 	 */
    //| 	tt_assert(readd_test_event_last_added);
    //| 	if (readd_test_event_last_added == &ev1) {
    //| 		tt_assert(event_pending(&ev1, EV_READ, NULL) && !event_pending(&ev2, EV_READ, NULL));
    //| 	} else {
    //| 		tt_assert(event_pending(&ev2, EV_READ, NULL) && !event_pending(&ev1, EV_READ, NULL));
    //| 	}
    //|
    //| end:
    //| 	if (event_initialized(&ev1))
    //| 		event_del(&ev1);
    //| 	if (event_initialized(&ev2))
    //| 		event_del(&ev2);
    //| }
    struct Readd {
        last_added: *mut event,
        test_ok: i32,
        fails: Vec<&'static str>,
    }
    // the callback's argument: the other event (C: `arg`) and the test's state (C: the globals)
    struct ReaddArg {
        ev_other: *mut event,
        st: *mut Readd,
    }
    // SAFETY: arg is one of the test's two ReaddArg, and its `st` the test's Readd, all live until after the events
    // are freed; ev_other is a live event of the test.
    unsafe extern "C" fn re_add_read_cb(fd: c_int, _event: c_short, arg: *mut c_void) {
        let mut buf = [0u8; 256];
        let a = &*(arg as *const ReaddArg);
        let st = &mut *a.st;
        let ev_other = a.ev_other;

        st.last_added = ev_other;

        let n_read = read_fd(fd, &mut buf);

        if n_read < 0 {
            // event_base_loopbreak is not in the subset: the failure is recorded, and the EVLOOP_ONCE pass ends anyway
            st.fails.push("read");
        } else {
            event_add(ev_other, null());
            st.test_ok += 1;
        }
    }
    #[test]
    fn test_nonpersist_readd() {
        watchdog("R9", deadline_ms(10_000), || {
            let base = new_base();
            let (p0, p1) = pair();
            let st = Box::into_raw(Box::new(Readd {
                last_added: null_mut(),
                test_ok: 0,
                fails: Vec::new(),
            }));
            let arg1 = Box::into_raw(Box::new(ReaddArg {
                ev_other: null_mut(),
                st,
            }));
            let arg2 = Box::into_raw(Box::new(ReaddArg {
                ev_other: null_mut(),
                st,
            }));
            // SAFETY: base is live until event_base_free below; st, arg1 and arg2 (the callbacks' arguments) are
            // freed after the events.
            unsafe {
                let ev1 = event_new(
                    base,
                    p0.as_raw_fd(),
                    EV_READ as c_short,
                    Some(re_add_read_cb),
                    arg1.cast(),
                );
                let ev2 = event_new(
                    base,
                    p1.as_raw_fd(),
                    EV_READ as c_short,
                    Some(re_add_read_cb),
                    arg2.cast(),
                );
                assert!(!ev1.is_null() && !ev2.is_null(), "event_assign");
                (*arg1).ev_other = ev2;
                (*arg2).ev_other = ev1;

                assert_eq!((&p0).write(b"Hello").unwrap(), 5);
                assert_eq!((&p1).write(b"Hello").unwrap(), 5);

                assert_eq!(event_add(ev1, null()), 0);
                assert_eq!(event_add(ev2, null()), 0);
                assert_eq!(event_base_loop(base, EVLOOP_ONCE as c_int), 0);
                assert_eq!((*st).fails, Vec::<&str>::new());
                assert_eq!((*st).test_ok, 2);

                // At this point, we executed both callbacks.  Whichever one got called first added the second, but
                // the second then immediately got deleted before its callback was called.  At this point, though, it
                // re-added the first.
                let last = (*st).last_added;
                assert!(!last.is_null());
                if last == ev1 {
                    assert!(
                        event_pending(ev1, EV_READ as c_short, null_mut()) != 0
                            && event_pending(ev2, EV_READ as c_short, null_mut()) == 0
                    );
                } else {
                    assert!(
                        event_pending(ev2, EV_READ as c_short, null_mut()) != 0
                            && event_pending(ev1, EV_READ as c_short, null_mut()) == 0
                    );
                }

                event_del(ev1);
                event_del(ev2);
                event_free(ev1);
                event_free(ev2);
                event_base_free(base);
                drop(Box::from_raw(arg1));
                drop(Box::from_raw(arg2));
                drop(Box::from_raw(st));
            }
        });
    }

    // ---- R10 ----
    //| static int reentrant_cb_run = 0;
    //|
    //| static void
    //| bad_reentrant_run_loop_cb(evutil_socket_t fd, short what, void *ptr)
    //| {
    //| 	struct event_base *base = ptr;
    //| 	int r;
    //| 	reentrant_cb_run = 1;
    //| 	/* This reentrant call to event_base_loop should be detected and
    //| 	 * should fail */
    //| 	r = event_base_loop(base, 0);
    //| 	tt_int_op(r, ==, -1);
    //| end:
    //| 	;
    //| }
    //|
    //| static void
    //| test_bad_reentrant(void *ptr)
    //| {
    //| 	struct basic_test_data *data = ptr;
    //| 	struct event_base *base = data->base;
    //| 	struct event ev;
    //| 	int r;
    //| 	event_assign(&ev, base, -1,
    //| 	    0, bad_reentrant_run_loop_cb, base);
    //|
    //| 	event_active(&ev, EV_WRITE, 1);
    //| 	r = event_base_loop(base, 0);
    //| 	tt_int_op(r, ==, 1);
    //| 	tt_int_op(reentrant_cb_run, ==, 1);
    //| end:
    //| 	;
    //| }
    struct Reentrant {
        base: *mut event_base,
        reentrant_cb_run: i32,
        inner_r: Option<c_int>,
    }
    // SAFETY: ptr is the test's Reentrant, live until after the loop returned; its base is the live base whose loop
    // runs this callback.
    unsafe extern "C" fn bad_reentrant_run_loop_cb(_fd: c_int, _what: c_short, ptr: *mut c_void) {
        let st = &mut *(ptr as *mut Reentrant);
        st.reentrant_cb_run = 1;
        // This reentrant call to event_base_loop should be detected and should fail
        let r = event_base_loop(st.base, 0);
        st.inner_r = Some(r);
    }
    #[test]
    fn test_bad_reentrant() {
        watchdog("R10", deadline_ms(10_000), || {
            let base = new_base();
            let st = Box::into_raw(Box::new(Reentrant {
                base,
                reentrant_cb_run: 0,
                inner_r: None,
            }));
            // SAFETY: base is live until event_base_free below; st (the callback's argument) is freed after the event.
            unsafe {
                let ev = event_new(base, -1, 0, Some(bad_reentrant_run_loop_cb), st.cast());
                assert!(!ev.is_null(), "event_assign");

                event_active(ev, EV_WRITE as c_int, 1);
                let r = event_base_loop(base, 0);
                assert_eq!(r, 1);
                assert_eq!((*st).reentrant_cb_run, 1);
                assert_eq!((*st).inner_r, Some(-1), "the reentrant event_base_loop");

                event_free(ev);
                event_base_free(base);
                drop(Box::from_raw(st));
            }
        });
    }

    // ---- R11 ----
    //| static void
    //| dummy_read_cb(evutil_socket_t fd, short event, void *arg)
    //| {
    //| }
    //|
    //| static void
    //| test_manipulate_active_events(void *ptr)
    //| {
    //| 	struct basic_test_data *data = ptr;
    //| 	struct event_base *base = data->base;
    //| 	struct event ev1;
    //|
    //| 	event_assign(&ev1, base, -1, EV_TIMEOUT, dummy_read_cb, NULL);
    //|
    //| 	/* Make sure an active event is pending. */
    //| 	event_active(&ev1, EV_READ, 1);
    //| 	tt_int_op(event_pending(&ev1, EV_READ|EV_TIMEOUT|EV_WRITE, NULL),
    //| 	    ==, EV_READ);
    //|
    //| 	/* Make sure that activating an event twice works. */
    //| 	event_active(&ev1, EV_WRITE, 1);
    //| 	tt_int_op(event_pending(&ev1, EV_READ|EV_TIMEOUT|EV_WRITE, NULL),
    //| 	    ==, EV_READ|EV_WRITE);
    //|
    //| end:
    //| 	event_del(&ev1);
    //| }
    extern "C" fn dummy_read_cb(_fd: c_int, _event: c_short, _arg: *mut c_void) {}
    #[test]
    fn test_manipulate_active_events() {
        watchdog("R11", deadline_ms(10_000), || {
            let base = new_base();
            // SAFETY: base is live until event_base_free below; the event is freed before it.
            unsafe {
                let ev1 = event_new(
                    base,
                    -1,
                    EV_TIMEOUT as c_short,
                    Some(dummy_read_cb),
                    null_mut(),
                );
                assert!(!ev1.is_null(), "event_assign");

                // Make sure an active event is pending.
                event_active(ev1, EV_READ as c_int, 1);
                assert_eq!(
                    event_pending(
                        ev1,
                        (EV_READ | EV_TIMEOUT | EV_WRITE) as c_short,
                        null_mut()
                    ),
                    EV_READ as c_int
                );

                // Make sure that activating an event twice works.
                event_active(ev1, EV_WRITE as c_int, 1);
                assert_eq!(
                    event_pending(
                        ev1,
                        (EV_READ | EV_TIMEOUT | EV_WRITE) as c_short,
                        null_mut()
                    ),
                    (EV_READ | EV_WRITE) as c_int
                );

                event_del(ev1);
                event_free(ev1);
                event_base_free(base);
            }
        });
    }

    // ---- R12 ----
    //| static void
    //| test_simpletimeout(void)
    //| {
    //| 	struct timeval tv;
    //| 	struct event ev;
    //|
    //| 	setup_test("Simple timeout: ");
    //|
    //| 	tv.tv_usec = 200*1000;
    //| 	tv.tv_sec = 0;
    //| 	evutil_timerclear(&tcalled);
    //| 	evtimer_set(&ev, timeout_cb, NULL);
    //| 	evtimer_add(&ev, &tv);
    //|
    //| 	evutil_gettimeofday(&tset, NULL);
    //| 	event_dispatch();
    //| 	test_timeval_diff_eq(&tset, &tcalled, 200);
    //|
    //| 	test_ok = 1;
    //| end:
    //| 	cleanup_test();
    //| }
    #[test]
    fn test_simpletimeout() {
        watchdog("R12", deadline_ms(10_000), || {
            let global_base = new_base();
            let tcalled = Box::into_raw(Box::new(None::<Instant>));
            // SAFETY: global_base is live until event_base_free below; tcalled (the timer's argument) is freed after
            // the event; tv outlives the call that reads it.
            unsafe {
                let tv = tv_of(Duration::from_millis(200));
                let ev = event_new(global_base, -1, 0, Some(timeout_cb), tcalled.cast());
                assert!(!ev.is_null(), "evtimer_set");
                event_add(ev, &tv);

                let tset = Instant::now();
                event_base_dispatch(global_base);
                let tcalled_at = (*tcalled).expect("the timer did not fire");
                test_timeval_diff_eq(tset, tcalled_at, 200);

                event_free(ev);
                event_base_free(global_base);
                drop(Box::from_raw(tcalled));
            }
        });
    }

    // ---- shared by R13, R14 ----
    //| static void
    //| periodic_timeout_cb(evutil_socket_t fd, short event, void *arg)
    //| {
    //| 	int *count = arg;
    //|
    //| 	(*count)++;
    //| 	if (*count == 6) {
    //| 		/* call loopexit only once - on slow machines(?), it is
    //| 		 * apparently possible for this to get called twice. */
    //| 		test_ok = 1;
    //| 		event_base_loopexit(global_base, NULL);
    //| 	}
    //| }
    struct Periodic {
        count: i32,
        test_ok: i32,
        global_base: *mut event_base,
    }
    // SAFETY: arg is the test's Periodic, live until after the event is freed; global_base is the live base whose
    // loop runs this callback.
    unsafe extern "C" fn periodic_timeout_cb(_fd: c_int, _event: c_short, arg: *mut c_void) {
        let st = &mut *(arg as *mut Periodic);

        st.count += 1;
        if st.count == 6 {
            // call loopexit only once - on slow machines(?), it is apparently possible for this to get called twice.
            st.test_ok = 1;
            event_base_loopexit(st.global_base, null());
        }
    }

    // ---- R13 ----
    //| static void
    //| test_persistent_timeout(void)
    //| {
    //| 	struct timeval tv;
    //| 	struct event ev;
    //| 	int count = 0;
    //|
    //| 	evutil_timerclear(&tv);
    //| 	tv.tv_usec = 10000;
    //|
    //| 	event_assign(&ev, global_base, -1, EV_TIMEOUT|EV_PERSIST,
    //| 	    periodic_timeout_cb, &count);
    //| 	event_add(&ev, &tv);
    //|
    //| 	event_dispatch();
    //|
    //| 	event_del(&ev);
    //| }
    #[test]
    fn test_persistent_timeout() {
        watchdog("R13", deadline_ms(10_000), || {
            let global_base = new_base();
            let st = Box::into_raw(Box::new(Periodic {
                count: 0,
                test_ok: 0,
                global_base,
            }));
            // SAFETY: global_base is live until event_base_free below; st (the timer's argument) is freed after the
            // event; tv outlives the call that reads it.
            unsafe {
                let tv = tv_of(Duration::from_millis(10));

                let ev = event_new(
                    global_base,
                    -1,
                    (EV_TIMEOUT | EV_PERSIST) as c_short,
                    Some(periodic_timeout_cb),
                    st.cast(),
                );
                assert!(!ev.is_null(), "event_assign");
                event_add(ev, &tv);

                event_base_dispatch(global_base);

                event_del(ev);

                event_free(ev);
                event_base_free(global_base);
                let st = Box::from_raw(st);
                // the legacy wrapper: test_ok set (regress_main.c:392)
                assert_eq!(st.test_ok, 1, "test_ok (count {})", st.count);
            }
        });
    }

    // ---- R14 ----
    //| static void
    //| test_persistent_timeout_jump(void *ptr)
    //| {
    //| 	struct basic_test_data *data = ptr;
    //| 	struct event ev;
    //| 	int count = 0;
    //| 	struct timeval msec100 = { 0, 100 * 1000 };
    //| 	struct timeval msec50 = { 0, 50 * 1000 };
    //| 	struct timeval msec300 = { 0, 300 * 1000 };
    //|
    //| 	event_assign(&ev, data->base, -1, EV_PERSIST, periodic_timeout_cb, &count);
    //| 	event_add(&ev, &msec100);
    //| 	/* Wait for a bit */
    //| 	evutil_usleep_(&msec300);
    //| 	event_base_loopexit(data->base, &msec50);
    //| 	event_base_dispatch(data->base);
    //| 	tt_int_op(count, ==, 1);
    //|
    //| end:
    //| 	event_del(&ev);
    //| }
    // The three times are scaled by k with their ratio kept (port02c rule; k = 1 gives the C values).
    #[test]
    fn test_persistent_timeout_jump() {
        watchdog("R14", deadline_ms(10_000), || {
            let base = new_base();
            let st = Box::into_raw(Box::new(Periodic {
                count: 0,
                test_ok: 0,
                global_base: base,
            }));
            // SAFETY: base is live until event_base_free below; st (the timer's argument) is freed after the event;
            // the timevals outlive the calls that read them.
            unsafe {
                let msec100 = tv_of(deadline_ms(100));
                let msec50 = tv_of(deadline_ms(50));
                let msec300 = deadline_ms(300);

                let ev = event_new(
                    base,
                    -1,
                    EV_PERSIST as c_short,
                    Some(periodic_timeout_cb),
                    st.cast(),
                );
                assert!(!ev.is_null(), "event_assign");
                event_add(ev, &msec100);
                // Wait for a bit
                std::thread::sleep(msec300);
                event_base_loopexit(base, &msec50);
                event_base_dispatch(base);
                assert_eq!((*st).count, 1);

                event_del(ev);
                event_free(ev);
                event_base_free(base);
                drop(Box::from_raw(st));
            }
        });
    }

    // ---- R15 ----
    //| static char wbuf[4096];
    //| static char rbuf[4096];
    //| static int woff;
    //| static int roff;
    //| static int usepersist;
    //|
    //| static void
    //| multiple_write_cb(evutil_socket_t fd, short event, void *arg)
    //| {
    //| 	struct event *ev = arg;
    //| 	int len;
    //|
    //| 	len = 128;
    //| 	if (woff + len >= (int)sizeof(wbuf))
    //| 		len = sizeof(wbuf) - woff;
    //|
    //| 	len = write(fd, wbuf + woff, len);
    //| 	if (len == -1) {
    //| 		fprintf(stderr, "%s: write\n", __func__);
    //| 		if (usepersist)
    //| 			event_del(ev);
    //| 		return;
    //| 	}
    //|
    //| 	woff += len;
    //|
    //| 	if (woff >= (int)sizeof(wbuf)) {
    //| 		shutdown(fd, EVUTIL_SHUT_WR);
    //| 		if (usepersist)
    //| 			event_del(ev);
    //| 		return;
    //| 	}
    //|
    //| 	if (!usepersist) {
    //| 		if (event_add(ev, NULL) == -1)
    //| 			exit(1);
    //| 	}
    //| }
    //|
    //| static void
    //| multiple_read_cb(evutil_socket_t fd, short event, void *arg)
    //| {
    //| 	struct event *ev = arg;
    //| 	int len;
    //|
    //| 	len = read(fd, rbuf + roff, sizeof(rbuf) - roff);
    //| 	if (len == -1)
    //| 		fprintf(stderr, "%s: read\n", __func__);
    //| 	if (len <= 0) {
    //| 		if (usepersist)
    //| 			event_del(ev);
    //| 		return;
    //| 	}
    //|
    //| 	roff += len;
    //| 	if (!usepersist) {
    //| 		if (event_add(ev, NULL) == -1)
    //| 			exit(1);
    //| 	}
    //| }
    //|
    //| static void
    //| test_multiple(void)
    //| {
    //| 	struct event ev, ev2;
    //| 	int i;
    //|
    //| 	/* Multiple read and write test */
    //| 	setup_test("Multiple read/write: ");
    //| 	memset(rbuf, 0, sizeof(rbuf));
    //| 	for (i = 0; i < (int)sizeof(wbuf); i++)
    //| 		wbuf[i] = i;
    //|
    //| 	roff = woff = 0;
    //| 	usepersist = 0;
    //|
    //| 	event_set(&ev, pair[0], EV_WRITE, multiple_write_cb, &ev);
    //| 	if (event_add(&ev, NULL) == -1)
    //| 		exit(1);
    //| 	event_set(&ev2, pair[1], EV_READ, multiple_read_cb, &ev2);
    //| 	if (event_add(&ev2, NULL) == -1)
    //| 		exit(1);
    //| 	event_dispatch();
    //|
    //| 	if (roff == woff)
    //| 		test_ok = memcmp(rbuf, wbuf, sizeof(wbuf)) == 0;
    //|
    //| 	cleanup_test();
    //| }
    struct Multiple {
        wbuf: [u8; 4096],
        rbuf: [u8; 4096],
        woff: usize,
        roff: usize,
        usepersist: bool,
        add_failed: bool,
    }
    // the callback's argument: its own event (C: `arg`) and the test's state (C: the globals)
    struct MultipleArg {
        ev: *mut event,
        st: *mut Multiple,
    }
    // SAFETY: (both callbacks) arg is one of the test's MultipleArg, and its `st` the test's Multiple, all live until
    // after the events are freed; ev is the callback's own live event.
    unsafe extern "C" fn multiple_write_cb(fd: c_int, _event: c_short, arg: *mut c_void) {
        let a = &*(arg as *const MultipleArg);
        let st = &mut *a.st;
        let ev = a.ev;

        let mut len = 128;
        if st.woff + len >= st.wbuf.len() {
            len = st.wbuf.len() - st.woff;
        }

        let n = write_fd(fd, &st.wbuf[st.woff..st.woff + len]);
        if n == -1 {
            eprintln!("multiple_write_cb: write");
            if st.usepersist {
                event_del(ev);
            }
            return;
        }

        st.woff += n as usize;

        if st.woff >= st.wbuf.len() {
            libc::shutdown(fd, libc::SHUT_WR);
            if st.usepersist {
                event_del(ev);
            }
            return;
        }

        if !st.usepersist && event_add(ev, null()) == -1 {
            st.add_failed = true;
        }
    }
    // SAFETY: as multiple_write_cb.
    unsafe extern "C" fn multiple_read_cb(fd: c_int, _event: c_short, arg: *mut c_void) {
        let a = &*(arg as *const MultipleArg);
        let st = &mut *a.st;
        let ev = a.ev;

        let roff = st.roff;
        let len = read_fd(fd, &mut st.rbuf[roff..]);
        if len == -1 {
            eprintln!("multiple_read_cb: read");
        }
        if len <= 0 {
            if st.usepersist {
                event_del(ev);
            }
            return;
        }

        st.roff += len as usize;
        if !st.usepersist && event_add(ev, null()) == -1 {
            st.add_failed = true;
        }
    }
    #[test]
    fn test_multiple() {
        watchdog("R15", deadline_ms(10_000), || {
            let global_base = new_base();
            let (p0, p1) = pair();
            let mut wbuf = [0u8; 4096];
            for (i, b) in wbuf.iter_mut().enumerate() {
                *b = i as u8;
            }
            let st = Box::into_raw(Box::new(Multiple {
                wbuf,
                rbuf: [0u8; 4096],
                woff: 0,
                roff: 0,
                usepersist: false,
                add_failed: false,
            }));
            let arg = Box::into_raw(Box::new(MultipleArg { ev: null_mut(), st }));
            let arg2 = Box::into_raw(Box::new(MultipleArg { ev: null_mut(), st }));
            // SAFETY: global_base is live until event_base_free below; st, arg and arg2 (the callbacks' arguments)
            // are freed after the events.
            unsafe {
                let ev = event_new(
                    global_base,
                    p0.as_raw_fd(),
                    EV_WRITE as c_short,
                    Some(multiple_write_cb),
                    arg.cast(),
                );
                assert!(!ev.is_null(), "event_set");
                (*arg).ev = ev;
                assert_ne!(event_add(ev, null()), -1);
                let ev2 = event_new(
                    global_base,
                    p1.as_raw_fd(),
                    EV_READ as c_short,
                    Some(multiple_read_cb),
                    arg2.cast(),
                );
                assert!(!ev2.is_null(), "event_set");
                (*arg2).ev = ev2;
                assert_ne!(event_add(ev2, null()), -1);
                event_base_dispatch(global_base);

                event_free(ev);
                event_free(ev2);
                event_base_free(global_base);
                drop(Box::from_raw(arg));
                drop(Box::from_raw(arg2));
                let st = Box::from_raw(st);
                assert!(!st.add_failed, "event_add in a callback failed");
                let test_ok = st.roff == st.woff && st.rbuf == st.wbuf;
                assert!(test_ok, "roff {} woff {}", st.roff, st.woff);
            }
        });
    }
}

// =====================================================================================================================
// link.rs (D-10600 Q3)
// =====================================================================================================================
// The two tests of crates/tr-libevent-sys/tests/link.rs that test the C library alone, migrated to the Rust code that
// replaced that C: same names, same assertions where the Rust operation can fail, the original body quoted above each
// as `//|` lines. The base type and its two calls come from the golden adapter's `ev` (rw31f_golden.rs), so they flip
// with it.
mod link {
    use super::super::rw31f_golden::ev::{event_base_free, event_base_new};
    use crate::rpc_conn::{ConnHost, HostWeak, HttpServer, Listener, RequestRef};
    use std::rc::Rc;
    use std::sync::Arc;

    //| #[test]
    //| fn evbuffer_round_trip() {
    //|     unsafe {
    //|         let buf = evbuffer_new();
    //|         assert!(!buf.is_null());
    //|         let data = b"hello libevent";
    //|         assert_eq!(evbuffer_add(buf, data.as_ptr().cast(), data.len()), 0);
    //|         assert_eq!(evbuffer_get_length(buf), data.len());
    //|         let mut out = [0u8; 32];
    //|         let n = evbuffer_remove(buf, out.as_mut_ptr().cast(), out.len());
    //|         assert_eq!(n as usize, data.len());
    //|         assert_eq!(&out[..data.len()], data);
    //|         assert_eq!(evbuffer_get_length(buf), 0);
    //|         evbuffer_free(buf);
    //|     }
    //| }
    // The replacement of evbuffer since RW-31d is the Vec<u8> model of rpc_http.rs:13-14 (bytes added at the end, removed
    // from the front as evbuffer_remove and evbuffer_drain do; rpc_conn.rs Conn::input/out, rpc_server.rs EvBuf).
    // evbuffer_remove(buf, out, len) is "copy min(length, len) bytes from the front, then drain them" (buffer.c
    // 1170-1181, the form rpc_http.rs:5445-5453 uses).
    // D-10602: the null-pointer check and the `add == 0` check (link.rs:12, 14), and the C lines that make them fail:
    //|         assert!(!buf.is_null());
    //|         assert_eq!(evbuffer_add(buf, data.as_ptr().cast(), data.len()), 0);
    //| buffer.c:366: 	buffer = mm_calloc(1, sizeof(struct evbuffer));
    //| buffer.c:367: 	if (buffer == NULL)
    //| buffer.c:368: 		return (NULL);
    //| buffer.c:1734: 	int result = -1;
    //| buffer.c:1738: 	if (buf->freeze_end) {
    //| buffer.c:1739: 		goto done;
    //| buffer.c:1742: 	if (datlen > EV_SIZE_MAX - buf->total_len) {
    //| buffer.c:1743: 		goto done;
    // no counterpart (a Vec cannot be null; push cannot fail)
    #[test]
    fn evbuffer_round_trip() {
        let mut buf: Vec<u8> = Vec::new();
        let data = b"hello libevent";
        buf.extend_from_slice(data);
        assert_eq!(buf.len(), data.len());
        let mut out = [0u8; 32];
        let n = buf.len().min(out.len());
        out[..n].copy_from_slice(&buf[..n]);
        buf.drain(..n);
        assert_eq!(n, data.len());
        assert_eq!(&out[..data.len()], data);
        assert_eq!(buf.len(), 0);
        drop(buf);
    }

    //| #[test]
    //| fn evhttp_new_succeeds() {
    //|     unsafe {
    //|         let base = event_base_new();
    //|         let http = evhttp_new(base);
    //|         assert!(!http.is_null());
    //|         evhttp_free(http);
    //|         event_base_free(base);
    //|     }
    //| }
    // The replacement of evhttp since RW-31d is the server core of rpc_conn.rs: evhttp_new plus the bind of a listener is
    // `HttpServer::start(host, base, listener)` (None where evhttp_new returns NULL); evhttp_free is its Drop. The host is
    // the smallest `ConnHost` (no request reaches it: nothing connects).
    struct NoHost(Arc<NoWeak>);
    struct NoWeak;
    impl HostWeak for NoWeak {
        type Host = NoHost;
        fn upgrade(&self) -> Option<Rc<NoHost>> {
            None
        }
    }
    impl ConnHost for NoHost {
        type Weak = NoWeak;
        fn weak_handle(&self) -> Arc<NoWeak> {
            Arc::clone(&self.0)
        }
        fn with_http<R>(&self, _f: impl FnOnce(&mut HttpServer) -> R) -> Option<R> {
            None
        }
        fn handle_request(&self, _req: RequestRef) {}
    }

    #[test]
    fn evhttp_new_succeeds() {
        // SAFETY: the base is made here and freed last, after the server (and with it the base's timer bridge) is gone.
        unsafe {
            let base = event_base_new();
            let host = NoHost(Arc::new(NoWeak));
            let listener = Listener::bind_tcp(Some(b"127.0.0.1"), 0).expect("bind 127.0.0.1:0");
            let http = HttpServer::start(&host, base, listener);
            assert!(http.is_some());
            drop(http);
            event_base_free(base);
        }
    }
}
