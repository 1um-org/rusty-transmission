// BUG-108 (cell A106; not translated from upstream; no line format, no ledger row): a waiter frees its promise while
// `Promise::set_value` still runs on the setter thread. Design: docs/audit/batches/A106/BUG-108-design.md (sec. 4).
// The pattern is tr_sessionLoadTorrents' (session.rs 6909-6926 with the setter at 6887): the promise is a local of the
// waiting frame, the setter reaches it through a raw pointer, the waiter returns from `wait`/`get` and its frame ends.
// - T1 `bug108_stack_promise_freed_after_get`: the waiter blocks in `wait()` then `get()`, as tr_sessionLoadTorrents.
// - T2 `bug108_stack_promise_freed_after_poll`: the waiter polls `wait_for(0)` and yields (upnp's is_future_ready
//   form), so it is runnable at every point of the setter's tail.
// Both are Miri tests (scripts/miri.sh bug108_regress; MIRI_TREE=1 for Tree Borrows). On the base, `set_value(&mut
// self)` holds a protected `&mut Promise` until it returns, and the waiter can return from `wait` as soon as the
// setter's unlock has published the value, before set_value has returned: the waiter's `Promise::drop` (a `&mut`
// retag, SB) and the end of its frame (the deallocation, SB and TB) then hit that protector. Whether the scheduler
// switches to the waiter inside that window is decided by Miri's preemption (default rate, fixed default seed), so a
// run of T1 is repeatable for one toolchain (T2 is not: it reads the real clock); the loops give the window ROUNDS chances. Natively both pass on the base too (the
// freed stack slot and Arc are not reused before the setter returns): they are not ASan tests.
// After the fix (`set_value(&self)` on a promise whose bytes are all in one UnsafeCell, the shared state kept by the
// setter's own Arc count) no protector covers the promise and the setter touches it only before the publish.
use crate::shim::time::milliseconds;
use crate::shim::{Promise, SendPtr};

const ROUNDS: usize = 64;

// One round: a promise local to this frame, set on another thread through a raw pointer; the frame ends (the promise is
// dropped and its slot freed) right after the waiter has the value; the setter is joined only after that.
fn one_round(poll: bool) {
    let (setter, future) = {
        let mut promise = Promise::<usize>::new();
        let future = promise.get_future();
        let p = SendPtr::new(&mut promise as *mut Promise<usize>);
        let setter = std::thread::spawn(move || {
            let p = p;
            // SAFETY: the promise is the waiting frame's local, which that frame keeps until it has received the value;
            // this is the only access from this thread, and the waiter does not touch the promise before then (as
            // tr_sessionLoadTorrents' session_load_torrents, session.rs 6887)
            unsafe { (*p.get()).set_value(42) };
        });
        if poll {
            while !future.wait_for(milliseconds(0)) {
                std::thread::yield_now();
            }
        } else {
            future.wait();
        }
        (setter, future)
        // `promise` is dropped and its slot freed here, right after the wait (BUG-108 review S2: `get` is called after
        // the block, so the waiter's path from the wake to the free is short)
    };
    assert_eq!(future.get(), 42);
    setter.join().expect("setter thread");
}

// T1 (expected to fail on the base; not run). Base failure reason: `set_value(&mut self)` keeps a protected `&mut Promise` until it returns; when the waiter leaves
// `wait`/`get` after the setter's unlock and its block ends, the retag in `Promise::drop` (SB) or the deallocation of the
// slot (SB and TB) hits that protector: Miri reports UB. Passes after the fix (no protector on the setter's `&Promise`).
#[test]
fn bug108_stack_promise_freed_after_get() {
    for _ in 0..ROUNDS {
        one_round(false);
    }
}

// T2 (expected to fail on the base; not run; reads the real clock through `wait_for(0)` under miri.sh's
// -Zmiri-disable-isolation, so a run is not repeatable). Same base failure reason as T1 (protected `&mut Promise` freed by the waiter's frame end); the polling waiter is
// runnable at every point of the setter's tail, so it widens the window. Passes after the fix.
#[test]
fn bug108_stack_promise_freed_after_poll() {
    for _ in 0..ROUNDS {
        one_round(true);
    }
}
