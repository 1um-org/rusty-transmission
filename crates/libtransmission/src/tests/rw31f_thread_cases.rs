// RW-31f S0 golden cases T1-T9 (D-697, D-10600; design docs/audit/batches/C100/RW-31f-design.md sec. 3.2): the session
// thread (session_thread.rs: queue, run, the two loops of session_thread_func, Drop's loopexit / Deadline / second
// loopexit / join) and the timer_ev bridge on its base (EvTimerMaker timers and FdWatch watches started from other
// threads). Written and passing on the old driver first; the Rust loop must pass them unmodified. This file never
// changes (no libevent name is used here). 2026-11-22: T6-T9 changed once by OWNER ruling HK-41 part b (test
// tolerance, not loop behaviour; T11 got only a comment there), and T8 once more by HK-41 part c (2026-11-22: 40 ms busy callback, median of 39
// intervals as the discriminator, 40th fire only a cap of 4 s x k), see docs/audit/batches/C100/HK-41-note.md. Each case runs on its own thread under `watchdog`; deadlines are scaled by
// TR_TEST_DEADLINE_SCALE (k). Mutation that kills each case: docs/audit/batches/C100/S0-goldens.md.
use super::loop_cases::{deadline_ms, drain, k, pair, wait_until, watchdog};
use crate::ev_loop::test_hooks;
use crate::session_thread::tr_session_thread;
use crate::shim::time::milliseconds;
use crate::shim::SendPtr;
use crate::timer::{Timer, TimerMaker};
use crate::timer_ev::{EvTimerMaker, FdWatch};
use std::cell::RefCell;
use std::io::Write;
use std::os::fd::AsRawFd;
use std::sync::{mpsc, Arc, Mutex};
use std::thread::ThreadId;
use std::time::{Duration, Instant};

/// The session thread object shared with the threads of a case. It is reached only through the Mutex, and the case
/// thread holds the last Arc (the queuing threads are joined and every queued closure has run or been dropped before
/// it), so Drop runs on the case thread, never on the session thread.
#[derive(Clone)]
struct Shared(Arc<Mutex<Box<dyn tr_session_thread>>>);
// SAFETY: see above: every access goes through the Mutex, and the object is dropped on the case thread that made it.
unsafe impl Send for Shared {}
impl Shared {
    fn new() -> Self {
        Shared(Arc::new(Mutex::new(new_session_thread())))
    }
    fn queue(&self, f: impl FnOnce() + Send + 'static) {
        self.0.lock().unwrap().queue(Box::new(f));
    }
}
fn new_session_thread() -> Box<dyn tr_session_thread> {
    <dyn tr_session_thread>::create().expect("tr_session_thread::create")
}

thread_local! {
    // timers made by closures on the session thread; dropped when that thread ends (after its second loop)
    static KEEP: RefCell<Vec<Box<dyn Timer>>> = const { RefCell::new(Vec::new()) };
}

type Log = Arc<Mutex<Vec<&'static str>>>;
fn push(log: &Log, what: &'static str) {
    log.lock().unwrap().push(what);
}
fn logged(log: &Log) -> Vec<&'static str> {
    log.lock().unwrap().clone()
}

// =====================================================================================================================

// T1: closures queued from 4 threads keep per-thread FIFO order and all run on the session thread
// (session_thread.rs queue 568-579, on_work_available 699-711)
#[test]
fn t1_queue_from_four_threads_keeps_per_thread_order_on_the_loop_thread() {
    watchdog("T1", deadline_ms(20_000), || {
        let st = Shared::new();
        let seen: Arc<Mutex<Vec<(usize, usize, ThreadId)>>> = Arc::new(Mutex::new(Vec::new()));
        // the first closure holds the loop until all 400 are queued, so they are taken in one batch
        let (gate_tx, gate_rx) = mpsc::channel::<()>();
        let (loop_tx, loop_rx) = mpsc::channel::<ThreadId>();
        let hold = deadline_ms(10_000);
        st.queue(move || {
            let _ = loop_tx.send(std::thread::current().id());
            let _ = gate_rx.recv_timeout(hold);
        });
        let loop_id = loop_rx
            .recv_timeout(deadline_ms(5_000))
            .expect("the first closure did not run");
        let queuers: Vec<_> = (0..4)
            .map(|i| {
                let (st, seen) = (st.clone(), Arc::clone(&seen));
                std::thread::spawn(move || {
                    for j in 0..100 {
                        let seen = Arc::clone(&seen);
                        st.queue(move || {
                            seen.lock()
                                .unwrap()
                                .push((i, j, std::thread::current().id()))
                        });
                    }
                    std::thread::current().id()
                })
            })
            .collect();
        let queuer_ids: Vec<ThreadId> = queuers.into_iter().map(|h| h.join().unwrap()).collect();
        gate_tx.send(()).unwrap();
        assert!(
            wait_until(deadline_ms(5_000), || seen.lock().unwrap().len() == 400),
            "not all 400 closures ran"
        );
        let seen = seen.lock().unwrap().clone();
        for i in 0..4 {
            let order: Vec<usize> = seen.iter().filter(|s| s.0 == i).map(|s| s.1).collect();
            assert_eq!(
                order,
                (0..100).collect::<Vec<_>>(),
                "FIFO order of thread {i}"
            );
        }
        assert!(
            seen.iter().all(|s| s.2 == loop_id),
            "a closure ran off the session thread"
        );
        assert_ne!(loop_id, std::thread::current().id());
        assert!(!queuer_ids.contains(&loop_id));
        drop(st);
    });
}

// T2: a closure running on the session thread queues B and arms a 0 ms timer: A, then B in the same pass (the work
// event is activated again from the loop thread, session_thread.rs:577), then the timer in the next round
#[test]
fn t2_closure_queued_from_the_loop_runs_before_a_zero_timer() {
    watchdog("T2", deadline_ms(20_000), || {
        let st = Shared::new();
        let base = SendPtr::new(st.0.lock().unwrap().event_base());
        let log: Log = Arc::new(Mutex::new(Vec::new()));
        let (st2, log2) = (st.clone(), Arc::clone(&log));
        st.queue(move || {
            push(&log2, "A");
            let mut t = EvTimerMaker::new(base.get())
                .create()
                .expect("EvTimerMaker::create");
            let log3 = Arc::clone(&log2);
            t.set_callback(Box::new(move || push(&log3, "timer")));
            t.start_single_shot(milliseconds(0));
            KEEP.with(|keep| keep.borrow_mut().push(t));
            let log4 = Arc::clone(&log2);
            st2.queue(move || push(&log4, "B"));
            drop(st2);
        });
        wait_until(deadline_ms(2_000), || log.lock().unwrap().len() >= 3);
        assert_eq!(logged(&log), ["A", "B", "timer"]);
        drop(st);
    });
}

// T3: Drop with 20 closures queued just before it: all run, in order, before Drop returns (the pending work event runs
// before the loopexit callback; on_work_available takes the whole queue, session_thread.rs:701)
#[test]
fn t3_drop_runs_closures_queued_just_before_it() {
    watchdog("T3", deadline_ms(20_000), || {
        let mut st = new_session_thread();
        let ran: Arc<Mutex<Vec<u32>>> = Arc::new(Mutex::new(Vec::new()));
        // the first closure holds the loop until the 20 are queued, so they wait in one batch
        let (gate_tx, gate_rx) = mpsc::channel::<()>();
        let hold = deadline_ms(10_000);
        st.queue(Box::new(move || {
            let _ = gate_rx.recv_timeout(hold);
        }));
        for i in 0..20 {
            let ran = Arc::clone(&ran);
            st.queue(Box::new(move || ran.lock().unwrap().push(i)));
        }
        gate_tx.send(()).unwrap();
        drop(st);
        assert_eq!(*ran.lock().unwrap(), (0..20).collect::<Vec<u32>>());
    });
}

// T4: the last queued closure arms a 30 ms one-shot timer; Drop returns only after it fired (the second loop,
// event_base_loop(evbase, 0), runs until no event is left, session_thread.rs:669)
#[test]
fn t4_drop_returns_after_a_timer_armed_by_the_last_closure() {
    watchdog("T4", deadline_ms(20_000), || {
        let mut st = new_session_thread();
        let base = SendPtr::new(st.event_base());
        let log: Log = Arc::new(Mutex::new(Vec::new()));
        for _ in 0..3 {
            let log = Arc::clone(&log);
            st.queue(Box::new(move || push(&log, "work")));
        }
        let log2 = Arc::clone(&log);
        st.queue(Box::new(move || {
            push(&log2, "arm");
            let mut t = EvTimerMaker::new(base.get())
                .create()
                .expect("EvTimerMaker::create");
            let log3 = Arc::clone(&log2);
            t.set_callback(Box::new(move || push(&log3, "timer")));
            t.start_single_shot(milliseconds(30));
            KEEP.with(|keep| keep.borrow_mut().push(t));
        }));
        drop(st);
        assert_eq!(logged(&log), ["work", "work", "work", "arm", "timer"]);
    });
}

// T5: Drop with an FdWatch still registered: the second loop does not end on its own, so Drop returns after the 5 s
// Deadline and the second loopexit (session_thread.rs:521-531), not later than 8 s x k
#[test]
fn t5_drop_with_a_registered_watch_returns_after_the_deadline() {
    watchdog("T5", deadline_ms(8_000) + Duration::from_secs(5), || {
        let mut st = new_session_thread();
        let (a, _b) = pair();
        let a2 = Arc::clone(&a);
        let watch = FdWatch::new(
            st.event_base(),
            a.as_raw_fd(),
            Box::new(move |_| drain(&a2)),
        );
        assert!(watch.is_some(), "FdWatch::new");
        let start = Instant::now();
        drop(st);
        let elapsed = start.elapsed();
        drop(watch); // the base is gone: the watch's bridge was released with it (EventBaseDeleter)
        assert!(
            elapsed >= Duration::from_millis(4_900),
            "Drop returned after {elapsed:?}, before the Deadline"
        );
        assert!(
            elapsed <= deadline_ms(8_000),
            "Drop returned after {elapsed:?}"
        );
    });
}

// T6: a timer started from another thread while the loop sleeps on a 30 s timer fires within delay + 200 ms x k (the
// add from another thread wakes the loop)
#[test]
fn t6_timer_started_from_another_thread_wakes_a_sleeping_loop() {
    watchdog("T6", deadline_ms(20_000), || {
        let mut st = new_session_thread();
        let maker = EvTimerMaker::new(st.event_base());
        let mut far = maker.create().expect("EvTimerMaker::create");
        far.set_callback(Box::new(|| {}));
        far.start_single_shot(milliseconds(30_000));
        // HK-41 part b: this sleep stays. The polling hook is true already while the loop is still in the poll that
        // `far`'s own wake interrupts, and a wake that is then pending covers the next arm: waiting on the hook let N-T6
        // pass this test (the mutation was then killed by T11 only). No hook shows "back in the poll with a 30 s sleep".
        std::thread::sleep(Duration::from_millis(100)); // the loop sleeps on the 30 s timer
        let fired: Arc<Mutex<Option<Instant>>> = Arc::new(Mutex::new(None));
        let mut t = maker.create().expect("EvTimerMaker::create");
        let fired2 = Arc::clone(&fired);
        t.set_callback(Box::new(move || {
            *fired2.lock().unwrap() = Some(Instant::now())
        }));
        let start = Instant::now();
        t.start_single_shot(milliseconds(50));
        // HK-41 part b: the upper bound counts from after start_single_shot returned (a thread descheduled inside the
        // call is not the loop's lateness); the lower bound (never early) counts from before the call
        let after_start = Instant::now();
        wait_until(deadline_ms(2_000), || fired.lock().unwrap().is_some());
        let fired_at = *fired.lock().unwrap();
        let at = fired_at.map(|at| at.saturating_duration_since(start));
        let at_after = fired_at.map(|at| at.saturating_duration_since(after_start));
        drop(t);
        drop(far);
        drop(st);
        let at = at.expect("the 50 ms timer did not fire");
        let at_after = at_after.expect("the 50 ms timer did not fire");
        assert!(at >= Duration::from_millis(49), "fired after {at:?}");
        assert!(
            at_after <= Duration::from_millis(50) + deadline_ms(200),
            "fired {at_after:?} after start_single_shot returned"
        );
    });
}

// T7: an FdWatch added from another thread to a loop blocked with no other event serves a readable fd within
// 200 ms x k (the bridge adds its poll event on the first source, timer_ev.rs:786)
#[test]
fn t7_watch_added_from_another_thread_serves_a_readable_fd() {
    watchdog("T7", deadline_ms(20_000), || {
        let mut st = new_session_thread();
        let base = st.event_base();
        // the loop is blocked with no event (HK-41 part b: was a 100 ms sleep)
        assert!(
            wait_until(deadline_ms(5_000), || test_hooks::polling(base)),
            "the loop did not reach its poll"
        );
        let (a, b) = pair();
        let served: Arc<Mutex<Option<Instant>>> = Arc::new(Mutex::new(None));
        let (a2, served2) = (Arc::clone(&a), Arc::clone(&served));
        let watch = FdWatch::new(
            base,
            a.as_raw_fd(),
            Box::new(move |_| {
                drain(&a2);
                served2.lock().unwrap().get_or_insert_with(Instant::now);
            }),
        );
        assert!(watch.is_some(), "FdWatch::new");
        let start = Instant::now();
        (&*b).write_all(b"x").unwrap();
        wait_until(deadline_ms(2_000), || served.lock().unwrap().is_some());
        let at = served.lock().unwrap().map(|at| at.duration_since(start));
        drop(watch);
        drop(st);
        let at = at.expect("the readable fd was not served");
        // HK-41 part b: 200 ms x k -> 1 s x k (a late wake on a loaded host is not a lost wake)
        assert!(at <= deadline_ms(1_000), "served after {at:?}");
    });
}

// T8: a repeating 50 ms timer on a loop that is late at every fire: each round first runs a socket callback of 40 ms
// (a readable fd that is never drained; libevent runs the fd callbacks of a pass before the bridge's timer event, and
// the Rust loop does the same; HK-41 part c: was 20 ms). The 20th fire is at T0 + 1000 ms plus one lateness, with no
// cumulative drift: a persistent timer is rescheduled from its deadline, not from the time its round began
// (timer_ev.rs:742).
// (Design r1 had the timer's own callback sleep 10 ms; that cannot show drift, because the bridge re-arms the timer
// before its callback runs, from the `now` read when the round began; see S0-goldens.md.)
#[test]
fn t8_repeating_timer_does_not_drift() {
    watchdog("T8", deadline_ms(20_000), || {
        let mut st = new_session_thread();
        let (a, b) = pair();
        (&*b).write_all(b"x").unwrap(); // readable from now on: the watch callback runs in every pass
        let busy = FdWatch::new(
            st.event_base(),
            a.as_raw_fd(),
            Box::new(|_| std::thread::sleep(Duration::from_millis(40))),
        );
        assert!(busy.is_some(), "FdWatch::new");
        let fires: Arc<Mutex<Vec<Instant>>> = Arc::new(Mutex::new(Vec::new()));
        let mut t = EvTimerMaker::new(st.event_base())
            .create()
            .expect("EvTimerMaker::create");
        let fires2 = Arc::clone(&fires);
        t.set_callback(Box::new(move || {
            fires2.lock().unwrap().push(Instant::now())
        }));
        let start = Instant::now();
        t.start_repeating(milliseconds(50));
        wait_until(deadline_ms(6_000), || fires.lock().unwrap().len() >= 40);
        t.stop();
        drop(t);
        drop(busy);
        drop(st);
        let fires = fires.lock().unwrap().clone();
        assert!(fires.len() >= 40, "{} fires", fires.len());
        let at = fires[19].duration_since(start);
        let at40 = fires[39].duration_since(start);
        let mut gaps: Vec<Duration> = fires[..40].windows(2).map(|w| w[1] - w[0]).collect();
        gaps.sort();
        let median = gaps[19];
        eprintln!(
            "T8: 20th fire after {at:?}, 40th after {at40:?}, median of 39 intervals {median:?} (k={})",
            k()
        );
        assert!(at >= Duration::from_millis(998), "20th fire after {at:?}");
        // HK-41 part c: the median of the 39 intervals is the discriminator, FIXED at 60 ms (not x k). Without drift the
        // timer keeps its 50 ms deadlines and a 40 ms pass fires it at the first pass start after each deadline: most
        // intervals are one pass (40-50 ms), some two, so the median is one pass; it fails only if the 40 ms callback
        // overruns by more than 20 ms in most passes. With drift (mutation N-T8: `now + every`) each round starts its
        // 50 ms from the start of the pass that fired it, so the next fire is two passes later: the median is >= 80 ms.
        // The 40th-fire bound is only a loose cap against a hang, 4 s x k (without drift about 2 s).
        assert!(
            median <= Duration::from_millis(60),
            "median interval {median:?} (20th fire after {at:?}, 40th after {at40:?})"
        );
        assert!(
            at40 <= deadline_ms(4_000),
            "40th fire after {at40:?} (20th after {at:?})"
        );
    });
}

// T9: 200 rounds: a closure queued from another thread to the idle loop runs, each time within 1 s x k and with a
// median round time of at most 50 ms x k (the event_active from another thread wakes the loop; HK-41 part b: was 50 ms
// x k for every round)
#[test]
fn t9_queue_from_another_thread_wakes_the_idle_loop() {
    watchdog("T9", deadline_ms(20_000), || {
        let mut st = new_session_thread();
        let (tx, rx) = mpsc::channel::<Instant>();
        let mut worst = Duration::ZERO;
        let mut latencies = Vec::with_capacity(200);
        for round in 0..200 {
            std::thread::sleep(Duration::from_millis(2)); // the loop is idle again
            let tx = tx.clone();
            let start = Instant::now();
            st.queue(Box::new(move || {
                let _ = tx.send(Instant::now());
            }));
            let ran = rx
                .recv_timeout(deadline_ms(1_000))
                .unwrap_or_else(|_| panic!("round {round}: did not run"));
            let latency = ran.duration_since(start);
            assert!(
                latency <= deadline_ms(1_000),
                "round {round}: ran after {latency:?}"
            );
            latencies.push(latency);
            worst = worst.max(latency);
        }
        drop(st);
        latencies.sort();
        let median = latencies[100];
        eprintln!("T9: median latency {median:?}, worst {worst:?} (k={})", k());
        assert!(
            median <= deadline_ms(50),
            "median round time {median:?}, worst {worst:?}"
        );
    });
}

// T11 (design r2 sec. 2.3 W): 10 000 rounds: from another thread (the case thread), arm a timer with a delay of 0-2 ms
// while the loop sleeps on a 30 s timer; each fires within delay + 1 s x k. Every arm makes a new earliest deadline
// from off the loop thread, so each one must wake the loop (event.c:2751-2760 notify); the rounds follow each other
// at once, so many arms land while the loop is still finishing the previous fire (the lost-wake-up window). Nothing
// else wakes the loop, so a lost wake-up costs the 30 s of the far timer. (r2 says 50 ms x k per round: at load 18 one
// round in 10 000 was 63 ms late on the old code with no lost wake-up; the rounds over 50 ms x k are counted and
// printed, see S0-goldens.md.)
#[test]
fn t11_cross_thread_arms_each_wake_the_sleeping_loop() {
    watchdog("T11", deadline_ms(120_000), || {
        let mut st = new_session_thread();
        let maker = EvTimerMaker::new(st.event_base());
        let mut far = maker.create().expect("EvTimerMaker::create");
        far.set_callback(Box::new(|| {}));
        far.start_single_shot(milliseconds(30_000));
        // HK-41 part b: this sleep stays. The polling hook is true already while the loop is still in the poll that
        // `far`'s own wake interrupts, and a wake that is then pending covers the next arm: waiting on the hook let N-T6
        // pass this test (the mutation was then killed by T11 only). No hook shows "back in the poll with a 30 s sleep".
        std::thread::sleep(Duration::from_millis(100)); // the loop sleeps on the 30 s timer
        let (tx, rx) = mpsc::channel::<Instant>();
        let mut t = maker.create().expect("EvTimerMaker::create");
        t.set_callback(Box::new(move || {
            let _ = tx.send(Instant::now());
        }));
        let mut worst = Duration::ZERO;
        let mut over_50ms = 0u32;
        let mut failure = None;
        for round in 0..10_000u64 {
            let delay = Duration::from_millis(round % 3);
            let start = Instant::now();
            t.start_single_shot(milliseconds((round % 3) as i64));
            let Ok(ran) = rx.recv_timeout(deadline_ms(1_000)) else {
                failure = Some(format!(
                    "round {round}: the {delay:?} timer did not fire within 1 s x k"
                ));
                break;
            };
            let late = ran.duration_since(start).saturating_sub(delay);
            if late > deadline_ms(1_000) {
                failure = Some(format!(
                    "round {round}: the {delay:?} timer fired {late:?} late"
                ));
                break;
            }
            if late > deadline_ms(50) {
                over_50ms += 1;
            }
            worst = worst.max(late);
        }
        drop(t);
        drop(far);
        drop(st);
        eprintln!(
            "T11: worst lateness {worst:?}, {over_50ms} rounds over 50 ms x k (k={})",
            k()
        );
        assert!(failure.is_none(), "{}", failure.unwrap_or_default());
    });
}
