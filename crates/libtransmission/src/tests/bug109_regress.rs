// BUG-109 (cell A106, OWNER option U): a panic on the session thread ends the process (the port's form of upstream's
// terminate, session-thread.cc:218). Not translated from upstream; no line format, no ledger row. Design:
// docs/audit/batches/A106/BUG-109-design.md (r4), run plan: BUG-109-run-plan.md.
//
// The cases that abort the process run in a child process of the test binary (the parent re-runs itself with
// `--exact <path> --nocapture --test-threads=1` and the env var TR_BUG109_CHILD, which only this file reads). They are
// compiled for Linux only (`not(miri)` too): no deliberate crash on the macOS host (RULEBOOK-OPS "No deliberate crash").
// A child that turns the test flag SESSION_THREAD_PANIC_ABORTS on does so as its first statement and never in the test
// process itself (process-global: it would make any other test's session-thread panic abort the whole binary).
// The parent asserts `running 1 test` in the child's stdout for every case, so a filtered-out child cannot pass.
#![cfg_attr(any(miri, not(target_os = "linux")), allow(unused_imports, dead_code))]
use crate::session::*;
use crate::shim;
use crate::shim::time::milliseconds;

// Linux-only items (cfg on each item, so the test paths stay `tests::bug109_regress::<fn>`)
macro_rules! linux_only {
    ($($i:item)*) => {
        $(
            #[cfg(all(target_os = "linux", not(miri)))]
            $i
        )*
    };
}

linux_only! {
    use crate::ev_loop::evcompat::EVLOOP_NONBLOCK;
    use crate::ev_loop::{ActiveEvent, EvLoop};
    use crate::log::*;
    use crate::quark::*;
    use crate::session_thread::{tr_session_thread, SESSION_THREAD_PANIC_ABORTS};
    use crate::tests::test_fixtures::test_deadline_scale;
    use crate::timer::{Timer, TimerMaker};
    use crate::timer_ev::EvTimerMaker;
    use crate::variant::*;
    use std::io::Write as _;
    use std::os::fd::AsRawFd;
    use std::os::unix::net::UnixStream;
    use std::os::unix::process::ExitStatusExt;
    use std::process::{Command, ExitStatus, Stdio};
    use std::sync::atomic::Ordering::SeqCst;
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    const CHILD_ENV: &str = "TR_BUG109_CHILD";
    // the prefix of session_thread_panicked()'s line (session_thread.rs), the only place that writes it
    const BUG109_LINE: &str = "transmission: a panic on the session thread (";

    // writes "<tag>-unwound" to stderr when dropped: a destructor ran
    struct Unwound(&'static str);
    impl Drop for Unwound {
        fn drop(&mut self) {
            let _ = writeln!(std::io::stderr(), "{}-unwound", self.0);
        }
    }

    struct Outcome {
        status: ExitStatus,
        stdout: String,
        stderr: String,
    }
    impl Outcome {
        fn dump(&self) -> String {
            format!("status {:?}\n--- stdout\n{}\n--- stderr\n{}", self.status, self.stdout, self.stderr)
        }
        // position of `s` in stderr; fails the test (with the child's output) if it is missing
        fn pos(&self, s: &str) -> usize {
            self.stderr.find(s).unwrap_or_else(|| panic!("stderr has no {s:?}\n{}", self.dump()))
        }
        fn has(&self, s: &str) -> bool {
            self.stderr.contains(s)
        }
        fn ran_one(&self) {
            assert!(self.stdout.contains("running 1 test"), "the child did not run exactly this test\n{}", self.dump());
        }
        fn aborted(&self) {
            self.ran_one();
            assert_eq!(self.status.signal(), Some(libc::SIGABRT), "the child did not die of SIGABRT\n{}", self.dump());
            assert!(!self.stdout.contains("test result:"), "the child finished its test\n{}", self.dump());
        }
        fn passed(&self) {
            self.ran_one();
            assert!(self.status.success() && self.stdout.contains("1 passed"), "the child did not pass\n{}", self.dump());
        }
        // the abort cases of the session thread: the panic message, then the BUG-109 line; no destructor ran on the
        // session thread (`<tag>-unwound`), no other thread went on (`<tag>-main-proceeded`)
        fn session_thread_abort(&self, tag: &str) {
            self.aborted();
            assert!(self.pos(tag) < self.pos(BUG109_LINE), "the message must come before the BUG-109 line\n{}", self.dump());
            assert!(!self.has(&format!("{tag}-unwound")), "a destructor ran before the abort\n{}", self.dump());
            assert!(!self.has(&format!("{tag}-main-proceeded")), "another thread went on\n{}", self.dump());
        }
    }

    // the marker holds the case name: a variable leaked into a parent run names no case of it, so it stays a parent
    fn is_child(name: &str) -> bool {
        std::env::var_os(CHILD_ENV).as_deref() == Some(std::ffi::OsStr::new(name))
    }

    // The parent half: runs this test's own child and returns its outcome; None in the child (it runs its body)
    fn child_case(name: &str) -> Option<Outcome> {
        if is_child(name) {
            return None;
        }
        let dir = std::env::temp_dir().join(format!("bug109-child-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (out_path, err_path) = (dir.join("stdout"), dir.join("stderr"));
        let path = format!("tests::bug109_regress::{name}");
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &path, "--nocapture", "--test-threads=1"])
            .env(CHILD_ENV, name)
            .stdout(Stdio::from(std::fs::File::create(&out_path).unwrap()))
            .stderr(Stdio::from(std::fs::File::create(&err_path).unwrap()))
            .spawn()
            .expect("spawn the child");
        let child_pid = child.id();
        let end = Instant::now() + Duration::from_secs(60 * u64::from(test_deadline_scale()));
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break status;
            }
            if Instant::now() > end {
                let _ = child.kill(); // SIGKILL
                let _ = child.wait();
                panic!("{name}: the child hung (killed after 60 s)");
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        let read = |p: &std::path::Path| String::from_utf8_lossy(&std::fs::read(p).unwrap_or_default()).into_owned();
        let outcome = Outcome { status, stdout: read(&out_path), stderr: read(&err_path) };
        let _ = std::fs::remove_dir_all(&dir);
        // the child's own session dir (fresh_dir: `bug109-<label>-<child pid>`): an abort path cannot clean it up
        for label in ["a4", "s1", "t1", "i1"] {
            let _ = std::fs::remove_dir_all(std::env::temp_dir().join(format!("bug109-{label}-{child_pid}")));
        }
        Some(outcome)
    }

    // the child's first statement where the case needs the abort mode
    fn flag_on() {
        SESSION_THREAD_PANIC_ABORTS.store(true, SeqCst);
    }

    // the child's main thread waits here for the abort; reaching the end of the wait is a failure the parent sees
    fn linger() {
        std::thread::sleep(Duration::from_secs(10));
    }

    // a connected non-blocking socket pair; one byte written to the second makes the first readable
    // (copy of readable_pair in rw31f_ev_loop_unit.rs, which is private there)
    fn readable_pair() -> (UnixStream, UnixStream) {
        let (a, b) = UnixStream::pair().expect("socketpair");
        a.set_nonblocking(true).unwrap();
        b.set_nonblocking(true).unwrap();
        (&b).write_all(b"x").unwrap();
        (a, b)
    }

    fn fresh_dir(label: &str) -> String {
        let d = std::env::temp_dir().join(format!("bug109-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d.to_str().unwrap().to_string()
    }

    fn settings_for(dir: &str) -> tr_variant {
        crate::utils::tr_lib_init();
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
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

    fn init_session(label: &str) -> (String, *mut tr_session) {
        let dir = fresh_dir(label);
        let settings = settings_for(&dir);
        let session = tr_sessionInit(dir.as_bytes(), false, &settings);
        (dir, session)
    }

    // A1: a closure queued to the session thread panics
    #[test]
    fn a1_queued_closure_aborts() {
        let Some(o) = child_case("a1_queued_closure_aborts") else {
            flag_on();
            let mut st = <dyn tr_session_thread>::create().expect("tr_session_thread::create");
            let (tx, rx) = mpsc::channel::<()>();
            st.queue(Box::new(move || {
                let _u = Unwound("bug109-A1");
                let _tx = tx;
                panic!("bug109-A1")
            }));
            if rx.recv().is_err() {
                eprintln!("bug109-A1-main-proceeded");
            }
            drop(st);
            return;
        };
        o.session_thread_abort("bug109-A1");
    }

    // A2: a timer callback on the session thread panics
    #[test]
    fn a2_timer_callback_aborts() {
        let Some(o) = child_case("a2_timer_callback_aborts") else {
            flag_on();
            let mut st = <dyn tr_session_thread>::create().expect("tr_session_thread::create");
            let maker = EvTimerMaker::new(st.event_base());
            let mut t = maker.create().expect("EvTimerMaker::create");
            t.set_callback(Box::new(|| {
                let _u = Unwound("bug109-A2");
                panic!("bug109-A2")
            }));
            t.start_single_shot(milliseconds(0));
            linger();
            eprintln!("bug109-A2-main-proceeded");
            drop(t);
            drop(st);
            return;
        };
        o.session_thread_abort("bug109-A2");
    }

    // A3: a socket callback on the session thread panics (the hook pre-empts K7's catch, ev_loop.rs)
    #[test]
    fn a3_socket_callback_aborts() {
        let Some(o) = child_case("a3_socket_callback_aborts") else {
            flag_on();
            let mut st = <dyn tr_session_thread>::create().expect("tr_session_thread::create");
            let base = st.event_base() as usize;
            let (a, b) = readable_pair();
            let fd = a.as_raw_fd();
            st.queue(Box::new(move || {
                let core = crate::ev_loop::loop_of(base).expect("live loop");
                core.watch_fd(
                    fd,
                    Box::new(|_fd| {
                        let _u = Unwound("bug109-A3");
                        panic!("bug109-A3")
                    }),
                )
                .unwrap();
            }));
            linger();
            eprintln!("bug109-A3-main-proceeded");
            drop((a, b));
            drop(st);
            return;
        };
        o.session_thread_abort("bug109-A3");
    }

    // A4: a panic on the session thread while a tr_sessionClose is in flight (its closeImplPart1 is queued behind the
    // panicking closure and the closer waits on the promise): the close does not hang and does not return. The closure
    // waits for a helper thread that fires after ~300 ms (a sleep, not an ordering: the main thread is by then past the
    // post, in the close's wait); the hook aborts at the panic, so the guard is never reached here: its no-set during
    // an unwind is pinned by G1.
    #[test]
    fn a4_close_with_session_thread_panic_aborts() {
        let Some(o) = child_case("a4_close_with_session_thread_panic_aborts") else {
            flag_on();
            let (_dir, session) = init_session("a4");
            let sp = session as usize;
            let (tx, rx) = mpsc::channel::<()>();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(300));
                let _ = tx.send(());
            });
            // SAFETY: the session is live and only the registry key is used; the closure runs on the session thread
            unsafe {
                tr_session::run_in_session_thread(
                    sp as *mut tr_session,
                    move || {
                        let _ = rx.recv();
                        let _u = Unwound("bug109-A4");
                        panic!("bug109-A4");
                    },
                    (),
                )
            };
            // SAFETY: the session is live, this is not the session thread, and the session is closed once
            unsafe { tr_sessionClose(session, 5) };
            eprintln!("bug109-A4-main-proceeded");
            return;
        };
        o.session_thread_abort("bug109-A4");
    }

    // B1: the backstop: the hook is replaced after the first session thread started, the panic unwinds to the spawn
    // closure's catch, which aborts with the same line
    #[test]
    fn b1_backstop_aborts_when_the_hook_was_replaced() {
        let Some(o) = child_case("b1_backstop_aborts_when_the_hook_was_replaced") else {
            flag_on();
            let mut st = <dyn tr_session_thread>::create().expect("tr_session_thread::create");
            std::panic::set_hook(Box::new(|i| eprintln!("bug109-user-hook: {i}")));
            st.queue(Box::new(|| {
                let _u = Unwound("bug109-B1");
                panic!("bug109-B1")
            }));
            linger();
            eprintln!("bug109-B1-main-proceeded");
            drop(st);
            return;
        };
        o.aborted();
        assert!(o.has("bug109-user-hook"), "{}", o.dump());
        assert!(o.has("bug109-B1-unwound"), "the unwind did not reach the backstop\n{}", o.dump());
        assert!(o.has(BUG109_LINE), "{}", o.dump());
    }

    // N1: panics on threads that are not the session thread are untouched by the hook (the previous hook still prints,
    // the unwind and every catch_unwind work as before); then a session-thread panic aborts
    #[test]
    fn n1_non_session_threads_are_untouched() {
        let Some(o) = child_case("n1_non_session_threads_are_untouched") else {
            flag_on();
            let mut st = <dyn tr_session_thread>::create().expect("tr_session_thread::create");
            assert!(std::thread::spawn(|| {
                panic!("bug109-N1-thread");
            })
            .join().is_err());
            assert!(std::panic::catch_unwind(|| {
                panic!("bug109-N1-caught");
            })
            .is_err());
            // a bare EvLoop run by a plain thread whose callback panics (rw31f_ev_loop_unit.rs pattern)
            let looper = std::thread::spawn(|| {
                let lp = EvLoop::new().expect("EvLoop::new");
                let boom = ActiveEvent::new(&lp, Box::new(|| panic!("bug109-N1-loop"))).unwrap();
                boom.activate();
                // SAFETY: loop-thread contract: lp and its callback are this thread's own; no other thread runs it
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe { lp.run(EVLOOP_NONBLOCK as i32) }));
                assert!(r.is_err(), "the panic reaches the caller of run");
            });
            looper.join().expect("the loop thread's own catch_unwind caught the panic");
            // r3: a task panic re-raised by AsyncFuture::get off the session thread is still an unwind
            let r = std::panic::catch_unwind(|| crate::shim::async_launch(|| -> i32 { panic!("bug109-N1-task") }).get());
            let payload = r.expect_err("get() re-raises the task's panic");
            assert_eq!(payload.downcast_ref::<&str>().copied(), Some("bug109-N1-task"));
            eprintln!("bug109-N1: 4 caught");
            st.queue(Box::new(|| panic!("bug109-N1-session")));
            linger();
            drop(st);
            return;
        };
        o.aborted();
        let caught = o.pos("bug109-N1: 4 caught");
        for msg in ["bug109-N1-thread", "bug109-N1-caught", "bug109-N1-loop", "bug109-N1-task"] {
            assert!(o.pos(msg) < caught, "{msg} must be printed before `4 caught`\n{}", o.dump());
        }
        assert!(caught < o.pos("bug109-N1-session"), "{}", o.dump());
        assert!(o.pos("bug109-N1-session") < o.pos(BUG109_LINE), "{}", o.dump());
        assert!(caught < o.pos(BUG109_LINE), "the BUG-109 line before `4 caught`: the hook aborted a non-session thread\n{}", o.dump());
    }

    // D1 (r3, Q2): a DNS task's panic re-raised by AsyncFuture::get on the session thread (announcer_udp.rs:874) takes
    // the abort path before any unwind
    #[test]
    fn d1_future_get_reraise_on_the_session_thread_aborts() {
        let Some(o) = child_case("d1_future_get_reraise_on_the_session_thread_aborts") else {
            flag_on();
            let mut st = <dyn tr_session_thread>::create().expect("tr_session_thread::create");
            st.queue(Box::new(|| {
                let _u = Unwound("bug109-D1");
                let v = crate::shim::async_launch(|| -> i32 { panic!("bug109-D1-task") }).get();
                eprintln!("bug109-D1-returned {v}");
            }));
            linger();
            eprintln!("bug109-D1-main-proceeded");
            drop(st);
            return;
        };
        o.aborted();
        assert!(o.pos("bug109-D1-task") < o.pos(BUG109_LINE), "{}", o.dump());
        for s in ["bug109-D1-unwound", "bug109-D1-returned", "bug109-D1-main-proceeded"] {
            assert!(!o.has(s), "{s} in the child's stderr\n{}", o.dump());
        }
    }

    // G1: abort mode on, a guard dropped during an unwind on a thread that is not the session thread: no set (that
    // thread unwinds normally and does not abort); a guard dropped normally sets
    #[test]
    fn g1_guard_does_not_set_during_an_unwind_in_abort_mode() {
        let Some(o) = child_case("g1_guard_does_not_set_during_an_unwind_in_abort_mode") else {
            flag_on();
            let mut p1 = shim::Promise::<()>::new();
            let f1 = p1.get_future();
            let mut p2 = shim::Promise::<()>::new();
            let f2 = p2.get_future();
            let (pp1, pp2): (*mut shim::Promise<()>, *mut shim::Promise<()>) = (&mut p1, &mut p2);
            let (g1, g2) = (ClosePromiseGuard::new_for_test(pp1), ClosePromiseGuard::new_for_test(pp2));
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
                let _g = g1;
                panic!("bug109-g1");
            }));
            assert!(r.is_err());
            assert!(!f1.wait_for(milliseconds(0)), "the guard set the promise during an unwind in abort mode");
            drop(g2);
            assert!(f2.wait_for(milliseconds(0)), "a guard dropped normally must set the promise");
            return;
        };
        o.passed();
    }

    // S1: a second tr_sessionClose (run on the closer after the first close's guard closed the loop, by the BUG-102
    // test hook H1) is refused: debug builds abort (assertion), release builds return without touching the session
    #[test]
    fn s1_second_close_is_refused() {
        let Some(o) = child_case("s1_second_close_is_refused") else {
            let (_dir, session) = init_session("s1");
            let sp = session as usize;
            close_hooks::set(sp, move || {
                // SAFETY: a second close of a session whose first close is under way: refused by the loop (the
                // contract breach this test pins); the pointer is only the registry key before the refusal
                unsafe { tr_sessionClose(sp as *mut tr_session, 0) };
                eprintln!("bug109-S1: second close returned");
            });
            // SAFETY: the session is live, this is not the session thread, and the session is closed once
            unsafe { tr_sessionClose(session, 5) };
            return;
        };
        if cfg!(debug_assertions) {
            o.aborted();
            assert!(o.has("assertion failed: tr_sessionClose: second close of the same session"), "{}", o.dump());
        } else {
            o.passed();
            assert!(o.has("bug109-S1: second close returned"), "{}", o.dump());
        }
    }

    // T1: tr_sessionSet whose post is refused (called from H1, after the first close's guard) does not return as if
    // the settings had been applied: debug builds abort, release builds return
    #[test]
    fn t1_session_set_refused_post() {
        let Some(o) = child_case("t1_session_set_refused_post") else {
            let (_dir, session) = init_session("t1");
            let sp = session as usize;
            close_hooks::set(sp, move || {
                let settings = tr_variant::make_map(0);
                // SAFETY: refused by the loop (the first close has closed it): the closure never runs; the session
                // memory is still live at H1 (before the first member drop)
                unsafe { tr_sessionSet(sp as *mut tr_session, &settings) };
                eprintln!("bug109-T1: returned");
            });
            // SAFETY: the session is live, this is not the session thread, and the session is closed once
            unsafe { tr_sessionClose(session, 5) };
            return;
        };
        if cfg!(debug_assertions) {
            o.aborted();
            assert!(o.has("assertion failed: tr_sessionSet: the settings closure was dropped without running"), "{}", o.dump());
            assert!(!o.has("bug109-T1: returned"), "{}", o.dump());
        } else {
            o.passed();
            assert!(o.has("bug109-T1: returned"), "{}", o.dump());
        }
    }

    // I1: tr_sessionInit whose initImpl closure unwinds (flag OFF: the session thread unwinds instead of aborting in the
    // hook; test hook H2 panics at the start of initImpl): the dropped done Sender is noticed. Debug builds abort
    // (assertion, no BUG-109 line: the hook is not installed), release builds return the session as before
    #[test]
    fn i1_session_init_dropped_closure() {
        let Some(o) = child_case("i1_session_init_dropped_closure") else {
            let dir = fresh_dir("i1");
            let settings = settings_for(&dir);
            init_hooks::set(dir.as_bytes(), || panic!("bug109-I1"));
            let _session = tr_sessionInit(dir.as_bytes(), false, &settings);
            eprintln!("bug109-I1: returned");
            // the session thread is dead: no close
            std::process::exit(0);
        };
        if cfg!(debug_assertions) {
            o.aborted();
            let msg = "assertion failed: tr_sessionInit: initImpl's closure was dropped without running to its end";
            assert!(o.pos("bug109-I1") < o.pos(msg), "{}", o.dump());
            assert!(!o.has(BUG109_LINE), "the flag is off: the hook must not be installed\n{}", o.dump());
        } else {
            o.ran_one();
            assert!(o.status.success(), "{}", o.dump());
            assert!(o.has("bug109-I1: returned"), "{}", o.dump());
        }
    }
}

// G0: default mode (flag off), in process, all platforms, Miri: the guard still sets the promise when dropped during an
// unwind (today's behaviour for test builds; bug102 T5 relies on it). The future is taken before the raw pointer is
// formed and `p` is not touched while the guard lives.
#[test]
fn g0_guard_sets_during_an_unwind_in_default_mode() {
    let mut p = shim::Promise::<()>::new();
    let f = p.get_future();
    let pp: *mut shim::Promise<()> = &mut p;
    let g = ClosePromiseGuard::new_for_test(pp);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let _g = g;
        panic!("bug109-g0");
    }));
    assert!(r.is_err());
    assert!(
        f.wait_for(milliseconds(0)),
        "the guard must set the promise during an unwind in default mode"
    );
}
