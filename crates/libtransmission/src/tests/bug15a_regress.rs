// BUG-15a regression tests (not translated from upstream; no line format, no ledger row): SESSION-B3/B4, NW-B3, UB-web-002.
// The compile_fail doctest for a non-Send closure is on `tr_session_thread::queue` (session_thread.rs).
use super::test_fixtures::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::transmission::*;
use crate::*;
use std::sync::mpsc;
use std::time::Duration;

// Runs `f` on the session thread and waits for it; the caller must not be the session thread.
fn on_session(session: SessionPtr, f: impl FnOnce() + Send + 'static) {
    let (tx, rx) = mpsc::channel::<()>();
    // SAFETY: session is the live session of the fixture; the call blocks on rx below until the closure has run.
    unsafe {
        tr_session::run_in_session_thread(
            session.get(),
            move || {
                f();
                let _ = tx.send(());
            },
            (),
        )
    };
    rx.recv_timeout(Duration::from_secs(20))
        .expect("session thread did not run the closure");
}

// [SESSION-B4] A setter called from another thread must not write the settings on that thread: the session thread
// is held on a gate, so "not applied yet" is deterministic.
TEST_F!(
    SessionTest,
    bug15aSetterOffThreadIsAppliedOnSessionThread,
    |this| {
        let sp = SessionPtr::new(this.session_);
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        let before = unsafe { tr_sessionIsPexEnabled(this.session_) };
        EXPECT_TRUE!(before);

        let (gate_tx, gate_rx) = mpsc::channel::<()>();
        let (held_tx, held_rx) = mpsc::channel::<()>();
        // SAFETY: session is live; the closure blocks the session thread until the gate opens.
        unsafe {
            tr_session::run_in_session_thread(
                this.session_,
                move || {
                    let _ = held_tx.send(());
                    let _ = gate_rx.recv_timeout(Duration::from_secs(20));
                },
                (),
            )
        };
        held_rx
            .recv_timeout(Duration::from_secs(20))
            .expect("session thread did not reach the gate");

        let setter = std::thread::spawn(move || {
            // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
            unsafe { tr_sessionSetPexEnabled(sp.get(), false) }
        });
        setter.join().unwrap();

        // the session thread is still gated: the write must not have happened on the setter's thread
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        let early = unsafe { tr_sessionIsPexEnabled(this.session_) };
        gate_tx.send(()).unwrap();
        EXPECT_TRUE!(early);

        on_session(sp, || {});
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        EXPECT_FALSE!(unsafe { tr_sessionIsPexEnabled(this.session_) });
    }
);

// [SESSION-B4] An off-thread getter reads the settings under the session lock: while another thread holds the lock
// (as a writer does), the getter waits.
TEST_F!(SessionTest, bug15aGetterOffThreadTakesSessionLock, |this| {
    let sp = SessionPtr::new(this.session_);
    // SAFETY: session is live; the guard is dropped before the test ends.
    let lock = unsafe { tr_session::unique_lock(this.session_) };
    let (tx, rx) = mpsc::channel::<bool>();
    let getter = std::thread::spawn(move || {
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        let v = unsafe { tr_sessionIsPexEnabled(sp.get()) };
        let _ = tx.send(v);
    });
    let early = rx.recv_timeout(Duration::from_millis(300));
    drop(lock);
    EXPECT_TRUE!(early.is_err());
    EXPECT_TRUE!(rx.recv_timeout(Duration::from_secs(20)).unwrap());
    getter.join().unwrap();
});

// [SESSION-B4] polling stress: a getter thread polls while a toggler thread flips the setting; the end state is the last write.
TEST_F!(SessionTest, bug15aPollingGetterVersusToggler, |this| {
    let sp = SessionPtr::new(this.session_);
    let done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let done2 = done.clone();
    // the getter signals once its first poll is done; the toggler starts only after that, so the getter has
    // polled at least once whatever the scheduler does (BUG-15a stays covered: polling continues while it toggles)
    let (ready_tx, ready_rx) = mpsc::channel::<()>();
    let getter = std::thread::spawn(move || {
        let mut n = 0u64;
        while !done2.load(std::sync::atomic::Ordering::SeqCst) {
            // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
            let _ = unsafe { tr_sessionIsPexEnabled(sp.get()) };
            // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
            let _ = unsafe { tr_sessionGetPeerPort(sp.get() as *const tr_session) };
            n += 1;
            if n == 1 {
                let _ = ready_tx.send(());
            }
        }
        n
    });
    ready_rx.recv().unwrap();
    let toggler = std::thread::spawn(move || {
        for i in 0..2000 {
            // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
            unsafe { tr_sessionSetPexEnabled(sp.get(), i % 2 == 0) };
        }
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        unsafe { tr_sessionSetPexEnabled(sp.get(), false) };
    });
    toggler.join().unwrap();
    on_session(sp, || {});
    done.store(true, std::sync::atomic::Ordering::SeqCst);
    let polls = getter.join().unwrap();
    EXPECT_TRUE!(polls > 0);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    EXPECT_FALSE!(unsafe { tr_sessionIsPexEnabled(this.session_) });
});

// [SESSION-B4 rest] allowsUTP, useIncompleteDir and shouldPauseAddedTorrents read `settings_` under the session lock, and the
// incomplete-dir setter writes under it: while another thread holds the lock (as a session-thread writer does), each call waits.
fn blocks_while_locked(
    session: SessionPtr,
    call: impl FnOnce(SessionPtr) + Send + 'static,
) -> bool {
    // SAFETY: session is live; the guard is dropped before the helper returns.
    let lock = unsafe { tr_session::unique_lock(session.get()) };
    let (tx, rx) = mpsc::channel::<()>();
    let th = std::thread::spawn(move || {
        call(session);
        let _ = tx.send(());
    });
    let early = rx.recv_timeout(Duration::from_millis(300));
    drop(lock);
    let blocked = early.is_err();
    if blocked {
        rx.recv_timeout(Duration::from_secs(20))
            .expect("call did not finish after the unlock");
    }
    th.join().unwrap();
    blocked
}

// The calls go through one shared and one exclusive view of the fixture's live session (the C-API wrappers only call these methods).
fn session_ref<'a>(s: SessionPtr) -> &'a tr_session {
    // SAFETY: the fixture's session outlives the test body and every helper thread is joined before it ends.
    unsafe { &*s.get() }
}

fn session_mut<'a>(s: SessionPtr) -> &'a mut tr_session {
    // SAFETY: as `session_ref`; the setter under test takes the session lock, the only guard against other users.
    unsafe { &mut *s.get() }
}

TEST_F!(SessionTest, bug15aRestGettersTakeSessionLock, |this| {
    let sp = SessionPtr::new(this.session_);
    EXPECT_TRUE!(blocks_while_locked(sp, |s| {
        let _ = session_ref(s).allowsUTP();
    }));
    EXPECT_TRUE!(blocks_while_locked(sp, |s| {
        let _ = session_ref(s).useIncompleteDir();
    }));
    EXPECT_TRUE!(blocks_while_locked(sp, |s| {
        let _ = session_ref(s).shouldPauseAddedTorrents();
    }));
    // the setter writes `settings_` off the session thread: it must hold the lock too
    EXPECT_TRUE!(blocks_while_locked(sp, |s| {
        session_mut(s).useIncompleteDir__2(true);
    }));
});
