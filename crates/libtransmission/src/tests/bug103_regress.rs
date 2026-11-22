// BUG-103 regression tests (A106, worker 107-C103; not translated from upstream, no line format, no ledger row).
// The save timer (`on_save_timer`) and the queue timer (`on_queue_timer`, `count_queue_free_slots`) read `torrents_` on the
// session thread. The daemon's watch-dir add (`tr_torrentNew` -> `tr_session::addTorrent`) pushes to it from another
// thread under the session lock. Upstream has the same shape (session.cc onQueueTimer/onSaveTimer take no lock).
// Each test parks the timer thread inside its walk of the table (a test-only hook, `bug103_hook`), adds 10 torrents from
// the test thread (the table's vectors reallocate), then releases the walk:
// - Before the fix the add goes through while the walk is parked, and the walk then reads the freed buffer: ASan reports
//   heap-use-after-free (a plain run fails on the lock assertion below instead).
// - After the fix the timer holds the session lock for the walk, the add waits for it (the hook gives up after
//   BUG103_STALL), and the hook sees the lock held by the walking thread at every site.
use super::test_fixtures::*;
use crate::error::tr_error;
use crate::session::*;
use crate::session_thread::SessionLoops;
use crate::shim::gtest::*;
use crate::torrent::tr_torrent;
use crate::transmission::*;
use crate::*;
use std::ffi::c_char;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

const BUG103_STALL: Duration = Duration::from_secs(2);

struct Bug103State {
    seen: Vec<(&'static str, bool)>,
    stall_site: &'static str,
    stalled: bool,
    added: bool,
}
static BUG103_STATE: Mutex<Bug103State> = Mutex::new(Bug103State {
    seen: Vec::new(),
    stall_site: "",
    stalled: false,
    added: false,
});
static BUG103_CV: Condvar = Condvar::new();
// The table (address of the session's `torrents_`) the hook watches (0: none), and the lock that lets one test at a time own
// the hook and the statics above (the tests of a process run in parallel).
static BUG103_TARGET: AtomicUsize = AtomicUsize::new(0);
static BUG103_SESSION: AtomicUsize = AtomicUsize::new(0);
static BUG103_TURN: Mutex<()> = Mutex::new(());

// The hook runs on the session thread inside the timer's read. It records (site, session lock held by this thread), and
// at the first hit of the stall site it parks until the test thread has added its torrents (or BUG103_STALL passes).
fn bug103_record(site: &'static str, table: usize) {
    if table != BUG103_TARGET.load(Ordering::SeqCst) {
        return;
    }
    let held = SessionLoops::session_mutex(BUG103_SESSION.load(Ordering::SeqCst))
        .map(|m| m.held_by_current_thread())
        .unwrap_or(false);
    let mut st = BUG103_STATE.lock().unwrap_or_else(|e| e.into_inner());
    st.seen.push((site, held));
    if site == st.stall_site && !st.stalled {
        st.stalled = true;
        BUG103_CV.notify_all();
        let _ = BUG103_CV
            .wait_timeout_while(st, BUG103_STALL, |s| !s.added)
            .unwrap_or_else(|e| e.into_inner());
    }
}

// A paused torrent with its own info hash (one 16 KiB piece, no files on disk; no verify is awaited).
fn bug103_add(this: &SessionTest, n: u8) -> *mut tr_torrent {
    let name = format!("bug103-{:013}", n);
    let mut benc: Vec<u8> = format!(
        "d8:announce31:http://www.example.com/announce4:infod6:lengthi16384e4:name{}:{}12:piece lengthi16384e6:pieces20:",
        name.len(),
        name
    )
    .into_bytes();
    benc.extend_from_slice(&[n; 20]);
    benc.extend_from_slice(b"ee");
    let mut ctor = tr_ctorNew(this.session());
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
    assert!(!tor.is_null());
    tor
}

// Parks the timer `run` at `stall_site`, adds torrents meanwhile, and checks the lock at every site in `sites`.
fn bug103_run(
    this: &mut SessionTest,
    stall_site: &'static str,
    sites: &[&'static str],
    run: fn(*mut tr_session),
) {
    let s = this.session() as *const tr_session as *mut tr_session;
    let sp = s as usize;
    let _turn = BUG103_TURN.lock().unwrap_or_else(|e| e.into_inner());
    bug103_add(this, 1);
    bug103_add(this, 2);
    {
        let mut st = BUG103_STATE.lock().unwrap();
        *st = Bug103State {
            seen: Vec::new(),
            stall_site,
            stalled: false,
            added: false,
        };
    }
    // SAFETY: s is the live session of the test; only the address of its table field is taken (no reference).
    let table = unsafe { std::ptr::addr_of!((*s).torrents_) as usize };
    BUG103_TARGET.store(table, Ordering::SeqCst);
    BUG103_SESSION.store(sp, Ordering::SeqCst);
    *BUG103_HOOK.lock().unwrap() = Some(bug103_record);
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    // SAFETY: s is the live session of the test; the test blocks on rx below until the closure has run.
    unsafe {
        tr_session::run_in_session_thread(
            sp as *mut tr_session,
            move || {
                run(sp as *mut tr_session);
                let _ = tx.send(());
            },
            (),
        )
    };
    {
        let st = BUG103_STATE.lock().unwrap();
        let (st, _) = BUG103_CV
            .wait_timeout_while(st, Duration::from_secs(60), |s| !s.stalled)
            .unwrap();
        assert!(st.stalled, "the timer never reached {stall_site}");
    }
    // the watch-dir add: from this (non-session) thread; before the fix it runs while the walk is parked
    for n in 10..20u8 {
        bug103_add(this, n);
    }
    {
        let mut st = BUG103_STATE.lock().unwrap();
        st.added = true;
        BUG103_CV.notify_all();
    }
    rx.recv_timeout(Duration::from_secs(60))
        .expect("the timer did not finish");
    *BUG103_HOOK.lock().unwrap() = None;
    BUG103_TARGET.store(0, Ordering::SeqCst);
    let seen = BUG103_STATE.lock().unwrap().seen.clone();
    for site in sites {
        let hits: Vec<bool> = seen
            .iter()
            .filter(|(x, _)| x == site)
            .map(|(_, h)| *h)
            .collect();
        assert!(!hits.is_empty(), "the hook never saw {site}");
        assert!(
            hits.iter().all(|h| *h),
            "{site}: read of torrents_ without the session lock"
        );
    }
}

fn bug103_save(s: *mut tr_session) {
    // SAFETY: s is the live session and this runs on its thread, the contract of the timer.
    unsafe { tr_session::on_save_timer(s) }
}
fn bug103_queue(s: *mut tr_session) {
    // SAFETY: s is the live session and this runs on its thread, the contract of the timer.
    unsafe { tr_session::on_queue_timer(s) }
}

TEST_F!(SessionTest, bug103_save_timer_snapshot_holds_lock, |this| {
    bug103_run(this, "save_walk", &["save_walk", "queue_file"], bug103_save);
});

TEST_F!(SessionTest, bug103_queue_timer_count_holds_lock, |this| {
    bug103_run(
        this,
        "queue_count",
        &["queue_count", "queue_candidates"],
        bug103_queue,
    );
});

TEST_F!(
    SessionTest,
    bug103_queue_timer_candidates_hold_lock,
    |this| {
        bug103_run(
            this,
            "queue_candidates",
            &["queue_count", "queue_candidates"],
            bug103_queue,
        );
    }
);
