# BUG-108 design: a waiter frees its promise while `set_value` still runs (worker 109-D108, COORD 109, cell A106)

Base: c637cc2f (branch A106-D108). Nothing was built or run for this note; the test in sec. 4 is written, not run.
Line numbers are those of c637cc2f.

**Summary.** The change is small: about 25 changed lines in `crates/libtransmission/src/shim/conc.rs` and no caller
edits. Every call site compiles unchanged, because the `set_value` receiver goes from `&mut self` to `&self` and
auto-ref covers that. The shim unsafe count goes up by 2: one `unsafe` block and one `unsafe impl Sync`. Shim files are
not counted by `scripts/count-unsafe.sh`. The test file adds 1 counted `unsafe` block.

**Correction to the OWNER's framing.** The shared state already lives in an `Arc` held by both ends
(`type Shared<T> = sync::Arc<...>`, conc.rs:420). That `Arc` does not protect these callers, because the waiter owns
both ends (the `Promise` and the `Future`). The setter has only a raw pointer into the waiter's frame.

A second point: making `set_value` finish all its touches before the notify is not enough on its own. A `&mut self`
receiver is *protected* (Stacked and Tree Borrows) for the whole call, so freeing the `Promise` before
`set_value` returns is UB even if the body touches nothing after the publish. The receiver has to carry no protector.

## 1. How the shared state stays alive: upstream against the shim

### Upstream: C++ `std::promise` / `std::future`

The shared state is heap-allocated and reference-counted. The promise holds one count and each future holds one.

libc++ (`/Library/Developer/CommandLineTools/SDKs/MacOSX.sdk/usr/include/c++/v1/future`), steps in order:
- `promise<R>::set_value` (1187-1198) reads the promise's own member `__state_` once, then calls
  `__state_->set_value(...)`. After that call starts, the promise object is never touched again.
- `__assoc_state<R>::set_value` (614-622) takes `unique_lock<mutex> __lk(__mut_)`, constructs the value, sets
  `__state_ |= __constructed | ready` and calls `__cv_.notify_all()` while still holding the lock. The lock is
  released when `__lk` is destroyed at the closing brace.
- The setter's last access to the shared state is therefore inside `pthread_mutex_unlock`.
- The waiter's `future::get` → `move()` (637-643) waits under the same mutex (`__sub_wait`). It returns once the
  setter has released the lock.
- `~future` and `~promise` (1171-1177) each call `__release_shared()`. The last one runs `__on_zero_shared`
  (607-612) and frees the state.

libstdc++ (from memory of `<future>`; no copy of the header on this host):
- `promise::set_value` calls `_M_state()._M_set_result(...)`.
- That publishes readiness with one atomic store-and-notify (`_M_status._M_store_notify_all(__ready, release)`).
- The store is the last memory access. The futex wake that follows works on an address, not on memory.

In upstream's callers both counts belong to the waiter: `loaded_promise` / `loaded_future` in tr_sessionLoadTorrents
(the C++ at session.rs:6894-6901) and `closed_promise` / `closed_future` in tr_sessionClose (6645-6651). So reference
counting does not keep the state alive across the setter's tail in upstream either. Upstream is correct for two other
reasons:
- (a) C++ allows an object to be destroyed while one of its member functions is still running, provided the function
  touches nothing after that point. `promise::set_value` reads `__state_` before the publish and nothing after it.
- (b) A mutex unlock can tolerate the mutex being destroyed right after the release. POSIX requires this
  (`pthread_mutex_destroy` rationale), and glibc and macOS libpthread provide it. The futex or ulock wake after the
  release store is a system call on an address and reads no memory.

### Shim (conc.rs, c637cc2f)

Layout:
- `PState` (408-413) and `type Shared<T> = Arc<(sync::Mutex<PState<T>>, sync::Condvar)>` (420).
- `Promise { sh: Shared<T>, future_taken: bool }` (423-426). `Future { sh }` (429-431).
- The state lives on the heap in the `Arc`. The last `Arc` drop frees it.

The callers that share a promise across threads keep the `Promise` itself in the waiter's stack frame (sec. 3, rows 1
and 2). The setter reaches it through a raw pointer and calls `(*p).set_value(v)`.

`set_value(&mut self, v)` (453-458):
- 454: lock.
- 455: assert.
- 456: store `Ready(v)`.
- 457: `notify_all` under the lock.
- 458: `}`. The guard is dropped here, which runs std `MutexGuard::drop`: `poison.done`, then the futex unlock
  (`swap(UNLOCKED, Release)`, the **publish point**), then `wake()` if the lock was contended, which is
  `futex_wake(&futex)` on the `Arc` heap. Then `set_value` returns. The `&mut self` protector lasts until that return.

The waiter's side:
- `Future::wait` (482-485) / `get` (473-481): `wait_while` returns as soon as it reacquires the mutex, which is
  possible right after the publish point. `get` then moves the value out.
- The caller drops the `Future`: the count goes from 2 to 1.
- The caller's frame ends and drops the `Promise`. `Promise::drop` (461-469) locks, sees the state is done, unlocks,
  and the count goes from 1 to 0, so the state is freed. Then the stack slot of the `Promise` is deallocated.

**The window** runs from the futex swap inside the setter's `MutexGuard::drop` (the drop at line 458) to the return
of `set_value`. Inside it there are two faults:
- (i) **The `Promise` bytes.** The setter holds a protected `&mut Promise`.
  - Under SB, the waiter's `Promise::drop` retag (`&mut`, a write-class reborrow) would pop that protected `Unique`.
    UB.
  - Under SB and TB, deallocating the slot while the protector is live is UB.
  - This is the fault Miri reports. It does not depend on any access after the publish.
- (ii) **The shared state.** The setter holds no `Arc` count of its own. If the waiter drops both ends inside the
  window, the state is freed before `wake()` reaches `futex_wake(&self.futex)`.
  - Natively this is the same tolerated syscall-on-an-address as upstream's (b).
  - Under Miri a futex wake on a freed allocation may also be reported (not verified).

## 2. The root change (shim/conc.rs only)

Goal: no caller has to move its promise. Make the `Promise` carry **no protector** on the setter's side, and keep the
shared state alive through the setter's tail with **the setter's own `Arc` count**.

This is the rule std relies on for `Arc::drop` and scoped threads (rust-lang/rust#55005). A shared reference to bytes
inside an `UnsafeCell` gets no protector:
- SB: `nonfreeze_protector: None`.
- TB: a `&T` with `T: !Freeze` is not retagged.

So the memory may be freed by another thread while a function that received such a `&T` is still running, as long as
that function no longer uses the reference.

Proposed code (replaces 422-469; `Future`, `get`, `wait`, `wait_for`, `packaged_task` unchanged):

```rust
/// `std::promise<T>`. BUG-108 [deviation: shim.conc.002]: every byte of the promise is in one `UnsafeCell`, so the
/// `&Promise` that `set_value` receives carries no protector (rust-lang/rust#55005): a waiter may free its promise as
/// soon as the value is published, while `set_value` has not yet returned (C++ allows the same for a member function
/// that touches nothing after that point).
pub struct Promise<T> {
    cell: std::cell::UnsafeCell<PromiseCell<T>>,
}

struct PromiseCell<T> {
    sh: Shared<T>,
    future_taken: bool,
}

// SAFETY: the cell is written only through `&mut Promise` (get_future, drop) and read through `&Promise` only by
// set_value's clone of the Arc, so shared `&Promise`s on several threads never race a write; the shared state is
// Send + Sync for T: Send, the bound the auto impl had before BUG-108
unsafe impl<T: Send> Sync for Promise<T> {}
// keeps the auto trait the promise had before BUG-108 (the UnsafeCell would remove it); poisoning is ignored throughout
impl<T> std::panic::RefUnwindSafe for Promise<T> {}

impl<T> Promise<T> {
    pub fn new() -> Self {
        Promise {
            cell: std::cell::UnsafeCell::new(PromiseCell {
                sh: sync::Arc::new((sync::Mutex::new(PState::Pending), sync::Condvar::new())),
                future_taken: false,
            }),
        }
    }
    pub fn get_future(&mut self) -> Future<T> {
        let c = self.cell.get_mut();
        assert!(!c.future_taken, "future already retrieved");
        c.future_taken = true;
        Future { sh: c.sh.clone() }
    }
    /// Sets the value and wakes the waiters. The promise is read only before the value is published (the clone below):
    /// from the unlock on, a waiter may already have freed it (BUG-108), so the rest runs on this call's own count of
    /// the shared state, which keeps the mutex and condvar alive through the unlock and its wake.
    pub fn set_value(&self, v: T) {
        // SAFETY: a shared read of the cell; it is written only through `&mut Promise`, which cannot exist while this
        // `&self` does
        let sh = unsafe { &*self.cell.get() }.sh.clone();
        let mut st = unpoison(sh.0.lock());
        assert!(!st.is_done(), "promise already satisfied");
        *st = PState::Ready(v);
        sh.1.notify_all();
        drop(st);
    }
}

impl<T> Drop for Promise<T> {
    fn drop(&mut self) {
        let sh = &self.cell.get_mut().sh;
        let mut st = unpoison(sh.0.lock());
        if !st.is_done() {
            *st = PState::Broken;
            sh.1.notify_all();
        }
    }
}
```

Why every caller gets the same guarantee:
- After the clone, `set_value` never uses `self`. The `&Promise` it holds is unprotected under SB and TB, so the
  waiter may retag, drop and free its promise at any point after the publish.
- The setter's own `Arc` count keeps the mutex and condvar alive through the unlock and `futex_wake`. The state is then
  freed by whichever thread drops the last count.
- Fault (i) and fault (ii) both go away. The guarantee is that of upstream's (a) and (b), stated in Rust terms.

Unsafe delta and rules:
- +1 `unsafe` block (the cell read) and +1 `unsafe impl Sync`, each with its own `// SAFETY:` line.
- `shim/` is excluded from `scripts/count-unsafe.sh`, so the script total does not change. The delta is stated in the
  DEV row.
- No `//|` lines: conc.rs is a shim of the C++ standard library (RULEBOOK R4.19), not a 1:1 port of C. It carries no
  `//|` lines today (`grep -n '//|' conc.rs`: none).

API effect:
- `set_value(&mut self)` becomes `set_value(&self)`. Every call site compiles unchanged:
  - `(*p).set_value(v)`, through a raw pointer;
  - `p.set_value(v)` on an owned promise;
  - `promise.set_value(v)` through a `&mut` parameter.
- `new`, `get_future(&mut self)`, `Default` and `Drop` keep their signatures. `Future` is unchanged.
- Auto traits are kept: Send (T: Send), Sync (T: Send, now an explicit impl), UnwindSafe, RefUnwindSafe (explicit impl),
  Unpin.
- One behaviour change: a value that was set but never taken may now be dropped on the setter thread, when the setter
  holds the last count. That is the same rule as C++ (the last holder of the shared state destroys it). No caller has a
  value with a thread-bound drop: the values are `usize`, `()` and `SendPtr<UPNPDev>`, and `SendPtr` is inert.

Alternatives rejected:
- **Per caller:** move the promise into the closure or a heap box (OWNER: fix the root, not each caller).
- **A setter handle:** `Promise::setter() -> PromiseSetter` owning an `Arc`. Clean, with no unsafe, but every caller of
  the shared-promise pattern changes, and its C++ shape changes with it.
- **`PhantomPinned` in `Promise`:** a `&mut T` to a `!Unpin` type carries no protector today. That would mean zero unsafe
  and no API change, but it rests on the interim `!Unpin` exemption that `UnsafePinned` (RFC 3467) is meant to replace,
  and the promise is not conceptually pinned.
- **Cloning the `Arc` first while keeping `&mut self`:** this removes fault (ii) only. The protector of fault (i)
  remains.

## 3. Class scan

Patterns, run with `grep -rn '--include=*.rs' -E ...` over `crates/`:
- (P1) `\bPromise\b|\bFuture<|set_value|get_future|packaged_task|conc::Future|conc::Promise`, excluding
  `AsyncFuture`.
- (P2) `//\|.*(std::promise|std::future|std::packaged_task|std::async|condition_variable)`, to find every upstream
  promise, future or condvar site, including the ones the port replaced.
- (P3) `shim::Condvar|CondvarAny|Condvar::new|\bCondvar\b` and `notify_(one|all)\(`, for the shim's other wait/notify
  type. Each hit's `use` lines were checked to tell the shim `Condvar` apart from std's.

Shim `Promise`/`Future` users: 8. Two of them share a waiter-owned promise across threads.

| # | User (file:line) | Ownership | Root change covers it because |
|---|---|---|---|
| 1 | session.rs tr_sessionLoadTorrents 6909-6926 (promise 6909, future 6910, raw ptr 6913, wait 6925, get 6926); setter session_load_torrents 6887 `(*loaded_promise).set_value(n)` | **shared**: the promise is in the waiter's frame; the setter (session thread) holds a raw pointer. **The reported site.** | The setter's `&Promise` is unprotected and unused after the clone; its own `Arc` count covers the unlock. The waiter may return and free the frame at any point after the publish. |
| 2 | session.rs tr_sessionClose 6667-6680 (promise 6667, future 6668, ptr 6670, wait 6680); setter ClosePromiseGuard::drop 6628-6636 `(*self.0.get()).set_value(())`, reached through closeImplPart1 6432 → closeImplPart2 6551 → guard 6598 → post_final | **shared**, the same pattern | The same. Today it is also safe because the frame keeps `closed_promise` until after the session thread is joined (session_thread_'s drop among the member drops, 6700-6701, comment 6692; SAFETY comment 6631-6633). After the fix that argument is no longer needed for the promise. |
| 3 | port_forwarding_upnp.rs start_discover 511-521 (promise moved into the discover thread), deliver_discover_result 790-803 (`&mut` parameter, set_value 800); waiter: discover_future 208, is_future_ready 432-434 (wait_for 0), finish_discover `take().get()` | the setter owns the promise; the waiter holds only the `Future` | Not affected: the setter's own `Promise` holds an `Arc` count. It compiles unchanged (`&mut` auto-reborrows to `&`). |
| 4 | port_forwarding_upnp.rs tests 889-891, 899-901 | same thread | Not affected; compiles unchanged. |
| 5 | conc.rs packaged_task 500-509 | promise moved into the spawned thread | Not affected. |
| 6 | conc.rs tests promise_future 686-701, broken_promise 703-710 | moved, or same thread | Not affected; compiles unchanged. |
| 7 | tests/web_test.rs runWithinBudget 69-81 | promise moved into the helper thread (upstream also moves it) | Not affected. |
| 8 | tests/b67_sh_golden.rs 1121-1141 | same thread (`catch_unwind(AssertUnwindSafe(\|\| p.set_value(6)))` now captures `&p`) | Not affected. The panic text and the golden hash are unchanged (same asserts, same order). |

Upstream promises already replaced by std channels (no shim type, out of class): session.rs tr_sessionSet 5445-5470
(DEV session.301, mpsc), session.rs tr_sessionInit done_cv 4574/4643-4684 (mpsc), rpc_test.rs 553-564, 653-664, 741-752
(mpsc), utils show.rs 679-692 (mpsc). `std::async` sites use `shim::AsyncFuture` (join-based; the `JoinHandle` owns the
result): announcer_udp.rs 866/911, makemeta.rs 69/87, utils create.rs 602. That is out of class, since a join waits for
the task's whole return.

Shim `Condvar`, the other wait/notify type in conc.rs (147-226):
- Its `notify_all` (222-225) bumps the generation under its own mutex, unlocks, then calls `cv.notify_all()`. A waiter
  that sees the new generation may return before that last call. So the shim `Condvar` is safe only when the notifier
  keeps the `Condvar` alive (it holds an owning count) or holds the user lock that the waiter must reacquire.
  - session_thread.rs is_looping_cv_ (field 702, created 368, notify 593 after `guard.unlock()`, waits 408/449): the
    notifier `toggle_looping` runs in a closure that holds an `Arc` of the shared state (`me`, comment at 580-582).
    Covered.
  - verify.rs stop_current_cv_ (field 225, notify 566 under `verify_mutex_`, wait 649 through `lock.wait`): the waiter
    must reacquire `verify_mutex_`, which the notifier still holds. The worker outlives both (Drop 714-718 runs destructor(), which waits for its
    thread). Covered.
- The other `Condvar` hits are std's (web.rs:26, ev_loop.rs:29, port_forwarding_upnp.rs:941 test). session_thread.rs
  242-266 (libevent cond callbacks) has no Rust equivalent since RW-31f (EvLoop).
- STALE after parts 2 and 3: Condvar::notify_all and Mutex::release were changed; see DEV shim.conc.003 and shim.conc.004 in DEVIATIONS.md.
- No change is proposed for `Condvar`. Its keep-alive condition could be written into its doc comment, as a hardening
  candidate rather than a bug.

## 4. Miri test

The test is written in `crates/libtransmission/src/tests/bug108_regress.rs`, not run. The `mod` line is left for the
test commit: `pub mod bug108_regress;`, appended to `crates/libtransmission/src/tests/mod.rs`.

- One round has a `Promise<usize>` local to a block. `get_future` runs first, then a `SendPtr` to the promise goes to a
  spawned setter thread that calls `(*p).set_value(42)`. This is tr_sessionLoadTorrents' shape. The waiter waits,
  `get`s 42, and the block ends, which drops the promise and frees its slot. The setter is joined only after that.
- T1 `bug108_stack_promise_freed_after_get`: the waiter calls `wait()` then `get()`, as at session.rs 6925-6926.
- T2 `bug108_stack_promise_freed_after_poll`: the waiter loops on `wait_for(0)` and `yield_now()`, so it can be
  scheduled at every point of the setter's tail.
- Each test runs `ROUNDS = 64` rounds.
- Run with `scripts/miri.sh bug108_regress` (SB) and `MIRI_TREE=1 scripts/miri.sh bug108_regress` (TB).

**Why it should fail on the base.** Any round in which Miri's scheduler moves to the waiter between the setter's
unlock swap and the return of `set_value` gives:
- SB: "not granting access to tag … because that would remove [Unique …] which is strongly protected", at the waiter's
  `Promise::drop` retag, or a protected deallocation at the end of the block.
- TB: a protected deallocation at the end of the block. The retag is only a foreign read on a protected Reserved, which
  is allowed.

The window is about ten MIR terminators (MutexGuard::drop → futex unlock (→ wake) → returns), and Miri's default
preemption rate is 0.01 per terminator. So a round hits with a probability of a few percent, and 64 rounds per test (128
in all) make a miss on the default seed unlikely.

The run is repeatable: Miri's scheduler is seeded (`-Zmiri-seed`, default 0, and `scripts/miri.sh` does not set it).
For a given toolchain the same round fails every time.

Fallback if the base passes on the default seed:
- add `-Zmiri-many-seeds=0..64` at the default rate (not 0.1: see the run plan, section 7) to the run's MIRIFLAGS by hand. `scripts/miri.sh` is
  Track B, so it is not edited;
- or raise ROUNDS.

No `cfg(test)` hook is used: a hook would have to sit inside the base's `set_value`, which the base does not have.

**Why it passes after the fix.**
- The setter's `&Promise` carries no protector (an `UnsafeCell` receiver) and is used only before the publish. Under
  SB the waiter's retag pops an unprotected `SharedReadWrite`, which is never used again. Under TB there is no retag at
  all.
- Deallocating the slot meets no protector.
- The setter's own `Arc` count keeps the state alive through the unlock and wake. The last drop frees it, on either
  thread.

Natively (plain `cargo test`), both tests pass on the base as well. They are not ASan tests: the freed slot and the
`Arc` are not reused inside the window, and the futex wake is a syscall.

## 5. Commit plan and record text

The cell COORD runs these on the later task, in order on the unit branch:
1. **test**: `crates/libtransmission/src/tests/bug108_regress.rs` (on A106-D108 now) plus the `pub mod bug108_regress;`
   line. Run Miri SB and TB on the base: T1 and/or T2 fail with the protector error. Commit the logs as
   `docs/audit/batches/A106/BUG-108-miri-{sb,tb}-base.log`.
2. **fix**: conc.rs 422-469 as in sec. 2 (rustfmt). Then:
   - Miri SB and TB: both tests pass; logs `BUG-108-miri-{sb,tb}-after.log`.
   - `cargo test -p libtransmission --lib shim::conc` and `tests::b67_sh_golden` (golden hash unchanged),
     `tests::web_test`, the upnp unit tests and `tests::bug102` (the close paths). The b67 golden and the upnp/close
     tests are the module tests of the touched callers.
   - `scripts/count-unsafe.sh` (expected unchanged for shim; +1 from the test file).
3. **records**:
   - DEVIATIONS: the row below.
   - PLAN: the entry below, Status "fixed on A106 (A106-<unit> <commit>), not landed".
   - DECISIONS: one line choosing the `UnsafeCell` + `&self` form over the alternatives in sec. 2.
   - No ledger or UPSTREAM_BUGS row: upstream is correct by (a) and (b) of sec. 1.

**DEV row** (the line number is that of the struct after the fix):

`DEV shim.conc.002 | crates/libtransmission/src/shim/conc.rs | 422 | p6-fix | libtransmission/session.cc:1622-1623 | BUG-108 (A106): shim::Promise keeps its fields in one UnsafeCell and set_value takes &self (was &mut self): the &Promise of a setter that reaches a waiter's stack promise through a raw pointer carries no protector (rust-lang/rust#55005), and set_value reads the promise only before the publish (a clone of the shared state's Arc), finishing the unlock and wake on its own count, so the waiter may free the promise once the value is published, as a C++ promise may be destroyed once set_value touches it no more. Unsafe in shim +2 (the cell read; unsafe impl Sync for T: Send, the former auto bound); RefUnwindSafe kept by an explicit impl; no caller edits.`

**PLAN entry** (docs/audit/PLAN-units-bugs.md):

```
### BUG-108 a waiter frees its stack promise while `Promise::set_value` still runs on the setter thread (A106, OWNER; design 109-D108)
- What: shim::Promise::set_value took `&mut self`; the waiter (tr_sessionLoadTorrents, tr_sessionClose) owns the promise in its frame and returns from Future::wait as soon as the setter's unlock publishes the value, before set_value returns, then drops and frees the promise while the setter's protected `&mut` is live (SB/TB UB); the shared state's Arc counts are both the waiter's, so it may also be freed before the setter's futex wake.
- Where: `crates/libtransmission/src/shim/conc.rs` Promise 422-469 (set_value 453-458), Future::wait 482-485; callers session.rs 6887/6909-6926 (tr_sessionLoadTorrents), 6634/6667-6680 (tr_sessionClose). Design: `docs/audit/batches/A106/BUG-108-design.md`.
- Upstream: correct (a member function may run while its object is destroyed if it touches nothing after; mutex unlock tolerates destruction after release).
- Fix: root, in the shim only: the promise's fields in one UnsafeCell, `set_value(&self)` clones the Arc before the publish and never touches the promise after (DEV shim.conc.002). No caller edits; class scan: 8 shim Promise/Future users, 2 shared-stack (both covered), shim Condvar users covered by their own keep-alive (design sec. 3).
- Tests: `crates/libtransmission/src/tests/bug108_regress.rs` T1 `bug108_stack_promise_freed_after_get`, T2 `bug108_stack_promise_freed_after_poll` (Miri SB and TB; fail on the base, pass after).
- Evidence: `docs/audit/batches/A106/BUG-108-miri-*.log`.
- Status: open (design and test on A106-D108 <commit>; fix not written).
```

## 6. Findings outside the task (not fixed, not numbered)

- STALE after parts 2 and 3: the Condvar::notify_all finding below was fixed (DEV shim.conc.003, .004 in DEVIATIONS.md).

- conc.rs Condvar::notify_all 222-225: the `cv.notify_all()` after the generation unlock can run on a freed `Condvar`
  if a notifier ever holds neither the user lock nor an owning count. Both current users are safe (sec. 3). This is a
  documentation or hardening candidate only.
