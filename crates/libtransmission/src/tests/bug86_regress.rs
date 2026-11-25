// BUG-86 (A85, D-19027) regression tests. Not translated from upstream; no line format, no ledger row.
// A client callback that the session runs synchronously on the session thread (ratio-limit, idle-limit, completeness) may call
// tr_torrentRemove, which frees the torrent at once (upstream torrent.cc:488, :1857ff then read the freed torrent). The port
// re-resolves the torrent by id after the callback and returns when it is gone. Without the fix each test reads freed memory:
// run them with `scripts/asan.sh test tests::bug86_regress` in the Linux container (heap-use-after-free on the base).
// Never run them on the base on the macOS host (D-19004: a crash opens a report on the user's screen).
use super::test_fixtures::*;
use crate::error::tr_error;
use crate::peer_mgr::*;
use crate::rpcimpl::tr_rpc_request_exec__2;
use crate::session::*;
use crate::shim::gtest::*;
use crate::torrent::*;
use crate::torrent_metainfo::tr_torrent_metainfo;
use crate::transmission::*;
use crate::variant::*;
use crate::*;
use std::ffi::c_void;
use std::os::raw::c_char;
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

/// Test-only helper.
///
/// # Safety
/// `session` is the address of the live fixture session, the call runs on the session thread, and no other reference to the
/// session is live while the returned borrow is used (one call-scoped use per statement).
// SAFETY: the caller upholds the `# Safety` contract above
unsafe fn sess_mut<'a>(session: usize) -> &'a mut tr_session {
    // SAFETY: the function's contract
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
    // SAFETY: tor is the live fixture torrent with no reference to it live (the fn's contract)
    unsafe { tr_torrentStart(tor) };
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
// One static counter per completeness-callback test (each used by that test only): a static never dangles if on_session times out.
static COMPLETENESS_HITS_CB: AtomicUsize = AtomicUsize::new(0);
static COMPLETENESS_HITS_DIR: AtomicUsize = AtomicUsize::new(0);
static COMPLETENESS_HITS_IDLE: AtomicUsize = AtomicUsize::new(0);
static SET_HITS_ONE: AtomicUsize = AtomicUsize::new(0);
static SET_HITS_DUP: AtomicUsize = AtomicUsize::new(0);

fn remove_now(tor: *mut tr_torrent) {
    // tr_torrentRemove runs synchronously on the session thread and frees the torrent before it returns
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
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
    ud: *mut c_void,
) {
    // SAFETY: ud is the address of a 'static AtomicUsize owned by one test
    unsafe { &*(ud as *const AtomicUsize) }.fetch_add(1, Ordering::SeqCst);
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
        // SAFETY: session thread; the live fixture session, call-scoped borrow (sess_mut contract)
        let sess = unsafe { sess_mut(session) };
        tr_sessionSetRatioLimitHitCallback(sess, Some(on_ratio_hit), std::ptr::null_mut());
        tr_torrentSetRatioMode(torr_mut(tor), TR_RATIOLIMIT_SINGLE);
        tr_torrentSetRatioLimit(torr_mut(tor), 0.0);
        // SAFETY: session thread; tor is the live started torrent. The callback frees it before the call returns.
        unsafe { tr_torrent::stop_if_seed_limit_reached(tor) };
        // SAFETY: as above
        let sess = unsafe { sess_mut(session) };
        tr_sessionSetRatioLimitHitCallback(sess, None, std::ptr::null_mut());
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
        // SAFETY: session thread; the live fixture session, call-scoped borrow (sess_mut contract)
        let sess = unsafe { sess_mut(session) };
        tr_sessionSetIdleLimitHitCallback(sess, Some(on_idle_hit), std::ptr::null_mut());
        tr_torrentSetIdleMode(torr_mut(tor), TR_IDLELIMIT_SINGLE);
        tr_torrentSetIdleLimit(torr_mut(tor), 1);
        // the torrent has been idle for far longer than the one-minute limit (the limit cannot be 0 minutes)
        torr_mut(tor).date_started_ = 1;
        torr_mut(tor).date_active_ = 1;
        // SAFETY: session thread; tor is the live started torrent. The callback frees it before the call returns.
        unsafe { tr_torrent::stop_if_seed_limit_reached(tor) };
        // SAFETY: as above
        let sess = unsafe { sess_mut(session) };
        tr_sessionSetIdleLimitHitCallback(sess, None, std::ptr::null_mut());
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
        COMPLETENESS_HITS_CB.store(0, Ordering::SeqCst);
        let hits_ud = &COMPLETENESS_HITS_CB as *const AtomicUsize as usize;
        on_session(session, move || {
            let tor = addr as *mut tr_torrent;
            // SAFETY: session thread; the live fixture session, call-scoped borrow (sess_mut contract)
            let sess = unsafe { sess_mut(session) };
            tr_sessionSetCompletenessCallback(sess, Some(on_completeness), hits_ud as *mut c_void);
            // file 0 holds the corrupted piece: not wanting it completes the wanted set
            // SAFETY: tor is the live fixture torrent, no reference to it is live; the call frees it and nothing reads it after
            unsafe { tr_torrentSetFileDLs(tor, &[0], false) };
            // SAFETY: as above
            let sess = unsafe { sess_mut(session) };
            tr_sessionSetCompletenessCallback(sess, None, std::ptr::null_mut());
        });
        EXPECT_EQ!(1usize, COMPLETENESS_HITS_CB.load(Ordering::SeqCst));
        EXPECT_TRUE!(poll(|| is_gone(this, id)));
    }
);

// tr_torrentSetDownloadDir -> set_download_dir -> recheck_completeness (torrent.cc set_download_dir, on_metainfo_completed): the
// data is complete on disk and every file is older than the torrent, so the new-torrent path takes `set_has_all` +
// `recheck_completeness`; the completeness callback removes the torrent, and the caller must neither write `date_done_` nor
// read anything else of it (used to be a heap-use-after-free).
TEST_F!(
    Bug86Test,
    bug86_set_download_dir_completeness_callback_removes_torrent,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        ASSERT_NE!(std::ptr::null_mut(), tor);
        let id = tr_torrentId(torr(tor));
        // move the data to a new directory and make every file older than the torrent (is_new_torrent_a_seed)
        let old_dir = std::path::PathBuf::from(
            String::from_utf8_lossy(torr(tor).download_dir().sv()).to_string(),
        );
        let new_dir =
            std::path::PathBuf::from(String::from_utf8_lossy(&this.base.sandboxDir()).to_string())
                .join("bug86-dl2");
        std::fs::create_dir_all(&new_dir).unwrap();
        std::fs::rename(
            old_dir.join("files-filled-with-zeroes"),
            new_dir.join("files-filled-with-zeroes"),
        )
        .unwrap();
        let past = std::time::SystemTime::now() - Duration::from_secs(7200);
        for f in ["1048576", "4096", "512"] {
            let file = std::fs::OpenOptions::new()
                .write(true)
                .open(new_dir.join("files-filled-with-zeroes").join(f))
                .unwrap();
            file.set_modified(past).unwrap();
        }
        let new_dir_c = std::ffi::CString::new(new_dir.to_string_lossy().as_bytes()).unwrap();
        let (session, addr) = (this.session_ as usize, tor as usize);
        COMPLETENESS_HITS_DIR.store(0, Ordering::SeqCst);
        let hits_ud = &COMPLETENESS_HITS_DIR as *const AtomicUsize as usize;
        on_session(session, move || {
            let tor = addr as *mut tr_torrent;
            // the recheck must see a change of completeness
            torr_mut(tor).completeness_ = TR_LEECH;
            // SAFETY: session thread; the live fixture session, call-scoped borrow (sess_mut contract)
            let sess = unsafe { sess_mut(session) };
            tr_sessionSetCompletenessCallback(sess, Some(on_completeness), hits_ud as *mut c_void);
            // The public API takes the raw torrent; the callback frees the torrent inside the call and nothing reads it afterwards.
            // SAFETY: tor is the live fixture torrent, on the session thread, with no reference to it live (the fn's contract)
            unsafe { tr_torrentSetDownloadDir(tor, Some(new_dir_c.as_c_str())) };
            // SAFETY: as above
            let sess = unsafe { sess_mut(session) };
            tr_sessionSetCompletenessCallback(sess, None, std::ptr::null_mut());
        });
        EXPECT_EQ!(1usize, COMPLETENESS_HITS_DIR.load(Ordering::SeqCst));
        EXPECT_TRUE!(poll(|| is_gone(this, id)));
    }
);

// The idle pulse (peer_mgr bandwidth_pulse -> do_idle_work_queued): `needs_completeness_check_` is set and the completeness
// differs; the callback removes the torrent; neither do_idle_work_queued (is_stopping_) nor the pulse (emit) may read it.
TEST_F!(
    Bug86Test,
    bug86_idle_pulse_completeness_callback_removes_torrent,
    |this| {
        let tor = started_seed(this);
        let id = tr_torrentId(torr(tor));
        let (session, addr) = (this.session_ as usize, tor as usize);
        COMPLETENESS_HITS_IDLE.store(0, Ordering::SeqCst);
        let hits_ud = &COMPLETENESS_HITS_IDLE as *const AtomicUsize as usize;
        on_session(session, move || {
            let tor = addr as *mut tr_torrent;
            torr_mut(tor).completeness_ = TR_LEECH;
            torr_mut(tor).needs_completeness_check_ = true;
            // SAFETY: session thread; the live fixture session, call-scoped borrow (sess_mut contract)
            let sess = unsafe { sess_mut(session) };
            tr_sessionSetCompletenessCallback(sess, Some(on_completeness), hits_ud as *mut c_void);
            // SAFETY: session thread; the manager is the live manager of the fixture session and no reference to it is held
            unsafe { tr_peerMgr::bandwidth_pulse((*(session as *mut tr_session)).peer_mgr_.ptr_) };
            // SAFETY: as above
            let sess = unsafe { sess_mut(session) };
            tr_sessionSetCompletenessCallback(sess, None, std::ptr::null_mut());
        });
        EXPECT_EQ!(1usize, COMPLETENESS_HITS_IDLE.load(Ordering::SeqCst));
        EXPECT_TRUE!(poll(|| is_gone(this, id)));
    }
);

static MAGNET_HITS: AtomicUsize = AtomicUsize::new(0);
static NEW_HITS: AtomicUsize = AtomicUsize::new(0);

// Own counters: the tests run in parallel and the shared COMPLETENESS_HITS would be reset by another test.
fn on_completeness_magnet(
    tor: *mut tr_torrent,
    _c: tr_completeness,
    _was_running: bool,
    _ud: *mut c_void,
) {
    MAGNET_HITS.fetch_add(1, Ordering::SeqCst);
    remove_now(tor);
}

fn on_completeness_new(
    tor: *mut tr_torrent,
    _c: tr_completeness,
    _was_running: bool,
    _ud: *mut c_void,
) {
    NEW_HITS.fetch_add(1, Ordering::SeqCst);
    remove_now(tor);
}

// Fixture for the two tests below: a complete zero torrent whose data is aged (every file older than a torrent added now, so
// `is_new_torrent_a_seed` holds), then removed with its data kept. Returns the .torrent bytes (the test adds the torrent again).
fn aged_data_and_metainfo(this: &mut Bug86Test) -> Vec<u8> {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    assert!(!tor.is_null(), "fixture torrent not created");
    let id = tr_torrentId(torr(tor));
    let dir = std::path::PathBuf::from(
        String::from_utf8_lossy(torr(tor).download_dir().sv()).to_string(),
    );
    let past = std::time::SystemTime::now() - Duration::from_secs(7200);
    for f in ["1048576", "4096", "512"] {
        let file = std::fs::OpenOptions::new()
            .write(true)
            .open(dir.join("files-filled-with-zeroes").join(f))
            .unwrap();
        file.set_modified(past).unwrap();
    }
    let torrent_path = String::from_utf8_lossy(&torr(tor).torrent_file()).to_string();
    let benc = std::fs::read(torrent_path).unwrap();
    let (session, addr) = (this.session_ as usize, tor as usize);
    on_session(session, move || {
        remove_now(addr as *mut tr_torrent);
    });
    assert!(poll(|| is_gone(this, id)), "fixture torrent not removed");
    benc
}

// Magnet torrent completes with the data complete on disk: tr_torrentSetMetainfoFromFile -> use_metainfo_from_file ->
// set_metainfo -> set_metainfo_finish_ -> on_metainfo_completed -> recheck_completeness; the completeness callback removes the
// torrent, and neither use_metainfo_from_file (`metadata_download_ = None`) nor tr_torrentSetMetainfoFromFile (`tor.error()`)
// may touch it afterwards (used to be a heap-use-after-free).
TEST_F!(
    Bug86Test,
    bug86_set_metainfo_from_file_completeness_callback_removes_torrent,
    |this| {
        let benc = aged_data_and_metainfo(this);
        let file =
            std::path::PathBuf::from(String::from_utf8_lossy(&this.base.sandboxDir()).to_string())
                .join("bug86-magnet-source.torrent");
        std::fs::write(&file, &benc).unwrap();
        let file_c = std::ffi::CString::new(file.to_string_lossy().as_bytes()).unwrap();
        let tor = this.zeroTorrentMagnetInit();
        ASSERT_NE!(std::ptr::null_mut(), tor);
        let id = tr_torrentId(torr(tor));
        let (session, addr) = (this.session_ as usize, tor as usize);
        MAGNET_HITS.store(0, Ordering::SeqCst);
        on_session(session, move || {
            let tor = addr as *mut tr_torrent;
            let mut metainfo = tr_torrent_metainfo::new();
            assert!(metainfo.parse_benc(&benc, None));
            // SAFETY: session thread; the live fixture session, call-scoped borrow (sess_mut contract)
            let sess = unsafe { sess_mut(session) };
            tr_sessionSetCompletenessCallback(
                sess,
                Some(on_completeness_magnet),
                std::ptr::null_mut(),
            );
            // The public API takes the raw torrent; the callback frees the torrent inside the call and nothing reads it afterwards.
            // SAFETY: tor is the live fixture torrent, on the session thread, with no reference to it live (the fn's contract)
            let _ = unsafe { tr_torrentSetMetainfoFromFile(tor, &metainfo, file_c.as_c_str()) };
            // SAFETY: as above
            let sess = unsafe { sess_mut(session) };
            tr_sessionSetCompletenessCallback(sess, None, std::ptr::null_mut());
        });
        EXPECT_EQ!(1usize, MAGNET_HITS.load(Ordering::SeqCst));
        EXPECT_TRUE!(poll(|| is_gone(this, id)));
    }
);

// tr_torrentNew (init path): `init_dirs_` registers the torrent before `init_start_decision_`; with complete aged data the
// completeness callback fires inside `tr_torrentNew` and removes the torrent. `tr_torrentNew` must then return null, not the
// freed pointer, and nothing after the callback may read the torrent.
TEST_F!(
    Bug86Test,
    bug86_torrent_new_completeness_callback_removes_torrent,
    |this| {
        let benc = aged_data_and_metainfo(this);
        let session = this.session_ as usize;
        NEW_HITS.store(0, Ordering::SeqCst);
        let returned_null = on_session(session, move || {
            // SAFETY: session thread; the live fixture session, call-scoped borrow (sess_mut contract)
            let sess = unsafe { sess_mut(session) };
            tr_sessionSetCompletenessCallback(
                sess,
                Some(on_completeness_new),
                std::ptr::null_mut(),
            );
            let mut ctor = tr_ctorNew(session_ref(session as *mut tr_session));
            let mut error = tr_error::new();
            assert!(tr_ctorSetMetainfo(
                &mut ctor,
                benc.as_ptr() as *const c_char,
                benc.len(),
                Some(&mut error)
            ));
            tr_ctorSetPaused(&mut ctor, TR_FORCE, true);
            let tor = tr_torrentNew(Some(&mut ctor), None);
            tr_ctorFree(ctor);
            // SAFETY: as above
            let sess = unsafe { sess_mut(session) };
            tr_sessionSetCompletenessCallback(sess, None, std::ptr::null_mut());
            tor.is_null()
        });
        EXPECT_EQ!(1usize, NEW_HITS.load(Ordering::SeqCst));
        EXPECT_TRUE!(returned_null);
    }
);

// BUG-86b (B83, D-19032): rpcimpl torrent-set (`TorrentSetArgs::apply`). The gated `files_unwanted` setter completes the wanted set of
// a partial torrent; the completeness callback removes the torrent inside the call. `apply` must neither drain the signal queue of
// the freed torrent nor apply the later arguments (peer_limit, sequential_download, ...), and torrentSet must not notify it. The RPC
// result stays success (D-19032). Used to read freed memory: run under `scripts/asan.sh test tests::bug86_regress` in the Linux
// container only (D-19004).
// Own counter per test (ud): the tests run in parallel and a shared static would be reset by another test.
fn on_completeness_set(
    tor: *mut tr_torrent,
    _c: tr_completeness,
    _was_running: bool,
    ud: *mut c_void,
) {
    // SAFETY: ud is the address of a 'static AtomicUsize owned by one test
    unsafe { &*(ud as *const AtomicUsize) }.fetch_add(1, Ordering::SeqCst);
    remove_now(tor);
}

TEST_F!(
    Bug86Test,
    bug86b_torrent_set_completeness_callback_removes_torrent,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Partial);
        ASSERT_NE!(std::ptr::null_mut(), tor);
        let id = tr_torrentId(torr(tor));
        let session = this.session_ as usize;
        SET_HITS_ONE.store(0, Ordering::SeqCst);
        let hits_ud = &SET_HITS_ONE as *const AtomicUsize as usize;
        let (ok, text) = on_session(session, move || {
            // SAFETY: session thread; the live fixture session, call-scoped borrow (sess_mut contract)
            let sess = unsafe { sess_mut(session) };
            tr_sessionSetCompletenessCallback(
                sess,
                Some(on_completeness_set),
                hits_ud as *mut c_void,
            );
            let req = format!(
                r#"{{"jsonrpc":"2.0","method":"torrent_set","params":{{"ids":[{id}],"files_unwanted":[0],"peer_limit":7,"sequential_download":true,"priority_high":[1]}},"id":1}}"#
            );
            let out: std::sync::Arc<std::sync::Mutex<Vec<u8>>> = Default::default();
            let out2 = out.clone();
            // SAFETY: `session` is the live session of this test (moved unsafe: the callee became `unsafe fn`, RS-18)
            unsafe {
                tr_rpc_request_exec__2(
                    session as *mut tr_session,
                    req.as_bytes(),
                    Some(Box::new(move |_s: *mut tr_session, resp: tr_variant| {
                        let mut serde_tmp = tr_variant_serde::json();
                        let serde = serde_tmp.inplace();
                        *out2.lock().unwrap() = serde.to_string(&resp);
                    })),
                )
            };
            // SAFETY: as above
            let sess = unsafe { sess_mut(session) };
            tr_sessionSetCompletenessCallback(sess, None, std::ptr::null_mut());
            let text = String::from_utf8_lossy(&out.lock().unwrap()).to_string();
            (
                text.contains("\"result\"") && !text.contains("\"error\""),
                text,
            )
        });
        EXPECT_EQ!(1usize, SET_HITS_ONE.load(Ordering::SeqCst));
        EXPECT_TRUE!(poll(|| is_gone(this, id)));
        EXPECT_TRUE!(ok; "{}", text);
    }
);

// BUG-86b F1 (review 1): `ids` holds the same torrent twice. Turn 1 frees it through the completeness callback; turn 2 must not read the
// freed torrent: torrentSet turns the list into ids and looks each one up at the start of its turn (an id that no longer resolves is
// skipped, the result stays success, D-19032). Container ASan only (D-19004).
TEST_F!(
    Bug86Test,
    bug86b_torrent_set_duplicate_id_after_removal,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Partial);
        ASSERT_NE!(std::ptr::null_mut(), tor);
        let id = tr_torrentId(torr(tor));
        let session = this.session_ as usize;
        SET_HITS_DUP.store(0, Ordering::SeqCst);
        let hits_ud = &SET_HITS_DUP as *const AtomicUsize as usize;
        let (ok, text) = on_session(session, move || {
            // SAFETY: session thread; the live fixture session, call-scoped borrow (sess_mut contract)
            let sess = unsafe { sess_mut(session) };
            tr_sessionSetCompletenessCallback(
                sess,
                Some(on_completeness_set),
                hits_ud as *mut c_void,
            );
            let req = format!(
                r#"{{"jsonrpc":"2.0","method":"torrent_set","params":{{"ids":[{id},{id}],"files_unwanted":[0]}},"id":1}}"#
            );
            let out: std::sync::Arc<std::sync::Mutex<Vec<u8>>> = Default::default();
            let out2 = out.clone();
            // SAFETY: `session` is the live session of this test (moved unsafe: the callee became `unsafe fn`, RS-18)
            unsafe {
                tr_rpc_request_exec__2(
                    session as *mut tr_session,
                    req.as_bytes(),
                    Some(Box::new(move |_s: *mut tr_session, resp: tr_variant| {
                        let mut serde_tmp = tr_variant_serde::json();
                        let serde = serde_tmp.inplace();
                        *out2.lock().unwrap() = serde.to_string(&resp);
                    })),
                )
            };
            // SAFETY: as above
            let sess = unsafe { sess_mut(session) };
            tr_sessionSetCompletenessCallback(sess, None, std::ptr::null_mut());
            let text = String::from_utf8_lossy(&out.lock().unwrap()).to_string();
            (
                text.contains("\"result\"") && !text.contains("\"error\""),
                text,
            )
        });
        EXPECT_EQ!(1usize, SET_HITS_DUP.load(Ordering::SeqCst));
        EXPECT_TRUE!(poll(|| is_gone(this, id)));
        EXPECT_TRUE!(ok; "{}", text);
    }
);

// BUG-86c (B83, D-9150): rpcimpl list walkers (torrent-remove, -start, -stop, -verify, -reannounce, -set-location, queue-move-*).
// `getTorrents` hands out raw torrent pointers; a turn that frees a torrent (torrent-remove with a repeated id, or the same torrent named
// by id and by hash; or an rpc callback that calls tr_torrentRemove from a notification) left a later turn reading the freed torrent.
// The walkers now turn the list into ids and look each id up at the start of its turn (an id that no longer resolves is skipped, the
// result stays success, no new error string). Used to read freed memory: container ASan only (D-19004).
// Per-test counters (tests run in parallel; the rpc callback's user data is the index into RPC_HITS).
static RPC_HITS: [AtomicUsize; 8] = [
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
];

// A client rpc callback: reads the notified torrent as any client does, and removes it at the first notification.
fn on_rpc_remove_first(
    _s: *mut tr_session,
    _t: tr_rpc_callback_type,
    tor: *mut tr_torrent,
    ud: *mut c_void,
) -> tr_rpc_callback_status {
    if !tor.is_null() {
        let _ = tr_torrentId(torr(tor));
        if RPC_HITS[ud as usize].fetch_add(1, Ordering::SeqCst) == 0 {
            remove_now(tor);
        }
    }
    TR_RPC_OK
}

// Runs one JSON-RPC request on the session thread (the caller is not the session thread); true when it answered success.
fn rpc_success(session: usize, req: String, cb_slot: Option<usize>) -> (bool, String) {
    on_session(session, move || {
        if let Some(slot) = cb_slot {
            // SAFETY: session thread; the live fixture session; the callback is cleared again below
            unsafe {
                tr_sessionSetRPCCallback(
                    session as *mut tr_session,
                    Some(on_rpc_remove_first),
                    slot as *mut c_void,
                )
            };
        }
        let out: std::sync::Arc<std::sync::Mutex<Vec<u8>>> = Default::default();
        let out2 = out.clone();
        // SAFETY: `session` is the live session of this test (moved unsafe: the callee became `unsafe fn`, RS-18)
        unsafe {
            tr_rpc_request_exec__2(
                session as *mut tr_session,
                req.as_bytes(),
                Some(Box::new(move |_s: *mut tr_session, resp: tr_variant| {
                    let mut serde_tmp = tr_variant_serde::json();
                    let serde = serde_tmp.inplace();
                    *out2.lock().unwrap() = serde.to_string(&resp);
                })),
            )
        };
        if cb_slot.is_some() {
            // SAFETY: as above
            unsafe {
                tr_sessionSetRPCCallback(session as *mut tr_session, None, std::ptr::null_mut())
            };
        }
        let text = String::from_utf8_lossy(&out.lock().unwrap()).to_string();
        (
            text.contains("\"result\"") && !text.contains("\"error\""),
            text,
        )
    })
}

fn rpc_req(method: &str, params: &str) -> String {
    format!(r#"{{"jsonrpc":"2.0","method":"{method}","params":{{{params}}},"id":1}}"#)
}

// `ids` repeats the torrent; the rpc callback removes it at the first notification; the second turn must find nothing.
fn dup_id_callback_case(
    this: &mut Bug86Test,
    slot: usize,
    running: bool,
    method: &str,
    extra: &str,
) {
    let tor = if running {
        started_seed(this)
    } else {
        this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete)
    };
    ASSERT_NE!(std::ptr::null_mut(), tor);
    let id = tr_torrentId(torr(tor));
    RPC_HITS[slot].store(0, Ordering::SeqCst);
    let (ok, text) = rpc_success(
        this.session_ as usize,
        rpc_req(method, &format!(r#""ids":[{id},{id}]{extra}"#)),
        Some(slot),
    );
    EXPECT_EQ!(1usize, RPC_HITS[slot].load(Ordering::SeqCst));
    EXPECT_TRUE!(poll(|| is_gone(this, id)));
    EXPECT_TRUE!(ok; "{}", text);
}

TEST_F!(Bug86Test, bug86c_torrent_remove_duplicate_id, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    ASSERT_NE!(std::ptr::null_mut(), tor);
    let id = tr_torrentId(torr(tor));
    let (ok, text) = rpc_success(
        this.session_ as usize,
        rpc_req("torrent_remove", &format!(r#""ids":[{id},{id}]"#)),
        None,
    );
    EXPECT_TRUE!(poll(|| is_gone(this, id)));
    EXPECT_TRUE!(ok; "{}", text);
});

TEST_F!(Bug86Test, bug86c_torrent_remove_id_and_hash_alias, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    ASSERT_NE!(std::ptr::null_mut(), tor);
    let id = tr_torrentId(torr(tor));
    let hash = String::from_utf8_lossy(torr(tor).info_hash_string().sv()).to_string();
    let (ok, text) = rpc_success(
        this.session_ as usize,
        rpc_req("torrent_remove", &format!(r#""ids":[{id},"{hash}"]"#)),
        None,
    );
    EXPECT_TRUE!(poll(|| is_gone(this, id)));
    EXPECT_TRUE!(ok; "{}", text);
});

// The removing notification itself is the callback that frees the torrent: tr_torrentRemove must not run on the freed torrent.
TEST_F!(
    Bug86Test,
    bug86c_torrent_remove_callback_removes_in_notify,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        ASSERT_NE!(std::ptr::null_mut(), tor);
        let id = tr_torrentId(torr(tor));
        RPC_HITS[0].store(0, Ordering::SeqCst);
        let (ok, text) = rpc_success(
            this.session_ as usize,
            rpc_req("torrent_remove", &format!(r#""ids":[{id}]"#)),
            Some(0),
        );
        EXPECT_EQ!(1usize, RPC_HITS[0].load(Ordering::SeqCst));
        EXPECT_TRUE!(poll(|| is_gone(this, id)));
        EXPECT_TRUE!(ok; "{}", text);
    }
);

TEST_F!(
    Bug86Test,
    bug86c_torrent_verify_duplicate_id_callback_removes,
    |this| {
        dup_id_callback_case(this, 1, false, "torrent_verify", "");
    }
);

TEST_F!(
    Bug86Test,
    bug86c_torrent_stop_duplicate_id_callback_removes,
    |this| {
        dup_id_callback_case(this, 2, true, "torrent_stop", "");
    }
);

TEST_F!(
    Bug86Test,
    bug86c_torrent_start_duplicate_id_callback_removes,
    |this| {
        dup_id_callback_case(this, 3, false, "torrent_start", "");
    }
);

TEST_F!(
    Bug86Test,
    bug86c_torrent_reannounce_duplicate_id_callback_removes,
    |this| {
        dup_id_callback_case(this, 4, true, "torrent_reannounce", "");
    }
);

TEST_F!(
    Bug86Test,
    bug86c_torrent_set_location_duplicate_id_callback_removes,
    |this| {
        dup_id_callback_case(
            this,
            5,
            false,
            "torrent_set_location",
            r#","location":"/tmp","move":false"#,
        );
    }
);

TEST_F!(
    Bug86Test,
    bug86c_queue_move_top_duplicate_id_callback_removes,
    |this| {
        dup_id_callback_case(this, 6, false, "queue_move_top", "");
    }
);

// BUG-92 (A95, RW-19b S7d, design RW-19b-S7-design.md r3 sec. 2.3). A start may free the torrent: start_in_session_thread runs
// inline on the session thread and its recheck runs the completeness callback, which may call tr_torrentRemove (BUG-86). The
// callers then handed the freed pointer to a client callback: rpcimpl torrent-start / torrent-start-now to the STARTED rpc
// notification, the queue timer to the queue-start callback (upstream rpcimpl.cc:358/:377, session.cc:725-729 do the same).
// The port looks the torrent up by id after the start and skips the callback when it is gone. Without the fix each test
// reads freed memory in its client callback: container ASan only (D-19004), `scripts/asan.sh test tests::bug86_regress`.
// Own counters per test; every session callback set in the closure is reset there; the removed torrent is only looked up
// by id; the asset torrent C is removed in the closure (gone before any announce could run).
static B92A_STARTED: AtomicUsize = AtomicUsize::new(0);
static B92A_COMPLETENESS: AtomicUsize = AtomicUsize::new(0);
static B92B_QUEUE_STARTS: AtomicUsize = AtomicUsize::new(0);
static B92B_COMPLETENESS: AtomicUsize = AtomicUsize::new(0);

// A client rpc callback: counts the STARTED notifications and reads the notified torrent, as a client does.
fn b92a_rpc(
    _s: *mut tr_session,
    t: tr_rpc_callback_type,
    tor: *mut tr_torrent,
    _ud: *mut c_void,
) -> tr_rpc_callback_status {
    if t == TR_RPC_TORRENT_STARTED && !tor.is_null() {
        let _ = tr_torrentId(torr(tor));
        B92A_STARTED.fetch_add(1, Ordering::SeqCst);
    }
    TR_RPC_OK
}

fn b92a_completeness(
    tor: *mut tr_torrent,
    _c: tr_completeness,
    _was_running: bool,
    _ud: *mut c_void,
) {
    B92A_COMPLETENESS.fetch_add(1, Ordering::SeqCst);
    remove_now(tor);
}

// A client queue-start callback: reads the started torrent, as a client does, and counts.
fn b92b_queue_start(_s: *mut tr_session, tor: *mut tr_torrent, _ud: *mut c_void) {
    if !tor.is_null() {
        let _ = tr_torrentId(torr(tor));
    }
    B92B_QUEUE_STARTS.fetch_add(1, Ordering::SeqCst);
}

fn b92b_completeness(
    tor: *mut tr_torrent,
    _c: tr_completeness,
    _was_running: bool,
    _ud: *mut c_void,
) {
    B92B_COMPLETENESS.fetch_add(1, Ordering::SeqCst);
    remove_now(tor);
}

// rpc torrent-start of a stopped complete torrent whose `completeness_` is forced to TR_LEECH: the start's recheck runs the
// removing completeness callback; no STARTED notification may carry the freed torrent. Snapshot (STARTED, completeness
// hits, gone) = (0, 1, true).
TEST_F!(
    Bug86Test,
    bug92_rpc_start_completeness_removes_no_started_notify,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        ASSERT_NE!(std::ptr::null_mut(), tor);
        let id = tr_torrentId(torr(tor));
        let (session, addr) = (this.session_ as usize, tor as usize);
        B92A_STARTED.store(0, Ordering::SeqCst);
        B92A_COMPLETENESS.store(0, Ordering::SeqCst);
        let req = rpc_req("torrent_start", &format!(r#""ids":[{id}]"#));
        // SAFETY: session thread; the live fixture session and torrent; every reborrow ends with its statement; after the
        // rpc request the torrent is only looked up by id (it is freed); both callbacks are cleared again in the closure
        let got = on_session(session, move || unsafe {
            let (s, t) = (session as *mut tr_session, addr as *mut tr_torrent);
            // the start's recheck must see a change of completeness
            (*t).completeness_ = TR_LEECH;
            tr_sessionSetCompletenessCallback(
                &mut *s,
                Some(b92a_completeness),
                std::ptr::null_mut(),
            );
            tr_sessionSetRPCCallback(s, Some(b92a_rpc), std::ptr::null_mut());
            tr_rpc_request_exec__2(s, req.as_bytes(), None);
            tr_sessionSetRPCCallback(s, None, std::ptr::null_mut());
            tr_sessionSetCompletenessCallback(&mut *s, None, std::ptr::null_mut());
            (
                B92A_STARTED.load(Ordering::SeqCst),
                B92A_COMPLETENESS.load(Ordering::SeqCst),
                (*s).torrents_.get(id).is_null(),
            )
        });
        EXPECT_EQ!((0usize, 1usize, true), got);
    }
);

// The queue timer starts a queued torrent whose start frees it (the same LEECH-forced complete torrent and removing
// completeness callback): the download queue is on with one slot, held by the started asset torrent C; tr_torrentStart
// queues the fixture torrent; C is stopped; tr_session::on_queue_timer starts the queued torrent. The queue-start callback
// may not get the freed torrent. Snapshot (C downloading, queued, completeness hits, queue-start hits, gone) =
// (true, true, 1, 0, true).
TEST_F!(
    Bug86Test,
    bug92_queue_start_completeness_removes_no_callback,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        ASSERT_NE!(std::ptr::null_mut(), tor);
        let id = tr_torrentId(torr(tor));
        let path = format!(
            "{}/ubuntu-20.04.4-desktop-amd64.iso.torrent",
            LIBTRANSMISSION_TEST_ASSETS_DIR
        );
        let mut ctor = tr_ctorNew(this.session());
        ASSERT_TRUE!(ctor.set_metainfo_from_file(path.as_bytes(), None));
        tr_ctorSetPaused(&mut ctor, TR_FORCE, true);
        let c: *mut tr_torrent = tr_torrentNew(Some(&mut ctor), None);
        tr_ctorFree(ctor);
        ASSERT_NE!(std::ptr::null_mut(), c);
        let (session, addr, caddr) = (this.session_ as usize, tor as usize, c as usize);
        ASSERT_TRUE!(poll(|| on_session(session, move || {
            torr(caddr as *mut tr_torrent).activity() == TR_STATUS_STOPPED
        })));
        B92B_QUEUE_STARTS.store(0, Ordering::SeqCst);
        B92B_COMPLETENESS.store(0, Ordering::SeqCst);
        // SAFETY: session thread; the live fixture session and torrents; every reborrow ends with its statement; after the
        // queue timer the fixture torrent is only looked up by id (it is freed); C is removed last and not touched after
        // that; both callbacks are cleared again in the closure
        let got = on_session(session, move || unsafe {
            let (s, t, c) = (
                session as *mut tr_session,
                addr as *mut tr_torrent,
                caddr as *mut tr_torrent,
            );
            tr_sessionSetQueueEnabled(&mut *s, TR_DOWN, true);
            tr_sessionSetQueueSize(&mut *s, TR_DOWN, 1);
            tr_torrentStartNow(c);
            let c_downloading = (*c).activity() == TR_STATUS_DOWNLOAD;
            // the start's recheck must see a change of completeness; TR_LEECH also makes TR_DOWN its queue direction
            (*t).completeness_ = TR_LEECH;
            tr_torrentStart(t);
            let queued = (*t).activity() == TR_STATUS_DOWNLOAD_WAIT;
            tr_torrentStop(c);
            tr_sessionSetCompletenessCallback(
                &mut *s,
                Some(b92b_completeness),
                std::ptr::null_mut(),
            );
            tr_sessionSetQueueStartCallback(&mut *s, Some(b92b_queue_start), std::ptr::null_mut());
            tr_session::on_queue_timer(s);
            tr_sessionSetQueueStartCallback(&mut *s, None, std::ptr::null_mut());
            tr_sessionSetCompletenessCallback(&mut *s, None, std::ptr::null_mut());
            let gone = (*s).torrents_.get(id).is_null();
            tr_torrentRemove(c, false, None, std::ptr::null_mut());
            (
                c_downloading,
                queued,
                B92B_COMPLETENESS.load(Ordering::SeqCst),
                B92B_QUEUE_STARTS.load(Ordering::SeqCst),
                gone,
            )
        });
        EXPECT_EQ!((true, true, 1usize, 0usize, true), got);
    }
);
