// BUG-108 part 2 (cell A106; not translated from upstream; no line format, no ledger row): `shim::Condvar::notify_all`
// (conc.rs 222-225) bumps the generation under its internal mutex, releases that mutex, and only then calls
// `self.cv.notify_all()`. A waiter that has released its user lock (blocked, in std::condition_variable's terms) but has
// not yet parked on the internal std Condvar sees the new generation as soon as the internal mutex is released, returns
// from `wait`, and may free the Condvar before the notifier's last step reads `self.cv`. Review:
// docs/audit/batches/A106/BUG-108-condvar-review.md (sec. 4).
// - T1 `bug108_condvar_freed_after_wait`: the waiter uses `wait(lock, pred)` on a shim Mutex.
// - T2 `bug108_condvar_freed_after_wait_any`: the waiter uses `wait_any` on a RecursiveMutex.
// In both, the notifier sets the flag under the user lock, releases it, and notifies through a raw pointer, holding no
// owning count (the only shape the window needs; the two current users avoid it: review sec. 1). The notifier can take
// the user lock only after the waiter has released it inside `wait`, so the waiter is always in the wait when the flag
// is set; Miri does not inject spurious futex wakeups, so the waiter returns only through this notify.
// Both are Miri tests (scripts/miri.sh bug108_condvar_regress; MIRI_TREE=1 for Tree Borrows). On the base the waiter
// returns inside the notifier's tail when Miri preempts the waiter between its user unlock and its internal lock, and the
// notifier between its internal unlock and the read of `self.cv`; Miri then reports the access to the freed Box (or the
// deallocation under the notifier's `&self` protector). The window needs two preemptions; ROUNDS gives it that many
// chances at the default preemption rate; add `-Zmiri-preemption-rate=0.02` to MIRIFLAGS by hand to widen it.
// Natively both pass on the base too (the freed Box is not reused inside the window): they are not ASan tests.
// After the fix (notify under the internal lock, the fields in one UnsafeCell) the waiter can see the new generation only
// after the internal unlock, which is the notifier's last access, and no protector covers the Condvar's bytes.
use crate::shim::{Condvar, Mutex, RecursiveMutex, SendPtr};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

const ROUNDS: usize = 64;

// The notifier's last step: `notify_all` on a Condvar it does not own, reached through a raw pointer.
fn notify_through(p: SendPtr<Condvar>) {
    // SAFETY: the Condvar is the waiting frame's Box, which that frame keeps until its wait has returned; the waiter
    // returns only once this notify has bumped the generation, so the Condvar is live when this call starts; only a
    // shared reference is made, as every Condvar method takes `&self`
    unsafe { (*p.get()).notify_all() };
}

// One round of T1: the Condvar is a Box local to this frame, freed right after `wait` returns; the notifier is joined
// only after that.
fn one_round_wait() {
    let m = Arc::new(Mutex::new());
    let flag = Arc::new(AtomicBool::new(false));
    let notifier = {
        let cv = Box::new(Condvar::new());
        let p = SendPtr::new(&*cv as *const Condvar as *mut Condvar);
        let mut lock = m.lock();
        let (m2, flag2) = (Arc::clone(&m), Arc::clone(&flag));
        let notifier = std::thread::spawn(move || {
            {
                // taken only once the waiter has released it inside `wait`
                let _g = m2.lock();
                flag2.store(true, Ordering::SeqCst);
            }
            notify_through(p);
        });
        cv.wait(&mut lock, || flag.load(Ordering::SeqCst));
        drop(lock);
        notifier
        // `cv` is dropped and its Box freed here
    };
    notifier.join().expect("notifier thread");
}

// One round of T2: as T1 with `wait_any` on a recursive mutex (no predicate inside the wait; the loop re-checks).
fn one_round_wait_any() {
    let rl = Arc::new(RecursiveMutex::new());
    let flag = Arc::new(AtomicBool::new(false));
    let notifier = {
        let cv = Box::new(Condvar::new());
        let p = SendPtr::new(&*cv as *const Condvar as *mut Condvar);
        let g = rl.lock();
        let (rl2, flag2) = (Arc::clone(&rl), Arc::clone(&flag));
        let notifier = std::thread::spawn(move || {
            {
                // taken only once the waiter has released it inside `wait_any`
                let _g = rl2.lock();
                flag2.store(true, Ordering::SeqCst);
            }
            notify_through(p);
        });
        while !flag.load(Ordering::SeqCst) {
            cv.wait_any(&rl);
        }
        drop(g);
        notifier
        // `cv` is dropped and its Box freed here
    };
    notifier.join().expect("notifier thread");
}

// T1: fails on the base under Miri SB and TB when the waiter returns inside the notifier's tail; passes after the fix.
#[test]
fn bug108_condvar_freed_after_wait() {
    for _ in 0..ROUNDS {
        one_round_wait();
    }
}

// T2: as T1 through `wait_any` on a RecursiveMutex.
#[test]
fn bug108_condvar_freed_after_wait_any() {
    for _ in 0..ROUNDS {
        one_round_wait_any();
    }
}
