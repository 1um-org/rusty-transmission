// RW-19d regression tests (A106, worker 107-C19d; not translated from upstream, no line format, no ledger row).
// H1: the incomplete-dir and blocklist wrappers form their `&mut tr_session` only while the session lock is held (a
//     test-only hook at the call records whether the calling thread holds the lock). Fails before RW-19d, passes after.
// N1: `clamp` hammered from another thread while the session thread runs the edited unlocked paths. Behaviour and
//     deadlock evidence only: neither a native run nor ASan can see aliasing (no invalid memory). Passes before and after.
use super::test_fixtures::*;
use crate::session::*;
use crate::session_thread::SessionLoops;
use crate::shim::gtest::*;
use crate::transmission::*;
use crate::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Duration;

// Runs `f` on the session thread and returns its result (copy of rw19c_regress.rs rw19c_on_s, longer timeout).
fn rw19d_on_s<T: Send + 'static>(s: *mut tr_session, f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = std::sync::mpsc::channel::<T>();
    let sp = s as usize;
    // SAFETY: s is the live session of the test; the call blocks on rx below until the closure has run.
    unsafe {
        tr_session::run_in_session_thread(
            sp as *mut tr_session,
            move || {
                let _ = tx.send(f());
            },
            (),
        )
    };
    rx.recv_timeout(Duration::from_secs(60))
        .expect("session thread did not run the closure")
}

fn rw19d_tr_ptr(s: &SessionTest) -> *mut tr_session {
    s.session() as *const tr_session as *mut tr_session
}

// The session H1 watches (0: none) and what the hook saw there: (site, lock held by the calling thread).
static RW19D_TARGET: AtomicUsize = AtomicUsize::new(0);
static RW19D_SEEN: Mutex<Vec<(&'static str, bool)>> = Mutex::new(Vec::new());

fn rw19d_record(site: &'static str, session: *mut tr_session) {
    let addr = session as usize;
    if addr != RW19D_TARGET.load(Ordering::SeqCst) {
        return;
    }
    let held = SessionLoops::session_mutex(addr)
        .map(|m| m.held_by_current_thread())
        .unwrap_or(false);
    RW19D_SEEN.lock().unwrap().push((site, held));
}

// H1: tr_sessionSetIncompleteDirEnabled and tr_blocklistSetEnabled, called on the session thread (their contract), form the
// whole-session `&mut` only with the session lock held, and the values read back.
TEST_F!(SessionTest, rw19d_h1_wrappers_form_mut_under_lock, |this| {
    let s = rw19d_tr_ptr(this);
    let sp = s as usize;
    RW19D_SEEN.lock().unwrap().clear();
    RW19D_TARGET.store(sp, Ordering::SeqCst);
    *RW19D_HOOK.lock().unwrap() = Some(rw19d_record);
    let got = rw19d_on_s(s, move || {
        let s = sp as *mut tr_session;
        // SAFETY: s is the live session of the test, used on its own thread (the wrappers' contract).
        unsafe {
            tr_sessionSetIncompleteDirEnabled(s, true);
            tr_blocklistSetEnabled(s, true);
            let on = (
                tr_sessionIsIncompleteDirEnabled(&*s),
                tr_blocklistIsEnabled(&*s),
            );
            tr_sessionSetIncompleteDirEnabled(s, false);
            tr_blocklistSetEnabled(s, false);
            (
                on,
                (
                    tr_sessionIsIncompleteDirEnabled(&*s),
                    tr_blocklistIsEnabled(&*s),
                ),
            )
        }
    });
    *RW19D_HOOK.lock().unwrap() = None;
    RW19D_TARGET.store(0, Ordering::SeqCst);
    let seen = RW19D_SEEN.lock().unwrap().clone();
    EXPECT_EQ!(((true, true), (false, false)), got);
    EXPECT_EQ!(
        vec![
            ("incomplete_dir", true),
            ("blocklist", true),
            ("incomplete_dir", true),
            ("blocklist", true)
        ],
        seen
    );
});

// N1: a thread calls clamp 2000 times (lock, then a field-place read of torrents_) while the session thread loops over the
// alt-speed toggle (update_bandwidth), the save and queue timers, and the two wrappers. Ends within 60 s, and the values read back.
TEST_F!(
    SessionTest,
    rw19d_n1_clamp_hammer_vs_unlocked_session_paths,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        ASSERT_TRUE!(!tor.is_null());
        // SAFETY: tor is the live torrent the fixture just created.
        let id = unsafe { (*tor).id() };
        let s = rw19d_tr_ptr(this);
        let sp = s as usize;
        let (tx, rx) = std::sync::mpsc::channel::<usize>();
        let hammer = std::thread::spawn(move || {
            let m = tr_session__WebMediator::new(sp as *mut tr_session);
            let mut n = 0usize;
            for _ in 0..2000 {
                n += m.clamp(id, 1);
            }
            let _ = tx.send(n);
        });
        let got = rw19d_on_s(s, move || {
            let s = sp as *mut tr_session;
            // SAFETY: s is the live session of the test, used on its own thread (the contract of each call below).
            unsafe {
                {
                    // the session lock first, so no `&mut` over the whole session exists unlocked while clamp runs
                    let _l = tr_session::unique_lock(s);
                    tr_sessionSetAltSpeed_KBps(&mut *s, TR_UP, 77);
                }
                for i in 0..50 {
                    tr_sessionUseAltSpeed(s, i % 2 == 0);
                    tr_session::on_save_timer(s);
                    tr_session::on_queue_timer(s);
                    tr_sessionSetIncompleteDirEnabled(s, i % 2 == 0);
                    tr_blocklistSetEnabled(s, i % 2 == 0);
                }
                tr_sessionUseAltSpeed(s, true);
                tr_blocklistSetEnabled(s, true);
                (
                    tr_sessionUsesAltSpeed(&*s),
                    (*s).top_bandwidth_.is_limited(TR_UP),
                    tr_sessionGetAltSpeed_KBps(&*s, TR_UP),
                    tr_blocklistIsEnabled(&*s),
                )
            }
        });
        let n = rx
            .recv_timeout(Duration::from_secs(60))
            .expect("clamp hammer did not finish (deadlock?)");
        hammer.join().unwrap();
        EXPECT_EQ!((true, true, 77usize, true), got);
        EXPECT_TRUE!(n <= 2000);
    }
);
