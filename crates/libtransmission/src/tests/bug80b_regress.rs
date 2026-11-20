// BUG-80b regression tests (not translated from upstream; no line format, no ledger row): `unsafe impl Sync for SessionWeak`
// relies on the server's `Weak` being cloned and upgraded only on the session thread. Debug builds now assert it
// (`debug_assert_session_thread`, rpc_server.rs). The off-thread tests expect a Rust panic (caught by `join`), never a signal.
use super::test_fixtures::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::*;
use std::sync::mpsc;
use std::time::Duration;

#[cfg(debug_assertions)]
TEST_F!(
    SessionTest,
    bug80bWeakCloneOffSessionThreadAsserts,
    |this| {
        let sp = SessionPtr::new(this.session_);
        let caller = std::thread::spawn(move || {
            // SAFETY: the session is live for the call; the hook only reads the Weak and the session_thread_ field
            unsafe { &*sp.get() }
                .rpc_server_
                .as_deref()
                .unwrap()
                .clone_weak_for_test();
        });
        EXPECT_TRUE!(caller.join().is_err());
    }
);

#[cfg(debug_assertions)]
TEST_F!(SessionTest, bug80bUpgradeOffSessionThreadAsserts, |this| {
    let sp = SessionPtr::new(this.session_);
    let caller = std::thread::spawn(move || {
        // SAFETY: as above
        unsafe { &*sp.get() }
            .rpc_server_
            .as_deref()
            .unwrap()
            .upgrade_weak_for_test();
    });
    EXPECT_TRUE!(caller.join().is_err());
});

// the normal path: clone and upgrade on the session thread do not assert; closing the session (fixture teardown) works
TEST_F!(
    SessionTest,
    bug80bOnSessionThreadPathDoesNotAssert,
    |this| {
        let sp = SessionPtr::new(this.session_);
        let (tx, rx) = mpsc::channel::<bool>();
        // SAFETY: session is live; the closure ends before the test does (recv below)
        unsafe {
            tr_session::run_in_session_thread(
                this.session_,
                move || {
                    // SAFETY: the session outlives this closure
                    let server = unsafe { &*sp.get() }.rpc_server_.as_deref().unwrap();
                    server.clone_weak_for_test();
                    let _ = tx.send(server.upgrade_weak_for_test());
                },
                (),
            )
        };
        EXPECT_TRUE!(rx.recv_timeout(Duration::from_secs(20)).unwrap());
    }
);
