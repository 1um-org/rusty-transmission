// BUG-80 regression tests (not translated from upstream; no line format, no ledger row): the rpc server's settings were a
// `RefCell<Config>` read and written without a lock by callers on other threads while the session thread borrowed it
// ("RefCell already mutably borrowed" at start_server, D-6941 item 1). They are now behind a Mutex.
use super::test_fixtures::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::*;
use std::sync::mpsc;
use std::time::Duration;

// The session thread holds the settings guard (as a handler does) while another thread calls the public getters and
// setters: they wait for the guard; none panics.
TEST_F!(
    SessionTest,
    bug80OffThreadSettingsCallsWhileSessionThreadHoldsConfig,
    |this| {
        let sp = SessionPtr::new(this.session_);
        let (held_tx, held_rx) = mpsc::channel::<()>();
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
                            std::thread::sleep(Duration::from_millis(300));
                        });
                },
                (),
            )
        };
        held_rx
            .recv_timeout(Duration::from_secs(20))
            .expect("session thread did not take the settings");

        let sp2 = SessionPtr::new(this.session_);
        let caller = std::thread::spawn(move || {
            // SAFETY: the session is live for the call
            let session = unsafe { &*sp2.get() };
            let _settings = tr_sessionGetSettings(session);
            // SAFETY: the session is live for the call
            unsafe { tr_sessionSetRPCEnabled(sp2.get(), false) };
            // SAFETY: the session is live for the call
            let _ = tr_sessionIsRPCEnabled(unsafe { &*sp2.get() });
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
