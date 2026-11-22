// BUG-100 (cell A106; not translated from upstream; no line format, no ledger row): tr_sessionClose frees the session
// field by field (DEV session.618) instead of `drop(Box::from_raw(session))`. Design:
// docs/audit/batches/A106/BUG-100-101-102-drop-design.md sec. 7, review BUG-100-101-102-drop-review.md; T2 redesigned
// for the BUG-102 closed flag (BUG-100-note.md).
// - T1: what the Box drop glue does today when a field's drop panics (the behaviour the per-field form keeps).
// - T0: the one field list (with_tr_session_fields!) names every field of tr_session in declaration order.
// - T2: a panicking session-thread join (the session_thread_ field) still releases config_dir_lock_ and frees the
//   session; the panic comes back from tr_sessionClose.
// - T3: a second panicking field aborts the process, as the glue does (a panic while unwinding); run in a child process.
// - T1b: the same two-panic case on a plain Box (the glue), in a child process: the behaviour T3 must equal.
// T2, T3 and T1b are Linux only (container: a panic on the session thread; T3 and T1b abort a child process).
#![cfg_attr(not(target_os = "linux"), allow(unused_imports, dead_code))]
use super::test_fixtures::*;
use crate::config_dir_lock::*;
use crate::session::*;
use crate::session_thread::*;
use crate::shim::gtest::*;
use crate::shim::time::*;
use crate::shim::*;
use crate::timer::*;
use crate::timer_ev::*;
use crate::TEST_F;
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc};
use std::time::Duration;

// T1 (passes on the base and after; it pins the behaviour BUG-100 keeps): when one field's drop panics, the drop glue
// of a Box still drops the remaining fields, frees the allocation and lets the panic continue. "Freed" is shown by
// LeakSanitizer in the container ASan run (a leaked Box is a leak report); here the field drops are counted.
struct Counted(Arc<AtomicUsize>);
impl Drop for Counted {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}
struct Panics;
impl Drop for Panics {
    fn drop(&mut self) {
        panic!("bug100-T1");
    }
}
#[allow(dead_code)]
struct ThreeFields {
    a: Counted,
    p: Panics,
    b: Counted,
}

#[test]
fn bug100_box_drop_keeps_dropping_after_a_panicking_field() {
    let n = Arc::new(AtomicUsize::new(0));
    let boxed = Box::new(ThreeFields {
        a: Counted(n.clone()),
        p: Panics,
        b: Counted(n.clone()),
    });
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || drop(boxed)));
    let payload = r.expect_err("the panicking field's drop did not reach the caller");
    assert_eq!(payload.downcast_ref::<&str>().copied(), Some("bug100-T1"));
    assert_eq!(
        n.load(Ordering::SeqCst),
        2,
        "the fields before and after the panicking one were not both dropped"
    );
}

// T0: the field list in session.rs (with_tr_session_fields!) is exactly tr_session's fields in declaration order. The
// compiler checks that every field is listed once (the exhaustive guard); this checks the order, from the source text.
// Fails on the base: there is no list (the session is freed by `drop(Box::from_raw(session))`).
fn struct_fields(src: &str) -> Vec<String> {
    let start = src
        .find("\npub struct tr_session {")
        .expect("pub struct tr_session not found");
    let body = &src[start..];
    let body = &body[body.find('\n').unwrap() + 1..];
    let body = &body[..body.find("\n}").expect("end of struct tr_session")];
    body.lines()
        .filter_map(|l| l.strip_prefix("    pub "))
        .map(|l| l[..l.find(':').unwrap()].to_string())
        .collect()
}
fn listed_fields(src: &str) -> Vec<String> {
    let Some(start) = src.find("macro_rules! with_tr_session_fields") else {
        return Vec::new();
    };
    let body = &src[start..];
    let body = &body[body.find("$m!(($($a)*)").expect("list head") + "$m!(($($a)*)".len()..];
    let body = &body[..body.find(')').expect("list end")];
    body.split_whitespace().map(str::to_string).collect()
}

#[test]
fn bug100_field_list_is_the_struct_declaration_order() {
    let src = include_str!("../session.rs");
    let declared = struct_fields(src);
    assert_eq!(
        declared.len(),
        54,
        "tr_session's field count changed: {declared:?}"
    );
    assert_eq!(
        listed_fields(src),
        declared,
        "with_tr_session_fields! is missing or does not list tr_session's fields in declaration order"
    );
}

// Child-process helper for T1b and T3 (Linux only: the child aborts, and a host abort would open a crash report on the
// macOS screen). The parent re-runs this test binary with the one test selected (`--exact`) and BUG100_ABORT_CHILD set;
// the child runs the case, and the parent asserts that the child died of SIGABRT (not an unwinding exit: a filter that
// matches no test exits 0 and fails the assertion).
#[cfg(target_os = "linux")]
fn is_abort_child() -> bool {
    std::env::var_os("BUG100_ABORT_CHILD").is_some()
}

#[cfg(target_os = "linux")]
fn child_dies_of_sigabrt(test: &str) {
    use std::os::unix::process::ExitStatusExt;
    let status = std::process::Command::new(std::env::current_exe().expect("test binary path"))
        .args([test, "--exact", "--test-threads=1"])
        .env("BUG100_ABORT_CHILD", "1")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .expect("child process");
    assert_eq!(
        status.signal(),
        Some(6),
        "the child did not die of SIGABRT: {status:?}"
    );
}

// T1b (passes on the base and after; Linux): a Box whose second field drop panics while the first panic unwinds aborts
// the process (SIGABRT): "panic in a destructor during cleanup". T3 asserts that tr_sessionClose does the same.
#[cfg(target_os = "linux")]
struct TwoPanics;
#[cfg(target_os = "linux")]
impl Drop for TwoPanics {
    fn drop(&mut self) {
        panic!("bug100-T1b");
    }
}
#[cfg(target_os = "linux")]
#[allow(dead_code)]
struct PanickingPair {
    a: TwoPanics,
    b: TwoPanics,
}

#[cfg(target_os = "linux")]
#[test]
fn bug100_box_drop_aborts_on_a_second_panicking_field() {
    if is_abort_child() {
        let boxed = Box::new(PanickingPair {
            a: TwoPanics,
            b: TwoPanics,
        });
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || drop(boxed)));
        // not reached: the second panic during the unwind aborted
        std::process::exit(0);
    }
    child_dies_of_sigabrt(
        "tests::bug100_regress::bug100_box_drop_aborts_on_a_second_panicking_field",
    );
}

// T2/T3 helpers. A repeating 1 ms timer on the session's event base (the loop's own timers are not gated by the session
// loop registry, which refuses every post after the close guard: BUG-102 closed flag, session_thread.017). Once `go` is
// set (by hook H1, after the close promise) the callback drops its own timer (BUG-83: freed after the callback returns,
// so nothing points into the unwound handleTimer frame), tells H1, and panics on the session thread. The closer's drop of
// session_thread_ then joins a panicked thread and re-raises its panic.
#[cfg(target_os = "linux")]
thread_local! {
    static PANIC_TIMER: RefCell<Option<Box<dyn Timer>>> = const { RefCell::new(None) };
}

#[cfg(target_os = "linux")]
fn arm_session_thread_panic(
    session: *mut tr_session,
    go: Arc<AtomicBool>,
    fired: mpsc::Sender<()>,
) {
    let (ack_tx, ack_rx) = mpsc::channel::<()>();
    let addr = session as usize;
    // SAFETY: session is the live session of the fixture; the closure runs on its session thread and touches no session
    // memory (the base is found by address in the session loop registry)
    unsafe {
        tr_session::run_in_session_thread(
            session,
            move || {
                let mut fired = Some(fired);
                let mut t = EvTimerMaker::new(SessionLoops::event_base(addr))
                    .create__2(Box::new(move || {
                        if go.load(Ordering::SeqCst) {
                            PANIC_TIMER.with(|slot| drop(slot.borrow_mut().take()));
                            if let Some(tx) = fired.take() {
                                let _ = tx.send(());
                            }
                            panic!("bug100-T2");
                        }
                    }))
                    .expect("timer on the session's base");
                t.start_repeating(milliseconds(1));
                PANIC_TIMER.with(|slot| *slot.borrow_mut() = Some(t));
                let _ = ack_tx.send(());
            },
            (),
        )
    };
    ack_rx
        .recv_timeout(Duration::from_secs(10))
        .expect("session thread did not arm the timer");
}

// the placeholder that mem::replace leaves in timer_maker_ until the wrapper is stored; makes no timers
#[cfg(target_os = "linux")]
struct NoTimerMaker;
#[cfg(target_os = "linux")]
impl TimerMaker for NoTimerMaker {
    fn create(&self) -> Option<Box<dyn Timer>> {
        None
    }
}

// T3: wraps the session's timer maker; its drop (field 48, before session_thread_) frees the maker and then panics.
#[cfg(target_os = "linux")]
struct PanicOnDropTimerMaker {
    inner: Option<Box<dyn TimerMaker>>,
}
#[cfg(target_os = "linux")]
impl TimerMaker for PanicOnDropTimerMaker {
    fn create(&self) -> Option<Box<dyn Timer>> {
        self.inner.as_ref().and_then(|m| m.create())
    }
}
#[cfg(target_os = "linux")]
impl Drop for PanicOnDropTimerMaker {
    fn drop(&mut self) {
        drop(self.inner.take());
        panic!("bug100-T3-maker");
    }
}

// Closes on a helper thread with a bound (a hang is a failure, not a stuck run) and returns the panic payload, if any.
#[cfg(target_os = "linux")]
fn close_catching(session: *mut tr_session) -> Result<(), String> {
    let sp = SessionPtr::new(session);
    let (tx, rx) = mpsc::channel::<Result<(), String>>();
    let closer = std::thread::spawn(move || {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            // SAFETY: the session is live and this is not the session thread
            unsafe { tr_sessionClose(sp.get(), 1) }
        }));
        let _ = tx.send(r.map_err(|p| {
            p.downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| p.downcast_ref::<String>().cloned())
                .unwrap_or_default()
        }));
    });
    // expected about 6 s: the closer's session_thread_ drop waits up to 5 s (Deadline) for the panicked loop
    let r = rx
        .recv_timeout(Duration::from_secs(60))
        .expect("tr_sessionClose hung after the session thread panicked");
    closer.join().unwrap();
    r
}

// Registers H1: sets `go`, then waits until the session thread is panicking, so the panic precedes the closer's
// session_thread_ drop (deterministic). Returns whether the timer fired.
#[cfg(target_os = "linux")]
fn hook_go(
    session: *mut tr_session,
    go: Arc<AtomicBool>,
    fired_rx: mpsc::Receiver<()>,
) -> Arc<AtomicBool> {
    let saw = Arc::new(AtomicBool::new(false));
    let saw2 = saw.clone();
    close_hooks::set(session as usize, move || {
        go.store(true, Ordering::SeqCst);
        if fired_rx.recv_timeout(Duration::from_secs(10)).is_ok() {
            saw2.store(true, Ordering::SeqCst);
        }
    });
    saw
}

// T2 (passes on the base: the glue keeps dropping; kills the mutation "per-field drops without catch_unwind", where
// session_thread_'s panic stops the drops before config_dir_lock_, the lock stays held, and the session leaks).
TEST_F!(
    #[cfg(target_os = "linux")]
    SessionTest,
    bug100_close_with_panicking_session_thread_releases_config_dir_lock,
    |this| {
        let session = this.session_;
        this.session_ = std::ptr::null_mut();
        let config_dir = this.base.sandboxDir();
        assert!(
            tr_configDirIsContended(&config_dir),
            "the live session does not hold its config dir lock"
        );
        let go = Arc::new(AtomicBool::new(false));
        let (fired_tx, fired_rx) = mpsc::channel::<()>();
        arm_session_thread_panic(session, go.clone(), fired_tx);
        let saw = hook_go(session, go, fired_rx);
        let r = close_catching(session);
        assert!(
            saw.load(Ordering::SeqCst),
            "the session thread did not panic after the close promise"
        );
        assert_eq!(
            r,
            Err("bug100-T2".to_string()),
            "the session thread's panic did not come back from tr_sessionClose"
        );
        assert!(
            !tr_configDirIsContended(&config_dir),
            "config_dir_lock_ was not released after the panicking session_thread_ drop"
        );
    }
);

// T3 (passes on the base, where the glue aborts, and after; fails on a catch-and-discard): the first panic
// (timer_maker_, field 48) is followed by the second (session_thread_'s join, field 49) while the first is still being
// handled, and the process aborts (SIGABRT), as the Box drop glue does (T1b). The case runs in a child process.
TEST_F!(
    #[cfg(target_os = "linux")]
    SessionTest,
    bug100_second_panicking_field_aborts,
    |this| {
        if !is_abort_child() {
            child_dies_of_sigabrt(
                "tests::bug100_regress::SessionTest_bug100_second_panicking_field_aborts",
            );
            return;
        }
        let session = this.session_;
        this.session_ = std::ptr::null_mut();
        let sp = SessionPtr::new(session);
        let (ack_tx, ack_rx) = mpsc::channel::<()>();
        // SAFETY: session is the live session of the fixture; the closure runs on its session thread
        unsafe {
            tr_session::run_in_session_thread(
                session,
                move || {
                    // SAFETY: on the session thread, the only user of timer_maker_ (the test thread waits on ack_rx),
                    // with the live session; mem::replace keeps a valid owned Box in the field at every step; the old
                    // maker moves into the wrapper whole (its heap object keeps its address, which tr_peerMgr holds)
                    unsafe {
                        let tm = &mut (*sp.get()).timer_maker_;
                        let inner = std::mem::replace(tm, Box::new(NoTimerMaker));
                        *tm = Box::new(PanicOnDropTimerMaker { inner: Some(inner) });
                    }
                    let _ = ack_tx.send(());
                },
                (),
            )
        };
        ack_rx
            .recv_timeout(Duration::from_secs(10))
            .expect("session thread did not run the closure");
        let go = Arc::new(AtomicBool::new(false));
        let (fired_tx, fired_rx) = mpsc::channel::<()>();
        arm_session_thread_panic(session, go.clone(), fired_tx);
        let _saw = hook_go(session, go, fired_rx);
        // the second panic aborts inside tr_sessionClose: nothing below runs in the child
        let r = close_catching(session);
        panic!(
            "tr_sessionClose returned ({r:?}) instead of aborting on the second panicking field"
        );
    }
);
