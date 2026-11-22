// BUG-95 (A106-C95) regression tests. Not translated from upstream; no line format, no ledger row.
// The safe timer API (Timer::set_callback, TimerMaker::create__2, EvTimer::set_callback) takes `Box<dyn FnMut() + Send>`:
// the callback runs on the loop thread of the timer's base, which can differ from the thread that sets it. `Send` is
// necessary, not sufficient (BUG-98).
// R95a: compile pins (fail to build on the base with E0053/E0308). R95b: protocol pin (passes on the base, ASan group
// bug95_regress). local_callback: test-only helper for the 1:1 timer tests that set non-Send callbacks and run the loop on
// the same thread; it checks at run time that the callback runs on the thread that created it.
use crate::ev_loop::evcompat::*;
use crate::ev_loop::EvLoop;
use crate::shim::time::*;
use crate::shim::SendPtr;
use crate::timer::*;
use crate::timer_ev::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};

thread_local! {
    // the non-Send closures made on this thread; `None` while one of them runs
    static SLAB: RefCell<HashMap<u64, Option<Box<dyn FnMut()>>>> = RefCell::new(HashMap::new());
}
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// Removes the slab entry on the thread that made it. On another thread the entry is not there, so nothing is touched
/// and the owner thread's TLS destructor frees the closure on its own thread.
struct LocalGuard(u64);
impl Drop for LocalGuard {
    fn drop(&mut self) {
        // try_with: the slab may be gone during thread teardown; the entry was then freed with it
        let removed =
            SLAB.try_with(|s| s.try_borrow_mut().ok().and_then(|mut m| m.remove(&self.0)));
        drop(removed);
    }
}

/// Test-only adapter: a `Send` callback around a non-Send closure. The closure never leaves the thread that called
/// `local_callback` (it stays in that thread's slab; the returned box holds only an id). Calling it on another thread
/// panics before anything is touched; dropping it on another thread leaves the closure to its owner thread.
pub(crate) fn local_callback(f: impl FnMut() + 'static) -> Box<dyn FnMut() + Send> {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    SLAB.with(|s| s.borrow_mut().insert(id, Some(Box::new(f))));
    let guard = LocalGuard(id);
    Box::new(move || {
        // the whole guard is captured (a field read of a Drop type could copy the id and drop the guard at once)
        let guard = &guard;
        let id = guard.0;
        let taken = SLAB.try_with(|s| s.borrow_mut().get_mut(&id).map(|e| e.take()));
        let mut f = match taken {
            Ok(Some(Some(f))) => f,
            Ok(Some(None)) => return, // re-entrant call of a running callback: skipped (as handleTimer does)
            _ => panic!("local_callback: called on a thread other than the one that created it"),
        };
        f();
        // put it back unless the guard was dropped (the timer freed) while the closure ran
        let _ = SLAB.try_with(|s| {
            if let Some(e) = s.borrow_mut().get_mut(&id) {
                *e = Some(f);
            }
        });
    })
}

// ---- R95a: compile pins; on the base the impl signatures below are E0053 (the trait takes Box<dyn FnMut()>) ----
struct Pin95;
impl Timer for Pin95 {
    fn stop(&mut self) {}
    fn set_callback(&mut self, _callback: Box<dyn FnMut() + Send>) {}
    fn set_repeating(&mut self, _repeating: bool) {}
    fn set_interval(&mut self, _: milliseconds) {}
    fn start(&mut self) {}
    fn interval(&self) -> milliseconds {
        milliseconds(0)
    }
    fn is_repeating(&self) -> bool {
        false
    }
}
struct PinMaker;
impl TimerMaker for PinMaker {
    fn create(&self) -> Option<Box<dyn Timer>> {
        Some(Box::new(Pin95))
    }
    fn create__2(&self, _callback: Box<dyn FnMut() + Send>) -> Option<Box<dyn Timer>> {
        self.create()
    }
}

#[test]
fn bug95_r95a_send_bound_is_in_the_signatures() {
    let _: fn(&mut EvTimer, Box<dyn FnMut() + Send>) = EvTimer::set_callback;
    let mut t = PinMaker.create__2(Box::new(|| {})).unwrap();
    t.set_callback(Box::new(|| {}));
}

// ---- local_callback ----
#[test]
fn bug95_local_callback_runs_on_the_owner_thread() {
    let n = std::rc::Rc::new(std::cell::Cell::new(0));
    let n2 = n.clone();
    let mut cb = local_callback(move || n2.set(n2.get() + 1));
    cb();
    cb();
    assert_eq!(n.get(), 2);
}

#[test]
fn bug95_local_callback_panics_on_a_foreign_thread_without_touching_the_capture() {
    let rc = std::rc::Rc::new(0);
    let rc2 = rc.clone();
    let mut cb = local_callback(move || {
        let _ = &rc2;
    });
    // the call panics on the foreign thread, and the box is dropped there too (it is moved into the thread)
    let panicked = std::thread::spawn(move || {
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cb()));
        res.is_err()
    })
    .join()
    .unwrap();
    assert!(panicked, "a call on a foreign thread must panic");
    assert_eq!(
        std::rc::Rc::strong_count(&rc),
        2,
        "a foreign drop must not free the capture"
    );
}

#[test]
fn bug95_local_callback_drop_on_the_owner_thread_frees_the_capture() {
    let rc = std::rc::Rc::new(0);
    let rc2 = rc.clone();
    let cb = local_callback(move || {
        let _ = &rc2;
    });
    assert_eq!(std::rc::Rc::strong_count(&rc), 2);
    drop(cb);
    assert_eq!(std::rc::Rc::strong_count(&rc), 1);
}

// ---- R95b: protocol pin (the ip_cache shape): a timer made on thread M, run and stopped on loop thread L, dropped on M ----
struct DropGuard(Arc<Mutex<Option<std::thread::ThreadId>>>, Arc<AtomicUsize>);
impl Drop for DropGuard {
    fn drop(&mut self) {
        *self.0.lock().unwrap() = Some(std::thread::current().id());
        self.1.fetch_add(1, Ordering::SeqCst);
    }
}
struct Obj {
    timer: Mutex<Option<Box<dyn Timer>>>,
}

#[test]
fn bug95_r95b_timer_made_on_one_thread_runs_on_the_loop_thread_and_drops_on_the_maker() {
    let lp = Arc::new(EvLoop::new().unwrap());
    let base = SendPtr::new(lp.base());
    let lt = {
        let lp = lp.clone();
        std::thread::spawn(move || {
            // SAFETY: every callback registered on this base is a `Send` closure (the safe timer API), so it may run on this thread.
            unsafe { lp.run(EVLOOP_NO_EXIT_ON_EMPTY as i32) }
        })
    };
    for _ in 0..50 {
        let fires = Arc::new(AtomicUsize::new(0));
        let after_stop = Arc::new(AtomicUsize::new(0));
        let stopped = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let dropper = Arc::new(Mutex::new(None));
        let drops = Arc::new(AtomicUsize::new(0));
        let rc = std::rc::Rc::new_cyclic(|w| {
            let guard = DropGuard(dropper.clone(), drops.clone());
            let (f, a, s) = (fires.clone(), after_stop.clone(), stopped.clone());
            // SAFETY: the weak and strong counts are changed only on this (maker) thread: the clone here, the strong count
            // written by new_cyclic, and the drop of the Rc after the timer was stopped on the loop thread and that was
            // acknowledged; the timer is started only after new_cyclic returns, and the closure only upgrades on the loop
            // thread while this thread changes no count.
            let weak = unsafe { crate::shim::AssertSend::new(w.clone()) };
            let mut t = EvTimerMaker::new(base.get()).create().unwrap();
            t.set_callback(Box::new(move || {
                let _keep = &guard;
                if weak.upgrade().is_some() {
                    f.fetch_add(1, Ordering::SeqCst);
                    if s.load(Ordering::SeqCst) {
                        a.fetch_add(1, Ordering::SeqCst);
                    }
                }
            }));
            Obj {
                timer: Mutex::new(Some(t)),
            }
        });
        rc.timer
            .lock()
            .unwrap()
            .as_mut()
            .unwrap()
            .start_repeating(milliseconds(1));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while fires.load(Ordering::SeqCst) < 3 {
            assert!(
                std::time::Instant::now() < deadline,
                "the timer did not fire"
            );
            std::thread::yield_now();
        }
        let (tx, rx) = mpsc::channel::<()>();
        let obj = SendPtr::new(std::rc::Rc::as_ptr(&rc) as *mut Obj);
        let stopped2 = stopped.clone();
        assert_eq!(
            lp.once_now(Box::new(move || {
                // SAFETY: `rc` is alive on the maker thread until the acknowledgement below arrives, and only this loop
                // thread touches the timer (through the Mutex) meanwhile.
                unsafe { (*obj.get()).timer.lock().unwrap().as_mut().unwrap().stop() };
                stopped2.store(true, Ordering::SeqCst);
                tx.send(()).unwrap();
            })),
            0
        );
        rx.recv_timeout(std::time::Duration::from_secs(10)).unwrap();
        drop(rc);
        assert_eq!(
            drops.load(Ordering::SeqCst),
            1,
            "the closure is dropped once"
        );
        assert_eq!(
            *dropper.lock().unwrap(),
            Some(std::thread::current().id()),
            "and on the maker thread"
        );
        assert_eq!(
            after_stop.load(Ordering::SeqCst),
            0,
            "no fire after the stop was acknowledged"
        );
    }
    assert_eq!(lp.loopexit(), 0);
    assert!(lt.join().unwrap() >= 0);
}
