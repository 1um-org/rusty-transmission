// BUG-98 regression tests (A106, design docs/audit/batches/A106/BUG-98-design.md sec. 4). Not translated from upstream; no
// line format, no ledger row. EvTimer's own state (flags, interval, callback) is written by a caller thread (start, stop,
// the setters) while the loop thread of the timer's base runs handleTimer.
//
// The loop is the real one: `tr_session_thread::create` runs it on its own thread L; the case thread M owns the timers.
// Callbacks capture only atomics and Arcs (Send); S3 and S4 reach the timer through its root pointer in two `unsafe`
// blocks (each with its SAFETY line).
// - R98a (flags): M toggles interval / stop / start of a repeating timer while L fires it.
// - R98b (callback): M replaces the callback while L fires it; every closure is dropped exactly once.
// - R98c (lost start, deterministic): a start whose arm is followed by a fire before the is_running_ store (per-timer
//   `cfg(test)` hold, `Bridge::set_start_hold_for_test`) must leave the timer startable.
// - R98d (drop while the callback runs on L): the handle's drop waits in its disarm before it rebuilds the Box.
// - S3 (code review): a callback that restarts its own timer while the handle's drop waits for it must not leave the
//   entry armed (per-timer `cfg(test)` points "dying", after the drop's `dying_` store, and "drop", after its disarm).
// - S4 (code review): an off-thread set_repeating(false) racing a fire must leave a timer that stop() stops (hold "apply").
// R98a, R98b and R98d show their failure on the base only under Miri (scripts/miri.sh, SB and MIRI_TREE=1); natively
// they pass on the base too. R98c, S3 and S4 fail natively on the base (S2, R98a's post-stop assert, passes on it).
use super::rw31f_golden::loop_cases::{deadline_ms, watchdog};
use crate::session_thread::tr_session_thread;
use crate::shim::time::milliseconds;
use crate::timer::{Timer, TimerMaker};
use crate::timer_ev::{Bridge, EvTimer, EvTimerHandle, EvTimerMaker, IoGate};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

// rounds of the owner-thread loops: native 2000, Miri 20 (its detector flags any unordered pair seen in the run)
const ROUNDS: usize = if cfg!(miri) { 20 } else { 2000 };
const PAUSE_EVERY: usize = if cfg!(miri) { 2 } else { 10 };
// Miri runs the loop thread far slower than native
const SLOW: u64 = if cfg!(miri) { 40 } else { 1 };

fn limit(msec: u64) -> Duration {
    deadline_ms(msec * SLOW)
}
fn new_session_thread() -> Box<dyn tr_session_thread> {
    <dyn tr_session_thread>::create().expect("tr_session_thread::create")
}
fn wait_for(msec: u64, mut test: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + limit(msec);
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
fn new_gate() -> IoGate {
    Arc::new((Mutex::new(false), Condvar::new()))
}
fn open_gate(gate: &IoGate) {
    let (m, cv) = &**gate;
    *m.lock().unwrap() = true;
    cv.notify_all();
}
fn wait_gate(gate: &IoGate) {
    let (m, cv) = &**gate;
    let _ = cv
        .wait_timeout_while(m.lock().unwrap(), Duration::from_secs(30), |open| !*open)
        .unwrap();
}

/// Counts its own drops.
struct DropCounter(Arc<AtomicUsize>);
impl Drop for DropCounter {
    fn drop(&mut self) {
        self.0.fetch_add(1, SeqCst);
    }
}

// R98a: flags and interval written by M (set_interval -> applyChanges -> stop/start, stop, start) while L fires the timer
#[test]
fn r98a_flag_writes_from_the_owner_thread_while_the_loop_fires() {
    watchdog("R98a", limit(60_000), || {
        let mut st = new_session_thread();
        let fires = Arc::new(AtomicUsize::new(0));
        let mut t = EvTimerHandle::new(st.event_base());
        let f = Arc::clone(&fires);
        t.set_callback(Box::new(move || {
            f.fetch_add(1, SeqCst);
        }));
        t.start_repeating(milliseconds(1));
        for i in 0..ROUNDS {
            t.set_interval(milliseconds(if i % 2 == 0 { 2 } else { 1 }));
            if i % 7 == 0 {
                t.stop();
                t.start();
            }
            // every set_interval re-arms: let the timer fire now and then, so L and M overlap
            if i % PAUSE_EVERY == 0 {
                std::thread::sleep(Duration::from_millis(3));
            }
        }
        let seen = fires.load(SeqCst);
        assert!(seen > 0, "the timer never fired during the loop");
        // it still fires after the loop
        t.start();
        assert!(
            wait_for(5_000, || fires.load(SeqCst) > seen),
            "the timer stopped firing"
        );
        // stop has taken effect when it returns: not running, and no fire afterwards
        t.stop();
        assert!(
            !t.is_running_for_test(),
            "isRunning() after the final stop()"
        );
        let at_stop = fires.load(SeqCst);
        std::thread::sleep(Duration::from_millis(50) * SLOW as u32);
        assert_eq!(fires.load(SeqCst), at_stop, "a fire after stop() returned");
        drop(t);
        drop(st);
    });
}

// R98b: the callback is replaced by M while L takes it out, runs it and puts it back; no closure is dropped twice or lost
#[test]
fn r98b_set_callback_from_the_owner_thread_while_the_loop_fires() {
    watchdog("R98b", limit(60_000), || {
        let mut st = new_session_thread();
        let maker = EvTimerMaker::new(st.event_base());
        let fires = Arc::new(AtomicUsize::new(0));
        let drops = Arc::new(AtomicUsize::new(0));
        let mut t = maker.create().expect("EvTimerMaker::create");
        let mut made = 0;
        let mut set = |t: &mut Box<dyn Timer>| {
            let counter = DropCounter(Arc::clone(&drops));
            let f = Arc::clone(&fires);
            t.set_callback(Box::new(move || {
                let _keep = &counter;
                f.fetch_add(1, SeqCst);
            }));
            made += 1;
        };
        set(&mut t);
        t.start_repeating(milliseconds(1));
        for i in 0..ROUNDS {
            set(&mut t);
            if i % 50 == 0 {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        assert!(
            wait_for(5_000, || fires.load(SeqCst) > 0),
            "the timer never fired"
        );
        drop(t); // waits for a run of the callback on L
        assert_eq!(
            drops.load(SeqCst),
            made,
            "every closure is dropped exactly once"
        );
        drop(st);
    });
}

// R98c: a single shot fires on L between start's arm and its is_running_ store. The per-timer hold keeps M there until
// L's callback has run. Before the fix the store then marks the fired timer running with no deadline, and every later
// start is a no-op.
#[test]
fn r98c_a_fire_between_the_arm_and_the_running_store_does_not_lose_the_next_start() {
    watchdog("R98c", limit(60_000), || {
        let mut st = new_session_thread();
        let base = st.event_base();
        let gate = new_gate();
        let (tx, rx) = mpsc::channel::<()>();
        let fires = Arc::new(AtomicUsize::new(0));
        let mut t = EvTimerHandle::new(base);
        let f = Arc::clone(&fires);
        let g = Arc::clone(&gate);
        t.set_callback(Box::new(move || {
            f.fetch_add(1, SeqCst);
            open_gate(&g);
        }));
        let bridge = Bridge::for_base(base);
        bridge.set_start_hold_for_test(Some((t.id_for_test(), tx, Arc::clone(&gate))));
        t.start_single_shot(milliseconds(0)); // returns after L's callback opened the gate
        bridge.set_start_hold_for_test(None);
        assert!(rx.try_recv().is_ok(), "the hold was not reached");
        assert!(
            wait_for(5_000, || fires.load(SeqCst) == 1),
            "the first shot did not fire"
        );
        assert!(
            !t.is_running_for_test(),
            "a fired single shot is marked running"
        );
        // the second start must work
        t.start_single_shot(milliseconds(0));
        assert!(
            wait_for(2_000, || fires.load(SeqCst) == 2),
            "the second start_single_shot did not fire: the timer is stuck marked running"
        );
        drop(t);
        drop(st);
    });
}

// R98d: the callback runs on L and blocks. M drops the timer: the drop must wait in the disarm, with no &mut EvTimer
// alive while L still writes the timer, and the closure is dropped once, after the callback returned.
#[test]
fn r98d_drop_of_the_timer_waits_for_the_running_callback() {
    watchdog("R98d", limit(60_000), || {
        let mut st = new_session_thread();
        let maker = EvTimerMaker::new(st.event_base());
        let gate = new_gate();
        let opened = Arc::new(AtomicBool::new(false));
        let drops = Arc::new(AtomicUsize::new(0));
        let (tx, rx) = mpsc::channel::<()>();
        let mut t = maker.create().expect("EvTimerMaker::create");
        {
            let counter = DropCounter(Arc::clone(&drops));
            let g = Arc::clone(&gate);
            let tx = Mutex::new(tx);
            t.set_callback(Box::new(move || {
                let _keep = &counter;
                let _ = tx.lock().unwrap().send(());
                wait_gate(&g);
            }));
        }
        t.start_single_shot(milliseconds(0));
        assert!(
            rx.recv_timeout(limit(5_000)).is_ok(),
            "the callback did not start"
        );
        let helper = {
            let gate = Arc::clone(&gate);
            let opened = Arc::clone(&opened);
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(50) * SLOW as u32);
                opened.store(true, SeqCst);
                open_gate(&gate);
            })
        };
        drop(t); // waits in the disarm until the callback returned
        assert!(
            opened.load(SeqCst),
            "the drop returned while the callback was still blocked"
        );
        assert_eq!(drops.load(SeqCst), 1, "the closure is dropped exactly once");
        helper.join().unwrap();
        drop(st);
    });
}

// S3: the callback runs on L, blocked. M drops the handle: its disarm waits. The callback then restarts its own timer
// (through the root pointer, as the self-restarting session timers do) and returns. The drop's disarm returns and the
// hold "drop" keeps M just before `Box::from_raw`. L must not run the restarted entry now: with it armed, handleTimer
// would run while M is about to hold `&mut EvTimer`.
#[test]
fn s3_a_restart_from_the_callback_during_the_drop_wait_does_not_leave_the_entry_armed() {
    watchdog("S3", limit(60_000), || {
        let mut st = new_session_thread();
        let base = st.event_base();
        let cb_gate = new_gate();
        let hold_gate = new_gate();
        let (in_tx, in_rx) = mpsc::channel::<()>();
        let (hold_tx, hold_rx) = mpsc::channel::<()>();
        let (dying_tx, dying_rx) = mpsc::channel::<()>();
        let dying_gate = new_gate();
        open_gate(&dying_gate); // "dying" only signals: its gate is open from the start
        let fires = Arc::new(AtomicUsize::new(0));
        let seen_at_hold = Arc::new(AtomicUsize::new(usize::MAX));
        let mut t = EvTimerHandle::new(base);
        let p = t.ptr_for_test();
        t.set_interval(milliseconds(0));
        {
            let f = Arc::clone(&fires);
            let g = Arc::clone(&cb_gate);
            let in_tx = Mutex::new(in_tx);
            t.set_callback(Box::new(move || {
                if f.fetch_add(1, SeqCst) == 0 {
                    let _ = in_tx.lock().unwrap().send(());
                    wait_gate(&g);
                    // SAFETY: the handle's drop waits in its disarm for this callback, so the timer is live here.
                    unsafe { (*(p as *const EvTimer)).start() };
                }
            }));
        }
        let bridge = Bridge::for_base(base);
        bridge.set_hold_at_for_test(
            "drop",
            Some((t.id_for_test(), hold_tx, Arc::clone(&hold_gate))),
        );
        bridge.set_hold_at_for_test("dying", Some((t.id_for_test(), dying_tx, dying_gate)));
        t.start_single_shot(milliseconds(0));
        assert!(
            in_rx.recv_timeout(limit(5_000)).is_ok(),
            "the callback did not start"
        );
        let helper = {
            let (cb_gate, hold_gate) = (Arc::clone(&cb_gate), Arc::clone(&hold_gate));
            let (fires, seen) = (Arc::clone(&fires), Arc::clone(&seen_at_hold));
            std::thread::spawn(move || {
                // M has stored dying_ (the signal; a base without the fix has no such point and the wait times out),
                // and is in the drop's disarm shortly after
                let _ = dying_rx.recv_timeout(limit(5_000));
                std::thread::sleep(Duration::from_millis(100) * SLOW as u32);
                open_gate(&cb_gate);
                let reached = hold_rx.recv_timeout(limit(5_000)).is_ok();
                // L has had its chance to run a restarted entry while M is between its disarm and the Box
                std::thread::sleep(Duration::from_millis(150) * SLOW as u32);
                seen.store(
                    if reached {
                        fires.load(SeqCst)
                    } else {
                        usize::MAX - 1
                    },
                    SeqCst,
                );
                open_gate(&hold_gate);
            })
        };
        drop(t);
        helper.join().unwrap();
        bridge.set_hold_at_for_test("drop", None);
        bridge.set_hold_at_for_test("dying", None);
        assert_ne!(
            seen_at_hold.load(SeqCst),
            usize::MAX - 1,
            "the hold was not reached"
        );
        assert_eq!(
            seen_at_hold.load(SeqCst),
            1,
            "the loop ran the restarted timer while the drop was past its disarm"
        );
        drop(st);
    });
}

// S4: a repeating timer is armed. M's set_repeating(false) stores the flag and is held before it reads is_running_;
// L fires the timer meanwhile, and handleTimer stores is_running_ = false. When M goes on, stop() must still stop the
// timer: before the fix applyChanges saw "not running", left the armed repeat alone, and stop() returned early.
#[test]
fn s4_set_repeating_false_racing_a_fire_leaves_a_timer_that_stop_stops() {
    watchdog("S4", limit(60_000), || {
        let mut st = new_session_thread();
        let base = st.event_base();
        let gate = new_gate();
        let (tx, rx) = mpsc::channel::<()>();
        let fires = Arc::new(AtomicUsize::new(0));
        let mut t = EvTimerHandle::new(base);
        let f = Arc::clone(&fires);
        t.set_callback(Box::new(move || {
            f.fetch_add(1, SeqCst);
        }));
        t.start_repeating(milliseconds(1));
        assert!(
            wait_for(5_000, || fires.load(SeqCst) > 0),
            "the timer never fired"
        );
        let bridge = Bridge::for_base(base);
        bridge.set_hold_at_for_test("apply", Some((t.id_for_test(), tx, Arc::clone(&gate))));
        let p = t.ptr_for_test();
        let setter = std::thread::spawn(move || {
            // SAFETY: the handle outlives the join below, and the timer's state is atomic.
            unsafe { (*(p as *const EvTimer)).set_repeating(false) };
        });
        assert!(
            rx.recv_timeout(limit(5_000)).is_ok(),
            "the hold was not reached"
        );
        let seen = fires.load(SeqCst);
        // a fire after the flag store: handleTimer sets is_running_ to the new is_repeating_ (false)
        let fired = wait_for(5_000, || fires.load(SeqCst) > seen);
        open_gate(&gate);
        setter.join().unwrap();
        bridge.set_hold_at_for_test("apply", None);
        assert!(fired, "no fire while the setter was held");
        t.stop();
        let at_stop = fires.load(SeqCst);
        std::thread::sleep(Duration::from_millis(50) * SLOW as u32);
        assert_eq!(
            fires.load(SeqCst),
            at_stop,
            "the timer fires on after stop() returned"
        );
        drop(t);
        drop(st);
    });
}
