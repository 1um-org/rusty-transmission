# BUG-108 part 2 review: `shim::Condvar::notify_all` touches the Condvar after its internal unlock (worker 109-RV108c, COORD 109, cell A106)

Base: 28782f31 (branch A106-RV108c). Read-only review. Nothing was built or run. The test in sec. 4 is written, not
run, and its `pub mod` line is not added (the task does not ask for it). Line numbers are those of 28782f31.

**Verdict.** The designer's reading (BUG-108-design.md sec. 3 and sec. 6) is **confirmed**.
- Both production users of the shim `Condvar` keep it alive across every notify.
- No waiter can free it after being woken.
- The defect is real but latent. Fixing it at the root costs 2 to 4 changed lines for the native part. The Miri-clean form
  matches the Promise fix and adds 2 shim `unsafe` items.

I add one point beyond the design. The same "release the internal lock, then touch `self`" shape is in
`shim::Mutex::release` (conc.rs 138-141). There one production path can actually reach it: the verify worker's
teardown. That finding is outside this task (sec. 6). It is reported to the COORD, not fixed, and not numbered.

## 1. Users of the shim Condvar

Searched with `grep -rn --include=*.rs -E 'Condvar|CondvarAny|notify_(one|all)\(|wait_any|wait_for\(' crates`, outside
conc.rs. Each hit's type was checked to tell the shim `Condvar` apart from std's.
- Shim hits: session_thread.rs, verify.rs and the b67 golden test.
- std `Condvar` (out of class): web.rs 26/277, ev_loop.rs 29/300, timer_ev.rs 516, port_forwarding_upnp.rs 941-1006
  (test), test_fixtures.rs 1170-1182, rw31c_peer_io.rs 925-960, rw31f_ev_loop_unit.rs 1030.
- `CondvarAny` has no user outside conc.rs.

There are 4 users with 5 notifier sites:

| # | User: Condvar (owner) | Notifier site (file:line) | Lock held at the notify | How the Condvar stays alive across the notify | Can a woken waiter free it? |
|---|---|---|---|---|---|
| 1a | session_thread.rs `is_looping_cv_`, a field of `tr_session_thread_impl__Shared` (702), in `Arc` `shared_` (created 364-371) | `toggle_looping` 593, reached from the once-closure 602 (start of the first loop). The user lock is released at 590 `guard.unlock()` **before** the notify | none (notify after unlock, as upstream session-thread.cc 241-245) | The closure owns `me = Arc::clone(this)` (601-602) while `toggle_looping(&me)` runs, so the `Shared` holding the Condvar has an owning count on the notifier thread | No. The waiter is the constructor's `wait` (408), which holds its own `Arc` clone `shared` (375). Even after it returns, the notifier's `me` keeps the allocation alive |
| 1b | the same | `toggle_looping(this)` 625, the final toggle after the second loop. Notify after unlock (590) | none | `this` is `&p`, the thread closure's own `Arc` clone (`args` 398, moved into the spawned closure 399-401), live until `session_thread_func` returns | No. The waiter is the destructor's `wait_for` (449) with `shared` (446). The destructor then joins the thread (458) before any field is dropped. The `Shared` is freed only after the last `Arc` drop, and the notifier's count is gone only after its thread ends |
| 2 | verify.rs `stop_current_cv_`, a field of `tr_verify_worker` (225), a `Box` owned by the session (`new` 82-93) | `verify_thread_func` 566 | **the user lock `verify_mutex_`** (`lock` 558, held to the end of the block, 589) | (i) The user lock: the waiter `remove` (639-652) must re-take `verify_mutex_` (`Condvar::wait` → `lock.relock()`, conc.rs 178) before it returns, and the notifier releases it only after `notify_all` has returned. (ii) Ownership: `remove(&self)` does not free the worker; the worker is freed only through `Drop` → `destructor` (714-718, 685-711), which polls until the thread has cleared `verify_thread_id_` (702) | No. The waiter does not own the worker. The owner's `Drop` cannot finish while the thread is still at 566, because `verify_thread_id_` is still `Some` |
| 3 | tests/b67_sh_golden.rs 1095-1118, `Arc<Condvar>` | 1107 `cv2.notify_one()` | the user lock `rl2` (`_g` 1106) | an `Arc` clone `cv2` (1100), plus the user lock | No. The waiter also holds the `Arc`, and `h.join()` (1117) runs before `cv` is dropped |
| 4 | tests/b67_sh_golden.rs 1057-1086 | none (timeouts only, same thread) | n/a | n/a | n/a |

So every notifier holds an owning count (1a, 1b, 3) or the user lock (2, 3), and the shim's window cannot be reached
today. Upstream is safe for the same reasons:
- session-thread.cc 241-245: notify after unlock, but the object outlives it (the constructor's object stays owned; the
  destructor joins the thread).
- verify.cc 142: notify under `verify_mutex_`.

## 2. What std::condition_variable guarantees, and what the shim adds

**C++ standard** ([thread.condition.condvar], `~condition_variable()`, N4861 32.6.4 p5, unchanged in C++23):

> *Preconditions:* There is no thread blocked on `*this`. [*Note:* That is, all threads have been notified; they could
> subsequently block on the lock specified in the wait. This relaxes the usual rules, which would have required all
> wait calls to happen before destruction. Only the notification to unblock the wait needs to happen before
> destruction. Undefined behavior ensues if a thread waits on `*this` once the destructor has been started, especially
> when the waiting threads are calling the wait functions in a loop or using the overloads of `wait`, `wait_for`, or
> `wait_until` that take a predicate. — *end note*]

cppreference (`std::condition_variable::~condition_variable`) says the same: "It is only safe to invoke the destructor
if all threads have been notified. It is not required that they have exited their respective wait functions."
cppreference `notify_one`/`notify_all` adds: "The notifying thread does not need to hold the lock on the same mutex as
the one held by the waiting thread(s)."

What this gives a notifier:
- Calling `notify_*` after unlocking is legal. The condvar must still be alive when the call starts: a member call on a
  destroyed object is UB under [basic.life].
- The waiter may destroy the condvar once it has been notified, that is, unblocked, without waiting for the notifier's
  `notify_*` call to return. The implementation has to tolerate that tail. libc++ does it with `notify_all` →
  `__libcpp_condvar_broadcast` → `pthread_cond_broadcast` (MacOSX.sdk `c++/v1/__condition_variable/condition_variable.h`
  104-105, `__thread/support/pthread.h` 114-116). POSIX `pthread_cond_destroy`: "It shall be safe to destroy an
  initialized condition variable upon which no threads are currently blocked", and its rationale example destroys right
  after a broadcast. glibc's `pthread_cond_destroy` waits for woken waiters to leave.
- Destroying the condvar while a notifier that was **not** the one that unblocked the waiter is still inside (or about
  to enter) `notify_*` is UB: the notification does not happen before the destruction.

**What the shim does beyond std.** A shim notify is two steps on two objects:
1. `*generation += 1` under the internal `sync::Mutex<u64>` (223). The temporary guard is dropped at the end of the
   statement, which releases the internal mutex.
2. `self.cv.notify_all()` on the internal `sync::Condvar` (224).

A shim waiter counts as "blocked" (in C++'s sense) from the moment `park` runs `release()` (166). From there it returns
either when it observes the new generation (167-172) or on a timeout. It does not need step 2. If the waiter was
between 166 and its `generation.lock()` at 167, or contended on that lock, it is unblocked by step 1 alone. It then
returns from `wait`, re-takes the user lock, sees its predicate, and may free the Condvar while the notifier has not yet
read `self.cv`. On the Linux futex std this is a real use-after-free: `Condvar::notify_all` does a `fetch_add` on the
freed futex word. On the macOS pthread std it reads a freed `OnceBox` pointer.

The shim therefore turns the tail that C++ implementations must tolerate (after the unblock) into a window in which the
waiter can be unblocked while the notifier still has a memory access to make. A Rust-specific point comes on top:
- `notify_all(&self)` is a function argument of reference type, so it is retagged with a protector for the whole call.
- Miri does not protect bytes inside `UnsafeCell` (the rust-lang/rust#55005 rule in SB's frozen-sensitive reborrow).
- `shim::Condvar`, however, has frozen padding: on aarch64/x86_64 Linux, `sync::Mutex<u64>` is 13 bytes of fields in 16
  (3 padding bytes), and `Condvar` is 20 bytes in 24 (4 padding bytes). `visit_freeze_sensitive` treats the gaps between
  `UnsafeCell`s as frozen.
- So under SB, freeing the Condvar at any point before `notify_all` returns is "deallocation while protected", even when
  no later access happens. This is my reading of Miri's SB retag code. The test run (sec. 4) settles it; TB with precise
  interior-mutability tracking behaves the same way on the frozen bytes.

**Is any C++-correct pattern affected?** No. A C++ program whose waiter frees the condvar while a notifier may still
enter or be inside `notify_*` without the user lock is already incorrect in C++: a spurious wakeup, which pthreads
allow, lets the waiter see the predicate and destroy the condvar before the notification. The patterns that are correct
in C++ are safe in the shim too:
- Notify under the user lock: the whole shim `notify_all` returns before the unlock that the waiter must acquire.
- The notifier holds an owning count.
- The predicate is set only after `notify_*` returns.

The shim makes the latent race reachable without a spurious wakeup, and wider. That is why it is worth fixing, but it is
not a live bug for any current user. This agrees with the designer's "documentation or hardening candidate".

## 3. Root fix (conc.rs 144-226)

**Step A (native root; unsafe delta 0).** Notify while the internal lock is held, so that the internal unlock is the
notifier's last access to the Condvar:

```rust
pub fn notify_all(&self) {
    let mut g = unpoison(self.generation.lock());
    *g += 1;
    self.cv.notify_all();
    // `g` drops here: its unlock (release store, then a futex wake on the address, which reads no memory) is the
    // last access to this Condvar; a waiter sees the new generation only after it, and may then free the Condvar
}
```

- A waiter blocked on `cv` wakes and then waits for the internal mutex. That costs nothing that matters at the shim's
  two notify rates (once per session-thread toggle, once per verify cancel).
- After A, the Condvar's destroy-after-notify guarantee is std `Mutex` unlock's: release store, then a wake on the
  address. That is the same guarantee POSIX requires of `pthread_mutex_unlock`, which upstream's condvar relies on.
- Under Miri (aarch64-unknown-linux-gnu), a FUTEX_WAKE on a freed address returns EFAULT rather than UB, and std
  ignores the result.

**Step B (Miri-clean receiver; +2 shim unsafe, not counted by `scripts/count-unsafe.sh`).** Put the two fields in one
`UnsafeCell`, so that `&Condvar` has no frozen bytes and its protector does not block the free. This is the same form as
the Promise fix (BUG-108-design.md sec. 2):

```rust
#[derive(Debug, Default)]
struct CondvarState { generation: sync::Mutex<u64>, cv: sync::Condvar }

#[derive(Debug, Default)]
pub struct Condvar(UnsafeCell<CondvarState>);
// SAFETY: the state is reached only through `inner()` as a shared reference; its fields are a std Mutex and a std
// Condvar, both Sync, and no `&mut` to it is ever made
unsafe impl Sync for Condvar {}
impl std::panic::RefUnwindSafe for Condvar {}   // UnsafeCell drops the auto impl; std's Mutex/Condvar have it

impl Condvar {
    pub const fn new() -> Self { Condvar(UnsafeCell::new(CondvarState { generation: sync::Mutex::new(0), cv: sync::Condvar::new() })) }
    fn inner(&self) -> &CondvarState {
        // SAFETY: the cell is never accessed mutably (no `get_mut`, no `&mut` from `get()`), so a shared reference
        // for the life of `&self` aliases nothing mutable
        unsafe { &*self.0.get() }
    }
    // park/notify_all use `self.inner().generation` / `.cv`; notify_all as in step A
}
```

- `Send` stays automatic, because `UnsafeCell<T>: Send` when `T: Send`. `const fn new` and `Default` stay.
- `Debug` becomes opaque (`UnsafeCell { .. }`). No user prints a Condvar, and the b67 golden does not either.
- `CondvarAny` is the same type, and no caller changes.
- After the internal unlock, the only accesses are std `MutexGuard::drop` → `sys::Mutex::unlock(&AtomicU32)` → wake.
  Those are references to types with no padding, all inside `UnsafeCell`, so they are unprotected.
- **Unsafe delta:** A alone is 0. A+B is +2 in shim (one block, one `unsafe impl Sync`) and +0 in counted files. The
  test file adds 1 counted block.

**Alternative rejected:** an `Arc<CondvarState>` cloned at the top of `notify_all`.
- `&Condvar` would then be a frozen pointer, protected for the call, so a free during the call is still UB under SB.
- It would also lose `const fn new`.

**Recommendation:** A+B, landed with the Promise fix, since it is the same pattern in the same file. If the cell wants
the smallest change, A alone closes the native use-after-free. Whether B is also needed for Miri is decided by running
the test after A alone, but a passing run is no proof, because of preemption.

## 4. Test: `crates/libtransmission/src/tests/bug108_condvar_regress.rs` (written, not run; no `pub mod` line added)

A Miri test is possible: the window needs no spurious wakeup and no hook in the shim.
- T1 `bug108_condvar_freed_after_wait` (shim `Mutex` + `wait(pred)`) and T2 `bug108_condvar_freed_after_wait_any`
  (`RecursiveMutex` + `wait_any`).
- The Condvar is a `Box` local to the waiting frame. The notifier reaches it through a `SendPtr`, holds no owning count,
  sets the flag under the user lock, releases the lock and notifies.
- The notifier can take the user lock only after the waiter has released it inside `wait`, so the waiter is always
  "blocked" when the flag is set.
- The frame ends (Box freed) right after `wait` returns, and the notifier is joined after that. 64 rounds each.
- **On the base** the test fails when Miri preempts the waiter between `release()` (166) and `generation.lock()` (167)
  and the notifier between the internal unlock (end of 223) and the read of `self.cv` (224). Miri then reports the
  `fetch_add` on the freed Box, or the deallocation under the protector.
- This needs two preemptions. At the default rate (0.01) a failure in 64 rounds is likely but not certain. Add
  `-Zmiri-preemption-rate=0.1` to MIRIFLAGS by hand, or raise ROUNDS. `scripts/miri.sh` is Track B and is not edited.
- **After A+B** the waiter can see the bump only after the internal unlock, which is the notifier's last access, and no
  protector covers the Condvar's bytes.
- **Natively** both tests pass on the base; they are not ASan tests.
- Caveat, stated plainly: the test program relies on the absence of spurious wakeups, which holds under Miri. As
  sec. 2 notes, the same shape in C++ is only correct in executions without one. The test models the shim's added
  window; it does not model a C++-correct program.
- Commands for the later task:
  - `scripts/miri.sh bug108_condvar_regress` and `MIRI_TREE=1 scripts/miri.sh bug108_condvar_regress` on the base and
    after the fix.
  - `cargo test -p libtransmission --lib shim::conc tests::b67_sh_golden` (golden hash unchanged) and the session-thread
    and verify unit tests.

## 5. Record text (for the cell, if the fix is taken)

- DEV: `shim.conc.003 | crates/libtransmission/src/shim/conc.rs | 147 | p6-fix | (shim; upstream std::condition_variable) | BUG-108 part 2 (A106): shim::Condvar::notify_all bumps the generation and notifies the internal std Condvar while the internal mutex is held (was: notify after the internal unlock), and the fields sit in one UnsafeCell, so a waiter unblocked by the bump may free the Condvar once the internal unlock has run, as ~condition_variable allows once the waiters are notified ([thread.condition.condvar]); unsafe in shim +2; no caller edits.`
- No UPSTREAM_BUGS row: upstream's two sites are correct (sec. 1).

## 6. Finding outside the task (reported to the COORD; not fixed, not numbered)

`shim::Mutex::release`, conc.rs 138-141:
- `*self.state() = false;` releases the internal std mutex at the end of the statement. Then `self.cv.notify_one()`
  touches the shim `Mutex` again.
- A thread that takes the lock in that gap does not need the notify: `try_acquire`, or `acquire` while it was contended
  on the internal std mutex. It can lock, unlock and free the object that holds the `Mutex` before the releaser's
  `notify_one`.
- C++ `std::mutex` (pthread) must tolerate destruction right after `unlock`; the shim does not.

A production path reaches it: the verify worker's teardown.
- The thread clears `verify_thread_id_` (577) and returns (579). The guard from 558 drops into `Mutex::release`.
- Meanwhile the owner's `Drop` → `destructor` poll (702) takes `verify_mutex_` in that gap, sees `None`, returns, and
  the `Box<tr_verify_worker>` is freed (716).
- The verify thread then runs `self.cv.notify_one()` on the freed worker.
- The fix has the same shape as step A: notify while the internal guard is held (`let mut l = self.state(); *l = false;
  self.cv.notify_one();`). RecursiveMutex::release (308-315) already notifies under its internal lock.
