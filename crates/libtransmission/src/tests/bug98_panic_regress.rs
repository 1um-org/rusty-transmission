// BUG-98 follow-up (V98): a timer callback that panics. Not translated from upstream; no line format, no ledger row.
// The loop does not catch a panic of a timer callback (ev_loop.rs `call` has no catch_unwind; only the fd fan-out in
// `run_loop` catches and re-raises), so it unwinds out of handleTimer and kills the session thread L, whose panic is
// propagated by the session thread's destructor. The timer is owned by the case thread M and is dropped afterwards.
// handleTimer must leave `running_alive_` null on that unwind: EvTimer::drop reads it, and a pointer to the dead stack
// flag is a dangling reference plus a write through it into the dead frame (Miri: SB and MIRI_TREE=1; natively it passes on the base).
use super::rw31f_golden::loop_cases::{deadline_ms, watchdog};
use crate::session_thread::tr_session_thread;
use crate::shim::time::milliseconds;
use crate::timer::{Timer, TimerMaker};
use crate::timer_ev::{EvTimerHandle, EvTimerMaker};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::Arc;
use std::time::{Duration, Instant};

const SLOW: u64 = if cfg!(miri) { 40 } else { 1 };

fn wait_for(msec: u64, mut test: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + deadline_ms(msec * SLOW);
    loop {
        if test() {
            return true;
        }
        if Instant::now() > end {
            return false;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

// P98a: the callback panics on L; M drops the timer after the unwind, then the session thread (whose drop re-raises L's panic)
#[test]
fn p98a_drop_of_a_timer_whose_callback_panicked() {
    watchdog("P98a", deadline_ms(120_000 * SLOW), || {
        let mut st = <dyn tr_session_thread>::create().expect("tr_session_thread::create");
        let maker = EvTimerMaker::new(st.event_base());
        let started = Arc::new(AtomicBool::new(false));
        let mut t = maker.create().expect("EvTimerMaker::create");
        let s = Arc::clone(&started);
        t.set_callback(Box::new(move || {
            s.store(true, SeqCst);
            panic!("bug98_panic_regress: the timer callback panics");
        }));
        t.start_single_shot(milliseconds(0));
        assert!(
            wait_for(10_000, || started.load(SeqCst)),
            "the callback did not run"
        );
        // the drop waits in its disarm until the unwinding L has left the callback; the frame of handleTimer is gone then
        drop(t);
        // the session thread died of the panic: its destructor re-raises it (an unwind, no crash signal)
        let dropped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || drop(st)));
        assert!(
            dropped.is_err(),
            "the session thread's panic is propagated by its destructor"
        );
    });
}

// P98b: the same with the handle type directly. It repeats P98a's path, not a second mechanism: `EvTimerMaker::create` returns a boxed
// `EvTimerHandle` (timer_ev.rs `create`), so both tests drop the same type after the same panic (V98 S5); kept as a second witness.
#[test]
fn p98b_handle_drop_after_a_panicking_callback() {
    watchdog("P98b", deadline_ms(120_000 * SLOW), || {
        let mut st = <dyn tr_session_thread>::create().expect("tr_session_thread::create");
        let started = Arc::new(AtomicBool::new(false));
        let mut t = EvTimerHandle::new(st.event_base());
        let s = Arc::clone(&started);
        t.set_callback(Box::new(move || {
            s.store(true, SeqCst);
            panic!("bug98_panic_regress: the timer callback panics");
        }));
        t.start_single_shot(milliseconds(0));
        assert!(
            wait_for(10_000, || started.load(SeqCst)),
            "the callback did not run"
        );
        drop(t);
        let dropped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || drop(st)));
        assert!(
            dropped.is_err(),
            "the session thread's panic is propagated by its destructor"
        );
    });
}
