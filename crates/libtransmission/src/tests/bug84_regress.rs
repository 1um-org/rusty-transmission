// BUG-84 regression test (not translated from upstream; no line format, no ledger row): the destructor of the session
// thread held is_looping_mutex_ across the second loopexit and the join, while the session thread's final toggle_looping
// needs that mutex. Once the 5 s wait deadline passed with the loop still busy, the destructor never returned.
use crate::session_thread::*;
use crate::shim::gtest::*;
use std::sync::mpsc;
use std::time::Duration;

#[test]
fn SessionThreadTest_bug84DropDoesNotDeadlockPastDeadline() {
    let mut st = <dyn tr_session_thread>::create().unwrap();
    let (started_tx, started_rx) = mpsc::channel::<()>();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let (done_tx, done_rx) = mpsc::channel::<()>();
    let (entering_tx, entering_rx) = mpsc::channel::<()>();

    // A callback that occupies the session thread until the test releases it, so the shutdown loop is busy past the deadline.
    st.queue(Box::new(move || {
        let _ = started_tx.send(());
        let _ = release_rx.recv_timeout(Duration::from_secs(30));
    }));
    assert!(started_rx.recv_timeout(Duration::from_secs(10)).is_ok());

    // SAFETY: the object is moved whole into the helper thread and is only dropped there.
    let st = unsafe { crate::shim::AssertSend::new(st) };
    // The helper thread is left detached: when the bug is present it never finishes.
    let _helper = std::thread::spawn(move || {
        let _ = entering_tx.send(());
        drop(st.into_inner());
        let _ = done_tx.send(());
    });

    // Wait until the helper is about to drop, so the 6 s sleep cannot start before the destructor runs.
    assert!(
        entering_rx.recv_timeout(Duration::from_secs(10)).is_ok(),
        "BUG-84: helper thread never reached drop"
    );
    // Let the 5 s deadline of the destructor pass, then release the callback.
    std::thread::sleep(Duration::from_secs(6));
    let _ = release_tx.send(());

    assert!(
        done_rx.recv_timeout(Duration::from_secs(10)).is_ok(),
        "BUG-84: dropping the session thread deadlocked after the wait deadline passed"
    );
}
