// BUG-106 / BUG-103 Part B regression tests (A106, worker 109-J1; not translated from upstream, no line format, no ledger
// row). Design: docs/audit/batches/A106/BUG-103-106-joint-design.md (form B), BUG-106-design.md sec. 5.
// The daemon's watch-dir add calls `tr_torrentNew` on its own thread; `tr_session::addTorrent` then pushes to `torrents_`
// (and the queue, the swarms) under the session lock while the session thread walks `torrents_` without it (upstream
// has the same shape: daemon.cc:242, session.cc:213/280). Form B runs the add on the session thread; the caller waits.
// - T2a-c park the session thread inside one unlocked walk (B1 the port-change snapshot, B2 the DHT walk, B6 the LPD walk)
//   at its first element (a test-only hook, `bug106_hook`), add 10 torrents from another thread (the table's vectors
//   reallocate), wait up to 2 s, then release the walk. Before the fix the adds go through during the park and the walk
//   then reads the freed buffer: ASan reports heap-use-after-free (run in the container: rule 7); a plain run fails the
//   "added during the park" assertion or crashes. After the fix the adds are queued behind the walk.
// - T1: the writer (addTorrent) and the duplicate check run on the session thread when called from another thread.
// - T4/T5: the waiting caller never hangs on a closure that is not run: a refused post (the BUG-102 closed flag, set by a
//   test-only hook) and a queued closure dropped unrun (the queue drained by a test-only hook) both return null at once.
// - T6: a caller off the session thread that holds the session lock runs inline (no self-deadlock).
use super::test_fixtures::*;
use crate::error::tr_error;
use crate::session::*;
use crate::session_thread::SessionLoops;
use crate::shim::gtest::*;
use crate::torrent::tr_torrent;
use crate::transmission::*;
use crate::*;
use std::ffi::c_char;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

const WINDOW: Duration = Duration::from_secs(2);
const LONG: Duration = Duration::from_secs(60);

struct B106State {
    // (site, am_in_session_thread, session lock held by the calling thread)
    seen: Vec<(&'static str, Option<bool>, bool)>,
    stall_site: &'static str,
    stalled: bool,
    release: bool,
}
static B106_STATE: Mutex<B106State> = Mutex::new(B106State {
    seen: Vec::new(),
    stall_site: "",
    stalled: false,
    release: false,
});
static B106_CV: Condvar = Condvar::new();
// The session the hook watches (0: none), and the lock that lets one test at a time own the hook and the statics above.
static B106_SESSION: AtomicUsize = AtomicUsize::new(0);
static B106_TURN: Mutex<()> = Mutex::new(());

fn b106_record(site: &'static str, session: usize) {
    if session != B106_SESSION.load(Ordering::SeqCst) {
        return;
    }
    let in_s = SessionLoops::am_in_session_thread(session);
    let held = SessionLoops::session_mutex(session)
        .map(|m| m.held_by_current_thread())
        .unwrap_or(false);
    let mut st = B106_STATE.lock().unwrap_or_else(|e| e.into_inner());
    st.seen.push((site, in_s, held));
    if site == st.stall_site && !st.stalled {
        st.stalled = true;
        B106_CV.notify_all();
        let _ = B106_CV
            .wait_timeout_while(st, LONG, |s| !s.release)
            .unwrap_or_else(|e| e.into_inner());
    }
}

fn b106_start(sp: usize, stall_site: &'static str) {
    *B106_STATE.lock().unwrap_or_else(|e| e.into_inner()) = B106State {
        seen: Vec::new(),
        stall_site,
        stalled: false,
        release: false,
    };
    B106_SESSION.store(sp, Ordering::SeqCst);
    *BUG106_HOOK.lock().unwrap_or_else(|e| e.into_inner()) = Some(b106_record);
}

fn b106_stop() -> Vec<(&'static str, Option<bool>, bool)> {
    *BUG106_HOOK.lock().unwrap_or_else(|e| e.into_inner()) = None;
    B106_SESSION.store(0, Ordering::SeqCst);
    B106_STATE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .seen
        .clone()
}

fn b106_seen(seen: &[(&'static str, Option<bool>, bool)], site: &str) -> Vec<(Option<bool>, bool)> {
    seen.iter()
        .filter(|(s, _, _)| *s == site)
        .map(|(_, i, h)| (*i, *h))
        .collect()
}

// A paused torrent with its own info hash (one 16 KiB piece, no files on disk), added from the calling thread as the
// daemon's watch-dir handler does (tr_ctorNew, tr_ctorSetMetainfo, tr_torrentNew, tr_ctorFree).
fn b106_add(sp: usize, n: u8) -> *mut tr_torrent {
    let name = format!("bug106-{:013}", n);
    let mut benc: Vec<u8> = format!(
        "d8:announce31:http://www.example.com/announce4:infod6:lengthi16384e4:name{}:{}12:piece lengthi16384e6:pieces20:",
        name.len(),
        name
    )
    .into_bytes();
    benc.extend_from_slice(&[n; 20]);
    benc.extend_from_slice(b"ee");
    // SAFETY: sp is the fixture's live session; every thread that calls this is joined before TearDown. The shared
    // reference is the one the daemon forms for tr_ctorNew (daemon.rs:334).
    let mut ctor = tr_ctorNew(unsafe { &*(sp as *const tr_session) });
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
    tor
}

fn walk_port(s: *mut tr_session) {
    // SAFETY: s is the live session and this runs on its thread, the contract of the port-forwarding callback.
    unsafe { tr_session::onAdvertisedPeerPortChanged(s) }
}
fn walk_dht(s: *mut tr_session) {
    let _ = tr_session__DhtMediator::new(s).torrents_allowing_dht();
}
fn walk_lpd(s: *mut tr_session) {
    let _ = tr_session__LpdMediator { session_: s }.torrents();
}

// Parks `walk` (run on the session thread) at the first element of `site`, adds 10 torrents from another thread
// meanwhile, and checks that no add finished while the walk was parked.
fn b106_walk_run(this: &mut SessionTest, site: &'static str, walk: fn(*mut tr_session)) {
    let sp = this.session() as *const tr_session as usize;
    let _turn = B106_TURN.lock().unwrap_or_else(|e| e.into_inner());
    for n in 1..=4u8 {
        assert!(!b106_add(sp, n).is_null());
    }
    b106_start(sp, site);
    let (tx, rx) = mpsc::channel::<()>();
    // SAFETY: sp is the live session of the test; the test blocks on rx below until the closure has run.
    unsafe {
        tr_session::run_in_session_thread(
            sp as *mut tr_session,
            move || {
                walk(sp as *mut tr_session);
                let _ = tx.send(());
            },
            (),
        )
    };
    {
        let st = B106_STATE.lock().unwrap();
        let (st, _) = B106_CV
            .wait_timeout_while(st, LONG, |s| !s.stalled)
            .unwrap();
        assert!(st.stalled, "the walk never reached {site}");
    }
    // the watch-dir add: from another (non-session) thread; before the fix it runs while the walk is parked
    let added = Arc::new(AtomicBool::new(false));
    let added2 = added.clone();
    let adder = std::thread::spawn(move || {
        let ok = (10..20u8).all(|n| !b106_add(sp, n).is_null());
        added2.store(true, Ordering::SeqCst);
        ok
    });
    let t0 = Instant::now();
    while !added.load(Ordering::SeqCst) && t0.elapsed() < WINDOW {
        std::thread::sleep(Duration::from_millis(10));
    }
    let added_during_park = added.load(Ordering::SeqCst);
    {
        let mut st = B106_STATE.lock().unwrap();
        st.release = true;
        B106_CV.notify_all();
    }
    rx.recv_timeout(LONG).expect("the walk did not finish");
    let all_added = adder.join().expect("the adder thread panicked");
    let seen = b106_stop();
    assert!(
        !b106_seen(&seen, site).is_empty(),
        "the hook never saw {site}"
    );
    assert!(
        !added_during_park,
        "{site}: torrents were added to torrents_ from another thread while the session thread walked it"
    );
    assert!(all_added, "an add after the walk failed");
    let adds = b106_seen(&seen, "add");
    assert_eq!(adds.len(), 10, "{site}: adds seen {adds:?}");
    assert!(
        adds.iter().all(|(i, _)| *i == Some(true)),
        "{site}: an add ran off the session thread: {adds:?}"
    );
}

// T2a (B1, session.rs onAdvertisedPeerPortChanged snapshot)
TEST_F!(SessionTest, bug106_port_walk_vs_offthread_add, |this| {
    b106_walk_run(this, "port_walk", walk_port);
});

// T2b (B2, session.rs DhtMediator::torrents_allowing_dht)
TEST_F!(SessionTest, bug106_dht_walk_vs_offthread_add, |this| {
    b106_walk_run(this, "dht_walk", walk_dht);
});

// T2c (B6, session.rs LpdMediator::torrents)
TEST_F!(SessionTest, bug106_lpd_walk_vs_offthread_add, |this| {
    b106_walk_run(this, "lpd_walk", walk_lpd);
});

// T1 (+T3): tr_torrentNew from another thread runs the writer (addTorrent) and the duplicate check on the session thread.
TEST_F!(SessionTest, bug106_add_runs_on_session_thread, |this| {
    let sp = this.session() as *const tr_session as usize;
    let _turn = B106_TURN.lock().unwrap_or_else(|e| e.into_inner());
    b106_start(sp, "");
    let tor = b106_add(sp, 30);
    let dup = b106_add(sp, 30);
    let seen = b106_stop();
    assert!(!tor.is_null());
    assert!(dup.is_null(), "the duplicate was added");
    assert_eq!(
        b106_seen(&seen, "add"),
        vec![(Some(true), true)],
        "addTorrent did not run on the session thread under the lock"
    );
    assert_eq!(
        b106_seen(&seen, "dup_check"),
        vec![(Some(true), false), (Some(true), false)],
        "the duplicate check did not run on the session thread"
    );
});

// T4: a refused post (the session loop's registry entry closed, BUG-102) returns null at once, nothing added.
TEST_F!(
    SessionTest,
    bug106_refused_post_returns_null_at_once,
    |this| {
        let sp = this.session() as *const tr_session as usize;
        let _turn = B106_TURN.lock().unwrap_or_else(|e| e.into_inner());
        b106_start(sp, "");
        assert!(SessionLoops::set_closed_for_test(sp, true));
        // reopens the entry even if b106_add panics (TearDown's post_final would be refused otherwise)
        struct Reopen(usize);
        impl Drop for Reopen {
            fn drop(&mut self) {
                SessionLoops::set_closed_for_test(self.0, false);
            }
        }
        let reopen = Reopen(sp);
        let t0 = Instant::now();
        let tor = b106_add(sp, 40);
        let took = t0.elapsed();
        drop(reopen);
        let seen = b106_stop();
        assert!(tor.is_null(), "a refused post added the torrent");
        assert!(
            took < Duration::from_secs(5),
            "a refused post waited {took:?}"
        );
        assert!(
            b106_seen(&seen, "add").is_empty(),
            "addTorrent ran: {seen:?}"
        );
    }
);

// T5: a closure queued for the session thread and dropped unrun (the queue torn down) ends the wait with null.
TEST_F!(SessionTest, bug106_dropped_unrun_returns_null, |this| {
    let sp = this.session() as *const tr_session as usize;
    let _turn = B106_TURN.lock().unwrap_or_else(|e| e.into_inner());
    // park the session loop so that the add's closure stays queued
    let (park_tx, park_rx) = mpsc::channel::<()>();
    let (parked_tx, parked_rx) = mpsc::channel::<()>();
    // SAFETY: sp is the live session of the test; the closure only waits on a channel (released below).
    unsafe {
        tr_session::run_in_session_thread(
            sp as *mut tr_session,
            move || {
                let _ = parked_tx.send(());
                let _ = park_rx.recv_timeout(LONG);
            },
            (),
        )
    };
    parked_rx
        .recv_timeout(LONG)
        .expect("the loop was not parked");
    b106_start(sp, "");
    // work already queued behind the parked closure (init's), so that "the add is the one more" can be pinned
    let queued_before = SessionLoops::queued_for_test(sp);
    let (res_tx, res_rx) = mpsc::channel::<usize>();
    let adder = std::thread::spawn(move || {
        let _ = res_tx.send(b106_add(sp, 50) as usize);
    });
    let t0 = Instant::now();
    while SessionLoops::queued_for_test(sp) <= queued_before
        && res_rx.try_recv().is_err()
        && t0.elapsed() < Duration::from_secs(10)
    {
        std::thread::sleep(Duration::from_millis(5));
    }
    // the adder must still be waiting here (blocked on the add's closure), and the add's closure is the one queued more
    let still_waiting = !adder.is_finished();
    let queued_now = SessionLoops::queued_for_test(sp);
    let dropped = SessionLoops::drop_queued_for_test(sp);
    let _ = park_tx.send(());
    // bounded wait for the adder: a regression that hangs on a dropped closure fails here instead of blocking a join
    let result = res_rx.recv_timeout(LONG);
    if result.is_ok() {
        adder.join().expect("the adder thread panicked");
    }
    let seen = b106_stop();
    assert!(
        still_waiting,
        "the adder had already finished before its closure was dropped"
    );
    assert_eq!(
        queued_now,
        queued_before + 1,
        "the add did not queue exactly one closure for the session thread"
    );
    assert_eq!(
        dropped, queued_now,
        "the drained closures were not the queued ones (dropped {dropped}, queued {queued_now})"
    );
    let tor = result.expect("the adder did not return after its closure was dropped (hang)");
    assert_eq!(
        tor, 0,
        "a closure dropped unrun did not end the wait with null"
    );
    assert!(
        b106_seen(&seen, "add").is_empty(),
        "addTorrent ran: {seen:?}"
    );
});

// T6: a caller off the session thread that holds the session lock runs the add inline (waiting for the session thread
// there could deadlock with a session-thread closure that waits for the lock). Passes before and after the fix.
TEST_F!(
    SessionTest,
    bug106_caller_holding_the_lock_runs_inline,
    |this| {
        let sp = this.session() as *const tr_session as usize;
        let _turn = B106_TURN.lock().unwrap_or_else(|e| e.into_inner());
        b106_start(sp, "");
        let tor = {
            // SAFETY: sp is the live session of the test (raw-receiver guard, no reference formed).
            let _l = unsafe { tr_session::unique_lock(sp as *const tr_session) };
            b106_add(sp, 60)
        };
        let seen = b106_stop();
        assert!(!tor.is_null());
        assert_eq!(
            b106_seen(&seen, "add"),
            vec![(Some(false), true)],
            "addTorrent did not run inline on the caller under its lock"
        );
    }
);
