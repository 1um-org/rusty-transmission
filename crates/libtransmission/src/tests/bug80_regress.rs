// BUG-80 regression tests (not translated from upstream; no line format, no ledger row): the rpc server's settings were a
// `RefCell<Config>` read and written without a lock by callers on other threads while the session thread borrowed it
// ("RefCell already mutably borrowed" at start_server, D-6941 item 1). They are now behind a Mutex.
use super::test_fixtures::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::Duration;

// The session thread holds the settings guard (as a handler does) and signals "held"; only then does another thread call
// the public getters and setters. They must wait for the guard (none panics); the session thread releases it when the
// caller has returned, or after 2 s. With a RefCell the caller panics at once, so the test always fails.
TEST_F!(
    SessionTest,
    bug80OffThreadSettingsCallsWhileSessionThreadHoldsConfig,
    |this| {
        let sp = SessionPtr::new(this.session_);
        let (held_tx, held_rx) = mpsc::channel::<()>();
        let done = Arc::new(AtomicBool::new(false));
        let done2 = Arc::clone(&done);
        // SAFETY: session is live; the closure runs on the session thread and ends before the test does (joined below).
        unsafe {
            tr_session::run_in_session_thread(
                this.session_,
                move || {
                    // SAFETY: the session outlives this closure (the test waits for the caller thread below)
                    let session = unsafe { &mut *sp.get() };
                    session
                        .rpc_server_
                        .as_deref()
                        .unwrap()
                        .hold_cfg_for_test(|| {
                            let _ = held_tx.send(());
                            let start = std::time::Instant::now();
                            while !done2.load(Ordering::SeqCst)
                                && start.elapsed() < Duration::from_secs(2)
                            {
                                std::thread::sleep(Duration::from_millis(5));
                            }
                        });
                },
                (),
            )
        };
        held_rx
            .recv_timeout(Duration::from_secs(20))
            .expect("session thread did not take the settings");

        let sp2 = SessionPtr::new(this.session_);
        let done3 = Arc::clone(&done);
        let caller = std::thread::spawn(move || {
            // SAFETY: the session is live for the call
            let session = unsafe { &*sp2.get() };
            let _settings = tr_sessionGetSettings(session);
            // SAFETY: the session is live for the call
            unsafe { tr_sessionSetRPCEnabled(sp2.get(), false) };
            // SAFETY: the session is live for the call
            let _ = tr_sessionIsRPCEnabled(unsafe { &*sp2.get() });
            done3.store(true, Ordering::SeqCst);
        });
        EXPECT_TRUE!(caller.join().is_ok());
        // a later call on the session thread still works
        let (tx, rx) = mpsc::channel::<()>();
        // SAFETY: session is live
        unsafe {
            tr_session::run_in_session_thread(
                this.session_,
                move || {
                    let _ = tx.send(());
                },
                (),
            )
        };
        EXPECT_TRUE!(rx.recv_timeout(Duration::from_secs(20)).is_ok());
    }
);

// run_in_session (tr_sessionSetRPCEnabled from another thread) must not touch the server's Rc/Weak counts on the caller's
// thread: they are not atomic and the session thread changes them (reply tokens, start retry, request upgrade). The
// session thread is parked, so a count read here is stable; the old code cloned the Weak on the caller's thread (+1).
TEST_F!(
    SessionTest,
    bug80OffThreadSetterLeavesServerWeakCountAlone,
    |this| {
        let sp = SessionPtr::new(this.session_);
        let (parked_tx, parked_rx) = mpsc::channel::<()>();
        let (go_tx, go_rx) = mpsc::channel::<()>();
        // SAFETY: session is live; the closure ends before the test does (the final round trip below)
        unsafe {
            tr_session::run_in_session_thread(
                this.session_,
                move || {
                    let _ = parked_tx.send(());
                    let _ = go_rx.recv_timeout(Duration::from_secs(20));
                },
                (),
            )
        };
        parked_rx
            .recv_timeout(Duration::from_secs(20))
            .expect("session thread did not park");
        let sp2 = SessionPtr::new(this.session_);
        let caller = std::thread::spawn(move || {
            // SAFETY: the session is live for the calls; the session thread is parked and does not touch the server
            let before = unsafe { &*sp2.get() }
                .rpc_server_
                .as_deref()
                .unwrap()
                .weak_count_for_test();
            // SAFETY: as above
            unsafe { tr_sessionSetRPCEnabled(sp2.get(), false) };
            // SAFETY: as above
            unsafe { tr_sessionSetRPCEnabled(sp2.get(), true) };
            // SAFETY: as above
            let after = unsafe { &*sp2.get() }
                .rpc_server_
                .as_deref()
                .unwrap()
                .weak_count_for_test();
            (before, after)
        });
        let counts = caller.join();
        let _ = go_tx.send(());
        let (before, after) = counts.expect("caller thread panicked");
        EXPECT_EQ!(before, after);
        // the queued stop/start closures run once the session thread is free
        let (tx, rx) = mpsc::channel::<()>();
        // SAFETY: session is live
        unsafe {
            tr_session::run_in_session_thread(
                this.session_,
                move || {
                    let _ = tx.send(());
                },
                (),
            )
        };
        EXPECT_TRUE!(rx.recv_timeout(Duration::from_secs(20)).is_ok());
    }
);
