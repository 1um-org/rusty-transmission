// C30-TOR regression tests (not translated from upstream; no line format, no ledger row): BUG-12 (torrent misc:
// A03-B5..B9, A03-B12, X-DEBUG-ASSERTS) and BUG-10 rest (verify_state_ is written on the session thread).
use super::test_fixtures::*;
use crate::block_info::tr_block_info;
use crate::error::tr_error;
use crate::session::*;
use crate::shim::gtest::*;
use crate::torrent::script_helpers::buildTrackersString;
use crate::torrent::*;
use crate::torrent_ctor::*;
use crate::transmission::*;
use crate::*;
use std::os::raw::c_char;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::Arc;
use std::time::Duration;

// Runs `f` on the session thread and returns its result; the caller must not be the session thread.
fn on_session<T: Send + 'static>(
    session: *mut tr_session,
    f: impl FnOnce() -> T + Send + 'static,
) -> T {
    let (tx, rx) = mpsc::channel::<T>();
    // SAFETY: session is the live session of the fixture; the call blocks on rx below until the closure has run.
    unsafe {
        tr_session::run_in_session_thread(
            session,
            move || {
                let _ = tx.send(f());
            },
            (),
        )
    };
    rx.recv_timeout(Duration::from_secs(20))
        .expect("session thread did not run the closure")
}

// [A03-B5] A closure queued from a non-session thread must not dereference a torrent that was removed before it ran.
// The session thread is held on a gate; a rename is queued behind it from another thread; the gate closure then
// removes the torrent (inline on the session thread, so it is freed at once). The queued rename must be dropped:
// its callback is never called. (On the parent the closure uses the freed torrent: use-after-free.)
TEST_F!(
    SessionTest,
    c30Bug12QueuedRenameAfterRemoveIsDropped,
    |this| {
        let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        let session = this.session_;
        // SAFETY: tor is live until the gate closure removes it; it is only used on the session thread after that.
        let tor_s = unsafe { shim::AssertSend::new(tor) };
        let (gate_tx, gate_rx) = mpsc::channel::<()>();
        let (held_tx, held_rx) = mpsc::channel::<()>();
        // SAFETY: session is live; the closure blocks the session thread until the gate opens, then removes the torrent.
        unsafe {
            tr_session::run_in_session_thread(
                session,
                move || {
                    let tor = tor_s.into_inner();
                    let _ = held_tx.send(());
                    let _ = gate_rx.recv_timeout(Duration::from_secs(20));
                    tr_torrentRemove(torr_mut(tor), false, None, std::ptr::null_mut());
                },
                (),
            )
        };
        held_rx
            .recv_timeout(Duration::from_secs(20))
            .expect("session thread did not reach the gate");

        let calls = Arc::new(AtomicUsize::new(0));
        let calls2 = Arc::clone(&calls);
        // SAFETY: tor is still live here (the session thread is gated); tr_torrentRenamePath only queues from this thread.
        let tor_s2 = unsafe { shim::AssertSend::new(tor) };
        let worker = std::thread::spawn(move || {
            let tor = tor_s2.into_inner();
            let cb: tr_torrent_rename_done_func = Some(Box::new(move |_t, _o, _n, _e, _u| {
                calls2.fetch_add(1, Ordering::SeqCst);
            }));
            tr_torrentRenamePath(
                torr_mut(tor),
                b"files-filled-with-zeroes/512",
                b"renamed",

                cb,
                std::ptr::null_mut(),
            );
        });
        worker.join().unwrap();
        gate_tx.send(()).unwrap();
        // FIFO: this runs after the gate closure (the removal) and after the queued rename closure
        on_session(session, || ());
        EXPECT_EQ!(0usize, calls.load(Ordering::SeqCst));
    }
);

// [A03-B6] the verify-done debug line divides by (1 + duration); a clock step back of 1 s made that zero.
#[test]
fn c30Bug12VerifyRateSurvivesClockStepBack() {
    assert_eq!(1000, verify_bytes_per_second(1000, 0));
    assert_eq!(500, verify_bytes_per_second(1000, 1));
    // negative durations count as 0 s
    assert_eq!(1000, verify_bytes_per_second(1000, -1));
    assert_eq!(1000, verify_bytes_per_second(1000, -5));
}

// [A03-B7] TR_TORRENT_TRACKERS has no trailing comma.
TEST_F!(
    SessionTest,
    c30Bug12TrackersStringHasNoTrailingComma,
    |this| {
        let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        EXPECT_EQ!(1usize, tr_torrentTrackerCount(torr(tor)));
        let s = buildTrackersString(torr(tor));
        EXPECT_FALSE!(s.ends_with(b","));
        EXPECT_EQ!(b"www.example.com:80".to_vec(), s);
    }
);

// [A03-B8] idle-seeding-limit and peer-limit-per-torrent above 65535 are clamped, not wrapped (70000 became 4464).
TEST_F!(SessionTest, c30Bug12LimitsAboveU16AreClamped, |this| {
    let session = this.session_;
    // SAFETY: session is the live session of the fixture; the settings are only read by the torrent constructors below.
    unsafe {
        (*session).settings_.idle_seeding_limit_minutes = 70000;
        (*session).settings_.peer_limit_per_torrent = 70000;
    }
    let ctor: *mut tr_ctor = tr_ctorNew(session);
    let mut limit: u16 = 0;
    // SAFETY: ctor was just returned by tr_ctorNew and is freed below.
    let ctor_ref = unsafe { &*ctor };
    EXPECT_TRUE!(tr_ctorGetPeerLimit(ctor_ref, TR_FALLBACK, Some(&mut limit)));
    tr_ctorFree(ctor);
    EXPECT_EQ!(u16::MAX, limit);
    let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    // SAFETY: tor is live (owned by the session).
    EXPECT_EQ!(u16::MAX, unsafe { (*tor).idle_limit_minutes() });
});

// Bin widths for `bins` bins over `blocks` blocks, as the exact-bin rule gives them.
fn c30_bins(blocks: usize, n: usize, set: &[usize]) -> Vec<f32> {
    let block_size = tr_block_info::BlockSize as u64;
    let block_info = tr_block_info::new__2(block_size * blocks as u64, (block_size * 2) as u32);
    let comp = crate::completion::tr_completion::new(&block_info);
    for &b in set {
        comp.add_block(b as tr_block_index_t);
    }
    let mut bins = vec![-1.0f32; n];
    comp.amount_done(&mut bins);
    bins
}

// [A03-B9] the bins cover every block: 10 blocks in 3 bins are 3 + 3 + 4 (the parent dropped the remainder block).
#[test]
fn c30Bug12AmountDoneBinsCoverAllBlocks() {
    // only the last block: exact bins give the third bin 1 block out of 4
    let bins = c30_bins(10, 3, &[9]);
    assert_eq!(bins, vec![0.0, 0.0, 0.25]);
    let widths = [3.0f32, 3.0, 4.0];
    let sum: f32 = bins.iter().zip(widths).map(|(b, w)| b * w).sum();
    assert_eq!(sum, 1.0);
    // more bins than blocks: no NaN, every value in [0, 1]
    let bins = c30_bins(4, 9, &[1]);
    assert!(
        bins.iter().all(|b| !b.is_nan() && (0.0..=1.0).contains(b)),
        "{bins:?}"
    );
    assert_eq!(bins.iter().filter(|&&b| b == 1.0).count(), 2); // bins 3 (empty, starts at block 1) and 4 (block 1) of 9 bins over 4 blocks
}

// [A03-B9] a negative n_tabs (C int) wrapped to a huge usize and the loop wrote far past the buffer.
TEST_F!(
    SessionTest,
    c30Bug12AmountFinishedNegativeTabsWritesNothing,
    |this| {
        let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        let mut buf = [7.0f32; 4];
        // BUG-13: the bin count is the slice length, so a negative count cannot be passed any more; the empty slice is the remaining no-write case.
        tr_torrentAmountFinished(torr(tor), &mut buf[..0]);
        tr_torrentAmountFinished(torr(tor), &mut buf[..0]);
        EXPECT_EQ!([7.0f32; 4], buf);
        tr_torrentAmountFinished(torr(tor), &mut buf[..4]);

        EXPECT_EQ!([1.0f32; 4], buf);
    }
);

// [A03-B12] create_empty_files logs a warning when it cannot create the zero-byte file (here "sub" is a regular file).
const C30_ZERO_FILE_TORRENT: &[u8] = b"d4:infod5:filesld6:lengthi0e4:pathl3:sub5:z.dateed6:lengthi16384e4:pathl1:aeee4:name4:tdir12:piece lengthi16384e6:pieces20:xxxxxxxxxxxxxxxxxxxxee";
TEST_F!(SessionTest, c30Bug12CreateEmptyFilesLogsFailure, |this| {
    use crate::log::{
        tr_logFreeQueue, tr_logGetLevel, tr_logGetQueue, tr_logSetLevel, tr_logSetQueueEnabled,
    };
    let session = this.session_;
    let ctor: *mut tr_ctor = tr_ctorNew(session);
    // SAFETY: ctor was just returned by tr_ctorNew and is freed below.
    let uv = unsafe { &mut *ctor };
    let mut error = tr_error::new();
    EXPECT_TRUE!(tr_ctorSetMetainfo(
        uv,
        C30_ZERO_FILE_TORRENT.as_ptr() as *const c_char,
        C30_ZERO_FILE_TORRENT.len(),
        Some(&mut error)
    ));
    // SAFETY: ctor is live until tr_ctorFree below.
    tr_ctorSetPaused(unsafe { &mut *ctor }, TR_FORCE, true);
    let dl = cs(tr_sessionGetDownloadDir(session)).to_bytes().to_vec();
    let dl = std::path::PathBuf::from(
        <std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(&dl),
    );
    std::fs::create_dir_all(dl.join("tdir")).unwrap();
    std::fs::write(dl.join("tdir/sub"), b"not a directory").unwrap();
    // SAFETY: ctor is live until tr_ctorFree below.
    let tor: *mut tr_torrent = tr_torrentNew(Some(unsafe { &mut *ctor }), None);
    tr_ctorFree(ctor);
    EXPECT_NE!(std::ptr::null_mut::<tr_torrent>(), tor);

    let _g = crate::shim::gtest::global_state_lock(); // [BUG-69] log level/queue are process-global
    let old_level = tr_logGetLevel();
    tr_logSetLevel(crate::log::TR_LOG_WARN);
    tr_logSetQueueEnabled(true);
    // SAFETY: tor is live (owned by the session) and is only used on the session thread here.
    let tor_s = unsafe { shim::AssertSend::new(tor) };
    on_session(session, move || {
        let tor = tor_s.into_inner();
        // SAFETY: tor is live and this runs on the session thread.
        unsafe { (*tor).create_empty_files() };
    });
    let mut found = false;
    let q = tr_logGetQueue();
    let mut p = q;
    while !p.is_null() {
        // SAFETY: p walks the list returned by tr_logGetQueue, freed only after the loop.
        let m = unsafe { &*p };
        if String::from_utf8_lossy(&m.message).contains("z.dat") {
            found = true;
        }
        p = m.next;
    }
    tr_logFreeQueue(q);
    tr_logSetQueueEnabled(false);
    tr_logSetLevel(old_level);
    EXPECT_TRUE!(found);
});

// [X-DEBUG-ASSERTS] an invalid idle or ratio mode is rejected (mode unchanged); in a debug build it used to abort.
TEST_F!(
    SessionTest,
    c30Bug12InvalidModesAreRejectedWithoutAbort,
    |this| {
        let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        // SAFETY: tor is live (owned by the session); nothing else runs on it during this test body.
        let t = unsafe { &mut *tor };
        let (idle, ratio) = (t.idle_limit_mode(), t.seed_ratio_mode());
        t.set_idle_limit_mode(tr_idlelimit(99));
        t.set_seed_ratio_mode(tr_ratiolimit(99));
        EXPECT_EQ!(idle, t.idle_limit_mode());
        EXPECT_EQ!(ratio, t.seed_ratio_mode());
    }
);

// [BUG-10 rest] on_verify_started and on_verify_done run on the verify worker thread. verify_state_ is written by the
// session thread: the session thread is held on a gate, so "not applied yet" is deterministic. The state, set by the
// worker's calls in order (started, piece checked, done), must end up None with verify_progress_ 0 (an out-of-order
// done would leave the progress set by the piece).
TEST_F!(
    SessionTest,
    c30Bug10VerifyStateIsWrittenOnSessionThread,
    |this| {
        let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        let session = this.session_;
        // SAFETY: tor is live (owned by the session) and is only read on the session thread, or while that thread is gated.
        let tor_s = unsafe { shim::AssertSend::new(tor) };
        let state = move || {
            // SAFETY: tor is live (owned by the session).
            let t = unsafe { shim::AssertSend::new(tor) };
            on_session(session, move || {
                let tor = t.into_inner();
                // SAFETY: tor is live; this runs on the session thread, the only writer.
                unsafe { ((*tor).verify_state_, (*tor).verify_progress_) }
            })
        };
        EXPECT_TRUE!(state().0 == tr_torrent__VerifyState::None);

        let gate = |work: Box<dyn FnOnce() + Send>| -> (tr_torrent__VerifyState, f32) {
            let (gate_tx, gate_rx) = mpsc::channel::<()>();
            let (held_tx, held_rx) = mpsc::channel::<()>();
            // SAFETY: session is live; the closure blocks the session thread until the gate opens.
            unsafe {
                tr_session::run_in_session_thread(
                    session,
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
            std::thread::spawn(work).join().unwrap();
            // session thread still gated: nothing may have been written by the worker thread
            // SAFETY: tor is live; the only thread that could write to it is gated.
            let seen = unsafe { ((*tor).verify_state_, (*tor).verify_progress_) };
            gate_tx.send(()).unwrap();
            seen
        };

        // started, from the worker
        let t1 = tor_s;
        let seen = gate(Box::new(move || {
            let mut m = tr_torrent__VerifyMediator::new(t1.into_inner());
            m.on_verify_started();
        }));
        EXPECT_TRUE!(seen.0 == tr_torrent__VerifyState::None);
        EXPECT_TRUE!(state().0 == tr_torrent__VerifyState::Active);

        // piece checked then done (aborted), from the worker, in order
        // SAFETY: tor is live (owned by the session).
        let t2 = unsafe { shim::AssertSend::new(tor) };
        let seen = gate(Box::new(move || {
            let mut m = tr_torrent__VerifyMediator::new(t2.into_inner());
            m.on_verify_started();
            m.on_piece_checked(0, true);
            m.on_verify_done(true);
        }));
        // the state was Active before this gate and is still Active while the worker's writes are queued
        EXPECT_TRUE!(seen.0 == tr_torrent__VerifyState::Active);
        let (st, progress) = state();
        EXPECT_TRUE!(st == tr_torrent__VerifyState::None);
        EXPECT_EQ!(0.0f32, progress);
    }
);
