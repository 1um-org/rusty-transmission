// TB17 regression tests (not translated from upstream; no line format, no ledger row): BUG-10 (verify-thread bookkeeping
// belongs to the session thread) and BUG-64 (torrent left stopped after a verify issued right after completion).
use crate::*;
use super::test_fixtures::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::torrent::*;
use crate::transmission::*;

// Runs `f` on the session thread and returns its result; the caller must not be the session thread.
fn on_session<T: Send + 'static>(session: *mut tr_session, f: impl FnOnce() -> T + 'static) -> T {
    let (tx, rx) = std::sync::mpsc::channel::<T>();
    // SAFETY: session is the live session of the fixture; the call blocks on rx below until the closure has run.
    unsafe {
        tr_session::run_in_session_thread(session, move || {
            let _ = tx.send(f());
        }, ())
    };
    rx.recv_timeout(std::time::Duration::from_secs(20)).expect("session thread did not run the closure")
}

// [BUG-10] on_piece_checked runs on the verify worker thread. It must not touch the torrent there: the bookkeeping is
// applied by the session thread. The session thread is held on a gate, so "not applied yet" is deterministic.
TEST_F!(SessionTest, tb17Bug10PieceCheckedIsAppliedOnSessionThread, |this| {
    let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    let session = this.session_;
    let tor_s = shim::AssertSend(tor);
    // SAFETY: tor is live (owned by the session).
    EXPECT_TRUE!(unsafe { (*tor).has_piece(0) });

    let (gate_tx, gate_rx) = std::sync::mpsc::channel::<()>();
    let (held_tx, held_rx) = std::sync::mpsc::channel::<()>();
    // SAFETY: session is live; the closure blocks the session thread until the gate opens.
    unsafe {
        tr_session::run_in_session_thread(session, move || {
            let _ = held_tx.send(());
            let _ = gate_rx.recv_timeout(std::time::Duration::from_secs(20));
        }, ())
    };
    held_rx.recv_timeout(std::time::Duration::from_secs(20)).expect("session thread did not reach the gate");

    // the verify worker's call, from another thread, with a failed piece
    let worker = std::thread::spawn(move || {
        let tor = tor_s;
        let mut m = tr_torrent__VerifyMediator::new(tor.0);
        m.on_piece_checked(0, false);
    });
    worker.join().unwrap();

    // session thread still gated: nothing may have been applied by the worker thread
    // SAFETY: tor is live; the only thread that could write to it is gated.
    let applied_early = unsafe { !(*tor).has_piece(0) };
    gate_tx.send(()).unwrap();
    EXPECT_FALSE!(applied_early);

    // after the gate opens the session thread applies it (a closure queued later runs after it: the queue is FIFO)
    let tor_s2 = shim::AssertSend(tor);
    let applied_late = on_session(session, move || { let tor = tor_s2; unsafe { !(*tor.0).has_piece(0) } });
    EXPECT_TRUE!(applied_late);
});

// [BUG-10] stress: recheck while another thread polls tr_torrentStat
TEST_F!(SessionTest, tb17Bug10RecheckWhileStatIsPolled, |this| {
    let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop2 = std::sync::Arc::clone(&stop);
    let tor_s = shim::AssertSend(tor);
    let poller = std::thread::spawn(move || {
        let tor = tor_s;
        let mut n = 0u64;
        while !stop2.load(std::sync::atomic::Ordering::SeqCst) {
            let st = tr_torrentStat(tor.0);
            assert!(!st.is_null());
            n += 1;
        }
        n
    });
    for _ in 0..5 {
        this.blockingTorrentVerify(tor);
    }
    stop.store(true, std::sync::atomic::Ordering::SeqCst);
    let polled = poller.join().unwrap();
    EXPECT_GT!(polled, 0u64);
    // SAFETY: tor is live.
    EXPECT_TRUE!(unsafe { (*tor).has_piece(0) });
});

// [BUG-64] a running torrent is verified; while the verify is pending the torrent completes and is moved out of the
// incomplete dir (recheck_completeness -> set_location), which aborts the verify. The torrent must end up running again.
TEST_F!(SessionTest, tb17Bug64VerifyAbortedByMoveRestartsTorrent, |this| {
    let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    let session = this.session_;
    let addr = tor as usize;
    let newdir = {
        let mut d = this.base.sandboxDir();
        d.extend_from_slice(b"/moved-by-completion");
        d
    };
    std::fs::create_dir_all(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(&newdir)).unwrap();
    tr_torrentStart(tor);
    let running = move || on_session(session, move || unsafe { (*(addr as *mut tr_torrent)).is_running() });
    EXPECT_TRUE!(waitFor(&mut || running(), shim::milliseconds::from(shim::seconds(5))));

    // one session-thread step: verify (stops the running torrent, queues the verify; the first piece sleeps 100 ms) and,
    // before it can finish, the move of the completed torrent
    on_session(session, move || unsafe {
        let tor = addr as *mut tr_torrent;
        tr_torrentVerify(tor);
        (*tor).set_location_in_session_thread(&newdir, true, std::ptr::null_mut());
    });

    EXPECT_TRUE!(waitFor(&mut || running(), shim::milliseconds::from(shim::seconds(10))));
});
