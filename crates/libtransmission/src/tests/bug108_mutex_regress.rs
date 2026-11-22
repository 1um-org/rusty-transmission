// BUG-108 part 3 (cell A106; not translated from upstream; no line format, no ledger row): `shim::Mutex::release`
// (conc.rs 138-141) clears the lock flag under its internal std mutex, releases that mutex at the end of the statement,
// and only then calls `self.cv.notify_one()`. A thread that locks, unlocks and frees the object holding the Mutex in
// that gap leaves the releaser touching freed memory. Production reach (by reading, not shown by a run): the verify
// worker's teardown, verify.rs 577-579 (the thread clears `verify_thread_id_` and returns, its guard releasing
// `verify_mutex_`) against the owner's destructor poll at 702 and the free at 716. Review:
// docs/audit/batches/A106/BUG-108-condvar-review.md (sec. 6). A C++ `std::mutex` must tolerate destruction right after
// `unlock`.
// - T1 `bug108_mutex_freed_after_release`: the releaser thread locks a Box<Mutex> that the main thread owns, tells it
//   so, yields, and drops its guard. The main thread waits for that flag, locks the Mutex (blocked until the releaser's
//   unlock), unlocks and frees it, and only then joins the releaser, which holds no owning count and touches the
//   Mutex only inside `release`. 64 rounds.
// A Miri test (scripts/miri.sh bug108_mutex_regress; MIRI_TREE=1 for Tree Borrows; add -Zmiri-preemption-rate=0.02 to
// MIRIFLAGS by hand for the window). On the base it fails when Miri preempts the releaser between the internal unlock
// and the read of `self.cv` while the main thread locks, unlocks and frees: Miri reports the access to the freed Box
// (or the deallocation under the releaser's `&self` protector). Natively it passes on the base too: not an ASan test.
// After the fix (notify under the internal guard) the internal unlock is the releaser's last access to the Mutex.
use crate::shim::{Mutex, SendPtr};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

const ROUNDS: usize = 64;

fn one_round() {
    let m = Box::new(Mutex::new());
    let p = SendPtr::new(&*m as *const Mutex as *mut Mutex);
    let held = Arc::new(AtomicBool::new(false));
    let held2 = Arc::clone(&held);
    let releaser = std::thread::spawn(move || {
        let p = p;
        // SAFETY: the Mutex is the main thread's Box, which that thread frees only after it has locked, unlocked and
        // dropped it, and it can lock only after this thread's unlock has published the release; this thread's
        // shared reference is used for `lock` and then for `release` through the guard, the last access (the C++
        // contract that `unlock` may be the last access to a mutex); the main thread joins this one after the free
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

// T1: fails on the base under Miri when the main thread frees the Mutex inside the releaser's tail; passes after the fix.
#[test]
fn bug108_mutex_freed_after_release() {
    for _ in 0..ROUNDS {
        one_round();
    }
}
