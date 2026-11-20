// BUG-86 (A85, D-19027) regression tests. Not translated from upstream; no line format, no ledger row.
// A client callback that the session runs synchronously on the session thread (ratio-limit, idle-limit, completeness) may call
// tr_torrentRemove, which frees the torrent at once (upstream torrent.cc:488, :1857ff then read the freed torrent). The port
// re-resolves the torrent by id after the callback and returns when it is gone. Without the fix each test reads freed memory:
// run them with `scripts/asan.sh test tests::bug86_regress` in the Linux container (heap-use-after-free on the base).
// Never run them on the base on the macOS host (D-19004: a crash opens a report on the user's screen).
use super::test_fixtures::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::torrent::*;
use crate::transmission::*;
use crate::*;
use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

pub type Bug86Test = SessionTest;

// Runs `f` on the session thread and returns its result; the caller must not be the session thread.
fn on_session<T: Send + 'static>(session: usize, f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = mpsc::channel::<T>();
    // SAFETY: session is the live session of the fixture; the call blocks on rx below until the closure has run.
    unsafe {
        tr_session::run_in_session_thread(
            session as *mut tr_session,
            move || {
                let _ = tx.send(f());
            },
            (),
        )
    };
    rx.recv_timeout(Duration::from_secs(20))
        .expect("session thread did not run the closure")
}

fn sess_mut<'a>(session: usize) -> &'a mut tr_session {
    // SAFETY: session is the live fixture session; used on its thread inside one call, no other reference is live meanwhile.
    unsafe { &mut *(session as *mut tr_session) }
}

fn poll(mut f: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if f() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    f()
}

fn is_gone(this: &Bug86Test, id: tr_torrent_id_t) -> bool {
    tr_torrentFindFromId(session_ref(this.session_), id).is_none()
}

// A complete, started torrent (paused fixture torrent, then started and seen running).
fn started_seed(this: &mut Bug86Test) -> *mut tr_torrent {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    assert!(!tor.is_null(), "fixture torrent not created");
    tr_torrentStart(torr_mut(tor));
    let session = this.session_ as usize;
    let addr = tor as usize;
    assert!(
        poll(|| on_session(session, move || torr(addr as *mut tr_torrent).is_running())),
        "torrent did not start"
    );
    assert!(torr(tor).is_done(), "fixture torrent is not complete");
    tor
}

static RATIO_HITS: AtomicUsize = AtomicUsize::new(0);
static IDLE_HITS: AtomicUsize = AtomicUsize::new(0);
static COMPLETENESS_HITS: AtomicUsize = AtomicUsize::new(0);

fn remove_now(tor: *mut tr_torrent) {
    // tr_torrentRemove runs synchronously on the session thread and frees the torrent before it returns
    tr_torrentRemove(torr_mut(tor), false, None, std::ptr::null_mut());
}

fn on_ratio_hit(_s: *mut tr_session, tor: *mut tr_torrent, _ud: *mut c_void) {
    RATIO_HITS.fetch_add(1, Ordering::SeqCst);
    remove_now(tor);
}

fn on_idle_hit(_s: *mut tr_session, tor: *mut tr_torrent, _ud: *mut c_void) {
    IDLE_HITS.fetch_add(1, Ordering::SeqCst);
    remove_now(tor);
}

fn on_completeness(
    tor: *mut tr_torrent,
    _c: tr_completeness,
    _was_running: bool,
    _ud: *mut c_void,
) {
    COMPLETENESS_HITS.fetch_add(1, Ordering::SeqCst);
    remove_now(tor);
}

// stop_if_seed_limit_reached (torrent.cc:488): the ratio-limit callback removes the torrent; the caller must not read it.
TEST_F!(Bug86Test, bug86_ratio_callback_removes_torrent, |this| {
    let tor = started_seed(this);
    let id = tr_torrentId(torr(tor));
    let (session, addr) = (this.session_ as usize, tor as usize);
    RATIO_HITS.store(0, Ordering::SeqCst);
    on_session(session, move || {
        let tor = addr as *mut tr_torrent;
        tr_sessionSetRatioLimitHitCallback(
            sess_mut(session),
            Some(on_ratio_hit),
            std::ptr::null_mut(),
        );
        tr_torrentSetRatioMode(torr_mut(tor), TR_RATIOLIMIT_SINGLE);
        tr_torrentSetRatioLimit(torr_mut(tor), 0.0);
        // SAFETY: session thread; tor is the live started torrent. The callback frees it before the call returns.
        unsafe { tr_torrent::stop_if_seed_limit_reached(tor) };
        tr_sessionSetRatioLimitHitCallback(sess_mut(session), None, std::ptr::null_mut());
    });
    EXPECT_EQ!(1usize, RATIO_HITS.load(Ordering::SeqCst));
    EXPECT_TRUE!(poll(|| is_gone(this, id)));
});

// The same through the idle limit (torrent.cc:497 and on).
TEST_F!(Bug86Test, bug86_idle_callback_removes_torrent, |this| {
    let tor = started_seed(this);
    let id = tr_torrentId(torr(tor));
    let (session, addr) = (this.session_ as usize, tor as usize);
    IDLE_HITS.store(0, Ordering::SeqCst);
    on_session(session, move || {
        let tor = addr as *mut tr_torrent;
        tr_sessionSetIdleLimitHitCallback(
            sess_mut(session),
            Some(on_idle_hit),
            std::ptr::null_mut(),
        );
        tr_torrentSetIdleMode(torr_mut(tor), TR_IDLELIMIT_SINGLE);
        tr_torrentSetIdleLimit(torr_mut(tor), 1);
        // the torrent has been idle for far longer than the one-minute limit (the limit cannot be 0 minutes)
        torr_mut(tor).date_started_ = 1;
        torr_mut(tor).date_active_ = 1;
        // SAFETY: session thread; tor is the live started torrent. The callback frees it before the call returns.
        unsafe { tr_torrent::stop_if_seed_limit_reached(tor) };
        tr_sessionSetIdleLimitHitCallback(sess_mut(session), None, std::ptr::null_mut());
    });
    EXPECT_EQ!(1usize, IDLE_HITS.load(Ordering::SeqCst));
    EXPECT_TRUE!(poll(|| is_gone(this, id)));
});

// recheck_completeness_queued (torrent.cc:1857ff): a partial torrent whose missing file is set unwanted becomes a partial
// seed; the completeness callback removes the torrent, and neither the tail of the recheck nor the callers read it.
TEST_F!(
    Bug86Test,
    bug86_completeness_callback_removes_torrent,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Partial);
        ASSERT_NE!(std::ptr::null_mut(), tor);
        EXPECT_FALSE!(torr(tor).is_done());
        let id = tr_torrentId(torr(tor));
        let (session, addr) = (this.session_ as usize, tor as usize);
        COMPLETENESS_HITS.store(0, Ordering::SeqCst);
        on_session(session, move || {
            let tor = addr as *mut tr_torrent;
            tr_sessionSetCompletenessCallback(
                sess_mut(session),
                Some(on_completeness),
                std::ptr::null_mut(),
            );
            // file 0 holds the corrupted piece: not wanting it completes the wanted set
            tr_torrentSetFileDLs(torr_mut(tor), &[0], false);
            tr_sessionSetCompletenessCallback(sess_mut(session), None, std::ptr::null_mut());
        });
        EXPECT_EQ!(1usize, COMPLETENESS_HITS.load(Ordering::SeqCst));
        EXPECT_TRUE!(poll(|| is_gone(this, id)));
    }
);
