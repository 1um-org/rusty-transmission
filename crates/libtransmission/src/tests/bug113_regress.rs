// BUG-113 (cell C115; not translated from upstream; no line format, no ledger row): `RecursiveMutex` keeps bare fields
// (`st: sync::Mutex<Owner>`, `cv: sync::Condvar`), so `release(&self)` holds a protector over the frozen padding of the
// object while its internal unlock and notify run. A thread that locks, unlocks and frees the object holding the
// RecursiveMutex right after the releaser's unlock then frees memory under that protector (the seed-55 class of
// BUG-108 part 3). A C++ `std::recursive_mutex` must tolerate destruction right after `unlock`.
// - T1 `bug113_recursive_mutex_freed_after_release`: the releaser thread locks a Box<RecursiveMutex> that the main
//   thread owns, tells it so, yields, and drops its guard. The main thread waits for that flag, locks the mutex
//   (blocked until the releaser's unlock), unlocks and frees it, and only then joins the releaser. 64 rounds.
// A Miri test (scripts/miri.sh bug113_regress; MIRI_TREE=1 for Tree Borrows; add -Zmiri-preemption-rate=0.02 to MIRIFLAGS
// by hand for the window). On the base Miri reports the deallocation of the Box while the releaser's `&self` is
// protected. Natively it passes on the base too: not an ASan test.
use crate::shim::{RecursiveMutex, SendPtr};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

const ROUNDS: usize = 64;

fn one_round() {
    let m = Box::new(RecursiveMutex::new());
    let p = SendPtr::new(&*m as *const RecursiveMutex as *mut RecursiveMutex);
    let held = Arc::new(AtomicBool::new(false));
    let held2 = Arc::clone(&held);
    let releaser = std::thread::spawn(move || {
        let p = p;
        // SAFETY: the RecursiveMutex is the main thread's Box, which that thread frees only after it has locked,
        // unlocked and dropped it, and it can lock only after this thread's unlock has published the release; this
        // thread's shared reference is used for `lock` and then for `release` through the guard, the last access (the
        // C++ contract that `unlock` may be the last access to a mutex); the main thread joins this one after the free
        let g = unsafe { (*p.get()).lock() };
        held2.store(true, Ordering::SeqCst);
        std::thread::yield_now();
        drop(g);
    });
    while !held.load(Ordering::SeqCst) {
        std::thread::yield_now();
    }
    drop(m.lock());
    drop(m);
    releaser.join().expect("releaser thread");
}

// T1: fails on the base under Miri when the main thread frees the mutex inside the releaser's `release`; passes after the fix.
#[test]
fn bug113_recursive_mutex_freed_after_release() {
    for _ in 0..ROUNDS {
        one_round();
    }
}
