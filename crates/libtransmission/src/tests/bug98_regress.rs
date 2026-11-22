// BUG-98 regression tests (A106, design docs/audit/batches/A106/BUG-98-design.md sec. 4). Not translated from upstream; no
// line format, no ledger row. EvTimer's own state (flags, interval, callback) is written by a caller thread (start, stop,
// the setters) while the loop thread of the timer's base runs handleTimer.
//
// The loop is the real one: `tr_session_thread::create` runs it on its own thread L; the case thread M owns the timers.
// Callbacks capture only atomics and Arcs (Send), so this file has no `unsafe`.
// - R98a (flags): M toggles interval / stop / start of a repeating timer while L fires it.
// - R98b (callback): M replaces the callback while L fires it; every closure is dropped exactly once.
// - R98c (lost start, deterministic): a start whose arm is followed by a fire before the is_running_ store (per-timer
//   `cfg(test)` hold, `Bridge::set_start_hold_for_test`) must leave the timer startable.
// - R98d (drop while the callback runs on L): the handle's drop waits in its disarm before it rebuilds the Box.
// R98a, R98b and R98d show their failure on the base only under Miri (scripts/miri.sh, SB and MIRI_TREE=1); natively
// they pass on the base too. R98c fails natively on the base.
use super::rw31f_golden::loop_cases::{deadline_ms, watchdog};
use crate::session_thread::tr_session_thread;
use crate::shim::time::milliseconds;
use crate::timer::{Timer, TimerMaker};
use crate::timer_ev::{Bridge, EvTimerHandle, EvTimerMaker, IoGate};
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
        let maker = EvTimerMaker::new(st.event_base());
        let fires = Arc::new(AtomicUsize::new(0));
        let mut t = maker.create().expect("EvTimerMaker::create");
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
