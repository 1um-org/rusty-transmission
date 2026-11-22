// BUG-83 (C84, D-8121) regression test. Not translated from upstream; no line format, no ledger row.
// A timer callback that drops its own timer (the handshake timeout: on_handshake_done drops the handshake and its
// timeout_timer_) must not free the running closure while it executes. Before the fix the Box of the closure (and
// everything it captured) was freed from inside the call; now it is freed after the call returns.
use super::test_fixtures::*;
use super::timer_test::*;
use crate::ev_loop::evcompat::event_base;
use crate::shim::gtest::*;
use crate::shim::time::*;
use crate::timer::*;
use crate::timer_ev::*;
use crate::{EXPECT_FALSE, EXPECT_TRUE, TEST_F};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Records when it is dropped, relative to the closure run that owns it.
struct DropGuard {
    dropped: Rc<Cell<bool>>,
}
impl Drop for DropGuard {
    fn drop(&mut self) {
        self.dropped.set(true);
    }
}

/// Records the thread that drops it (the thread that frees the callback Box).
struct ThreadGuard(std::sync::Arc<std::sync::Mutex<Option<std::thread::ThreadId>>>);
impl Drop for ThreadGuard {
    fn drop(&mut self) {
        *self.0.lock().unwrap() = Some(std::thread::current().id());
    }
}

type Slot = Rc<RefCell<Option<Box<dyn Timer>>>>;

// the callback drops its own timer: the closure must still be alive until it returns, and be freed right after
TEST_F!(
    TimerTest,
    BUG83_callbackDroppingItsOwnTimerIsFreedAfterItReturns,
    |this| {
        let mut maker = EvTimerMaker::new(this.evbase_.get());
        let slot: Slot = Rc::new(RefCell::new(maker.create()));
        let dropped = Rc::new(Cell::new(false));
        let dropped_during_call = Rc::new(Cell::new(true));
        let ran = Rc::new(Cell::new(false));
        let guard = DropGuard {
            dropped: dropped.clone(),
        };
        {
            let slot = slot.clone();
            let dropped = dropped.clone();
            let dropped_during_call = dropped_during_call.clone();
            let ran = ran.clone();
            slot.clone().borrow_mut().as_mut().unwrap().set_callback(
                crate::tests::bug95_regress::local_callback(move || {
                    let _keep = &guard;
                    // locals first: nothing is read from the closure's captures after the drop below
                    let dropped = dropped.clone();
                    let dropped_during_call = dropped_during_call.clone();
                    let ran = ran.clone();
                    let timer = slot.borrow_mut().take();
                    drop(timer);
                    dropped_during_call.set(dropped.get());
                    ran.set(true);
                }),
            );
        }
        slot.borrow_mut()
            .as_mut()
            .unwrap()
            .start_single_shot(milliseconds(10));
        waitFor__3(this.evbase_.get(), &mut || ran.get(), milliseconds(5000));
        EXPECT_TRUE!(ran.get());
        // the closure was not freed while it ran ...
        EXPECT_FALSE!(dropped_during_call.get());
        // ... and is freed once handleTimer is done with it
        EXPECT_TRUE!(dropped.get());
    }
);

// a callback that does not drop its timer keeps its closure: a repeating timer fires again, and the closure is freed with the timer
TEST_F!(
    TimerTest,
    BUG83_callbackStaysInstalledForALiveTimer,
    |this| {
        let mut maker = EvTimerMaker::new(this.evbase_.get());
        let mut timer = maker.create();
        let dropped = Rc::new(Cell::new(false));
        let calls = Rc::new(Cell::new(0usize));
        let guard = DropGuard {
            dropped: dropped.clone(),
        };
        let calls2 = calls.clone();
        timer
            .as_mut()
            .unwrap()
            .set_callback(crate::tests::bug95_regress::local_callback(move || {
                let _keep = &guard;
                calls2.set(calls2.get() + 1);
            }));
        timer.as_mut().unwrap().set_repeating(true);
        timer.as_mut().unwrap().set_interval(milliseconds(10));
        timer.as_mut().unwrap().start();
        waitFor__3(
            this.evbase_.get(),
            &mut || calls.get() >= 3,
            milliseconds(5000),
        );
        EXPECT_TRUE!(calls.get() >= 3);
        EXPECT_FALSE!(dropped.get());
        drop(timer);
        EXPECT_TRUE!(dropped.get());
    }
);

// a callback that installs a replacement callback: the replacement runs next time, the old closure is freed after its call
TEST_F!(TimerTest, BUG83_callbackReplacedFromInsideItself, |this| {
    let mut maker = EvTimerMaker::new(this.evbase_.get());
    let timer: Slot = Rc::new(RefCell::new(maker.create()));
    let old_dropped = Rc::new(Cell::new(false));
    let old_dropped_during_call = Rc::new(Cell::new(true));
    let second_calls = Rc::new(Cell::new(0usize));
    let guard = DropGuard {
        dropped: old_dropped.clone(),
    };
    {
        let timer2 = timer.clone();
        let old_dropped = old_dropped.clone();
        let during = old_dropped_during_call.clone();
        let second_calls = second_calls.clone();
        timer.borrow_mut().as_mut().unwrap().set_callback(
            crate::tests::bug95_regress::local_callback(move || {
                let _keep = &guard;
                let during = during.clone();
                let old_dropped = old_dropped.clone();
                let second_calls = second_calls.clone();
                let t = timer2.clone();
                t.borrow_mut().as_mut().unwrap().set_callback(
                    crate::tests::bug95_regress::local_callback(move || {
                        second_calls.set(second_calls.get() + 1);
                    }),
                );
                during.set(old_dropped.get());
            }),
        );
    }
    timer.borrow_mut().as_mut().unwrap().set_repeating(true);
    timer
        .borrow_mut()
        .as_mut()
        .unwrap()
        .set_interval(milliseconds(10));
    timer.borrow_mut().as_mut().unwrap().start();
    waitFor__3(
        this.evbase_.get(),
        &mut || second_calls.get() >= 2,
        milliseconds(5000),
    );
    EXPECT_TRUE!(second_calls.get() >= 2);
    EXPECT_FALSE!(old_dropped_during_call.get());
    EXPECT_TRUE!(old_dropped.get());
    timer.borrow_mut().as_mut().unwrap().stop();
});

// cross-thread drop while the callback runs (review of BUG-83, item 1): the callback blocks on a flag, another thread drops the timer
// (its disarm waits for the callback), a third thread releases the callback. Drop must neither write into the loop thread's handleTimer
// frame while it runs, nor after it ended, and must return only after the callback is done. What the thread-id check pins (deterministic, no sanitizer needed):
// the callback Box is put back and freed by the timer's Drop on the dropping thread, so Drop never wrote into the loop thread's frame (with the old order,
// Drop cleared `alive` while the callback ran and handleTimer freed the Box on the loop thread).
TEST_F!(
    TimerTest,
    BUG83_dropFromAnotherThreadWhileCallbackRuns,
    |this| {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, Mutex};
        use std::time::{Duration, Instant};
        let k = u64::from(test_deadline_scale());
        let base = this.evbase_.get() as usize;
        let in_callback = Arc::new(AtomicBool::new(false));
        let release = Arc::new(AtomicBool::new(false));
        let callback_done = Arc::new(AtomicBool::new(false));
        let dropping = Arc::new(AtomicBool::new(false));
        let done_when_drop_returned = Arc::new(AtomicBool::new(false));
        let dropper_finished = Arc::new(AtomicBool::new(false));
        let freed_on: Arc<Mutex<Option<std::thread::ThreadId>>> = Arc::new(Mutex::new(None));
        let freed_on2 = freed_on.clone();
        let (in2, rel2, done2, drp2, ret2, fin2) = (
            in_callback.clone(),
            release.clone(),
            callback_done.clone(),
            dropping.clone(),
            done_when_drop_returned.clone(),
            dropper_finished.clone(),
        );
        let dropper = std::thread::spawn(move || {
            let mut maker = EvTimerMaker::new(base as *mut event_base);
            let mut t = maker.create().unwrap();
            let (in3, rel3, done3) = (in2.clone(), rel2.clone(), done2.clone());
            let guard = ThreadGuard(freed_on2);
            t.set_callback(Box::new(move || {
                let _keep = &guard;
                in3.store(true, Ordering::SeqCst);
                let until = Instant::now() + Duration::from_secs(10 * k);
                while !rel3.load(Ordering::SeqCst) && Instant::now() < until {
                    std::thread::sleep(Duration::from_millis(1));
                }
                done3.store(true, Ordering::SeqCst);
            }));
            t.start_single_shot(milliseconds(10));
            let until = Instant::now() + Duration::from_secs(10 * k);
            while !in2.load(Ordering::SeqCst) && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(1));
            }
            if !in2.load(Ordering::SeqCst) {
                // the callback never ran: do not drop, the EXPECTs of the main thread fail instead of a hang
                fin2.store(true, Ordering::SeqCst);
                std::mem::forget(t);
                return;
            }
            drp2.store(true, Ordering::SeqCst);
            drop(t);
            ret2.store(done2.load(Ordering::SeqCst), Ordering::SeqCst);
            fin2.store(true, Ordering::SeqCst);
        });
        let (drp3, rel4) = (dropping.clone(), release.clone());
        let releaser = std::thread::spawn(move || {
            let until = Instant::now() + Duration::from_secs(10 * k);
            while !drp3.load(Ordering::SeqCst) && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(1));
            }
            // let the dropper reach (and block in) disarm, then release the callback
            std::thread::sleep(Duration::from_millis(50 * k));
            rel4.store(true, Ordering::SeqCst);
        });
        EXPECT_TRUE!(waitFor__3(
            this.evbase_.get(),
            &mut || dropper_finished.load(Ordering::SeqCst),
            milliseconds(5000)
        ));
        releaser.join().unwrap();
        let dropper_id = dropper.thread().id();
        dropper.join().unwrap();
        EXPECT_TRUE!(*freed_on.lock().unwrap() == Some(dropper_id));
        EXPECT_TRUE!(callback_done.load(Ordering::SeqCst));
        EXPECT_TRUE!(done_when_drop_returned.load(Ordering::SeqCst));
    }
);
