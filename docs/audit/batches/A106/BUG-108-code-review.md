# BUG-108 part 1 code review (worker 109-RC108, COORD 109, cell A106)

Reviewed: `28782f31..bd556f84` (test cf27c03d plus the test body from 28782f31, fix e21699f7, records bd556f84).
Read only: nothing was built or run. Line numbers are those of bd556f84.

## Verdict

**ACCEPT WITH CHANGES.** The code change in `shim/conc.rs` is correct and closes both windows. Its `Sync` impl is
sound with the right bound. Auto traits and the API are kept for all 8 users. I found no compile error by reading.

Two MUSTs remain, neither in the code:
- M1: a record wrongly calls tr_sessionClose's wait unsound on the base.
- M2: the regression test's base failure is less likely than the design estimates, and the run plan's fallback
  (preemption rate 0.1) makes a hit almost impossible.

## Checks

### (1) Both windows removed: yes
- `set_value(&self)` (conc.rs:471-480) reads the promise once, at :474, by cloning the `Arc`. That is before the lock,
  so before the publish.
- After the publish (the futex swap inside `drop(st)`, :479), the setter touches only its own clone `sh`:
  - the condvar wake (:478);
  - the unlock and its futex wake (:479);
  - the final `Arc` decrement, which frees the state if it is the last count.
- `v` has been moved and `self` is never used again. The waiter cannot free anything the setter still uses.
- Protector (fault i):
  - `Promise` now has one field, `UnsafeCell<PromiseCell<T>>` (:426-428), so every byte is inside the cell.
  - Under SB, the `&Promise` receiver gets `SharedReadWrite` with no protector (the rust-lang/rust#55005 rule).
  - Under TB, a `&T` with `T: !Freeze` gets no protector either.
  - So the waiter's `&mut` retag in `Promise::drop`, and the `StorageDead` deallocation, meet only an unprotected
    tag that is never used again.
  - The `&PromiseCell` made at :474 is a temporary inside the call. `Arc::clone`'s protected `&Arc` ends before the
    lock.
- Shared state (fault ii): the setter's own count keeps the mutex and condvar alive through `notify_all` and the
  unlock wake.
- Data races (Miri's race detector counts deallocation as a write):
  - The setter's non-atomic read of the cell (:474) happens before its unlock (release).
  - The waiter acquires the same mutex in `wait`, `wait_for` and `get` before it can drop or free the promise.
  - So the read and the free are ordered (happens-before).
- Accepted reliance, not a finding: natively, rustc may still mark a `&!Freeze` argument `dereferenceable`. #55005
  stays open on that point, and std's `Arc::drop` relies on the same rule. No load happens after the publish, so no
  native effect is expected.

### (2) `unsafe impl<T: Send> Sync for Promise<T>` (conc.rs:435-438): sound, bound right
- Before the fix, auto `Sync` required `Arc<(Mutex<PState<T>>, Condvar)>: Sync`, which requires `PState<T>: Send`,
  which requires `T: Send`. The explicit bound is the same. `T: Sync` is not needed, because the value only moves
  through the `Mutex`.
- Through `&Promise`, the cell is only read (:474). Writes need `&mut` (`get_future` :462-466, `Drop` :483-490):
  - safe code cannot run `get_future` or `Drop` while another thread holds a `&Promise`;
  - so no race on the `UnsafeCell` is possible from safe code.
- New in safe code: two threads can now call `set_value` at the same time on a shared `&Promise`.
  - Both only read the cell and then serialize on the mutex.
  - The second one panics with "promise already satisfied". C++ throws in the same case.
  - That is not a data race.
- Racing `get_future` against `set_value` is impossible in safe code (`&mut` against `&`). Through raw pointers it is
  the caller's contract, as before.

### (3) Auto traits, API, Drop: kept
- `Send` is unchanged (`UnsafeCell<X>: Send` iff `X: Send`, which means `T: Send`).
- `UnwindSafe` is unchanged (`Arc<X>: UnwindSafe` for `X: RefUnwindSafe`).
- `RefUnwindSafe`:
  - The explicit unconditional impl (:440) matches the old auto impl.
  - Before, `Mutex<_>` and `Condvar` were `RefUnwindSafe` unconditionally, so `Arc<..>` and `Promise` were as well.
- `Unpin` is unchanged.
- Variance is unchanged: `T` was already invariant through the `Mutex`'s `UnsafeCell`.
- `Freeze` is lost. No `const` or `static` holds a `Promise`, so this has no effect.
- The 8 users compile unchanged. Each has a `get_future`, so no `let mut` becomes unused:
  - by raw pointer: session.rs:6634, session.rs:6887, the test at bug108_regress.rs:34;
  - owned: conc.rs:530 (`move` closure), conc.rs:714 and :720, web_test.rs:81, b67_sh_golden.rs:1124 and :1141;
  - `catch_unwind(AssertUnwindSafe(|| p.set_value(6)))` (b67_sh_golden.rs:1126) now captures `&p`;
  - through `&mut`: port_forwarding_upnp.rs:800 auto-reborrows.
- Dropping a promise without `set_value` behaves as before (conc.rs:483-490): `Broken` and `notify_all` under the
  lock, so the `broken_promise` test and the b67 p6/p7 lines are unchanged.

### (4) The test (bug108_regress.rs): right shape, base hit uncertain (M2)
- Shape: two threads, a stack promise reached through `SendPtr`, and the promise freed at the end of the block before
  the setter's join. This exercises the window, and after the fix both tests must be clean.
- Stated base reason: the protected `&mut` is popped by the `Promise::drop` retag (SB) or meets the deallocation
  (SB and TB). The reason is right.
- The probability is overestimated (design sec. 4: "a few percent" per round):
  - A hit needs two things, not one. First, a preemption inside the setter's tail of about 10 terminators: about
    10·p. Second, the waiter must then run uninterrupted from its wake all the way to `Promise::drop`, because any
    preemption sends control back to the setter, which returns and ends the protector.
  - That path is long. In T1 it covers the condvar or futex return, the relock, `wait_while`, the unlock, all of
    `get()` (`wait` again, lock, `mem::replace`, unlock), the `Future`'s `Arc` drop and `assert_eq!`. Call it N, a
    few hundred terminators. Under TB it also includes the drop body up to the `StorageDead`.
  - Per round: P ≈ 10p·(1−p)^N. At p = 0.01 and N = 200 to 400, that is about 0.2% to 1.3%. Over 64 rounds a test
    hits with a probability of about 12% to 57%.
  - So a miss on the default seed is plausible.
- The run plan's fallback works against itself:
  - At p = 0.1 (`BUG-108-run-plan.md:22`, design :277), (0.9)^N is about 0: the waiter is always preempted back to
    the setter before it reaches the drop.
  - The optimum is p ≈ 1/N, that is the default rate or lower.
- Determinism:
  - T1 makes no clock calls, so it is repeatable for one toolchain and default seed.
  - T2 calls `wait_for(0)`. That calls `Instant::now`/`elapsed`, and `scripts/miri.sh:45-46` runs with
    `-Zmiri-disable-isolation`, so the clock is the real one. The branch inside `wait_timeout_while` (`Some(0)` vs
    `None`) can change between runs, and with it the schedule. The comment at bug108_regress.rs:11-13 ("a run is
    repeatable") holds for T1 only.
- Many seeds: needed, at the default rate. See M2.

### (5) Booking: right
- `scripts/count-unsafe.sh:4` (header) and `:16` (`if len(rel) > 3 and rel[3] == "shim": continue`) skip
  `crates/*/src/shim/**`.
- So the +2 (the block at conc.rs:474 and the `unsafe impl` at :438) is not in the script total.
- Booking it in DEV shim.conc.002 ("Unsafe in shim +2") is the right record. D-610 keeps shim as a separate figure;
  see PLAN-units-hk.md:176.
- The script does count the test's block (bug108_regress.rs:34), so the script total goes +1 (tests). Its
  `// SAFETY:` is directly above.

### (6) Records
- "Written, not run" status: DEV shim.conc.002 (DEVIATIONS.md:556) and PLAN :696 say so.
- But PLAN :694 states "fail on the base, pass after" as a fact (S3).
- BUG-102 caveats:
  - DEV session.626 (DEVIATIONS.md:2448) is right. It names only tr_sessionLoadTorrents.
  - PLAN-units-bugs.md:674 is wrong for tr_sessionClose (M1).

### (7) Compile, by reading: no error found
- `unsafe { &*self.cell.get() }.sh.clone()` is valid in a `let` initializer.
- `get_mut()` on `&mut self` in `get_future` and `Drop` is fine.
- The `RefUnwindSafe` impl on a local type is allowed.
- `Promise` and `SendPtr` are re-exported from `shim` (mod.rs:27-29, :39).
- `SendPtr::get(self)` works on a `Copy` value.
- `crate::shim::time::milliseconds(0)` is the tuple constructor.
- `let p = p;` inside a `move` closure (bug108_regress.rs:30): clippy `redundant_locals` skips by-value closure
  captures, and bug100_miri_model.rs:180 uses the same form.

## MUST

- **M1** `docs/audit/PLAN-units-bugs.md:674`, and the "What" line at :689: the claim that the promise wait in
  **tr_sessionClose** is not sound until BUG-108 is wrong.
  - tr_sessionClose's frame keeps `closed_promise` until after `session_thread_`'s drop has joined the session
    thread: the member drops at session.rs:6693-6702, and the SAFETY comment at 6631-6633.
  - So the setter's `set_value` has returned before the promise is retagged or freed.
  - The design itself says so (BUG-108-design.md sec. 3, row 2: "Today it is also safe").
  - Fix: limit the caveat and the "What" line to tr_sessionLoadTorrents. tr_sessionClose may stay listed as a
    covered user.
- **M2** Test strength and run plan:
  - (a) Before landing, show the base failure (cf27c03d) in miri.sh's normal configuration, or record the exact
    seed and flags that fail.
  - (b) Change the fallback in `BUG-108-run-plan.md:22-26` and design :277: use `-Zmiri-many-seeds` at the default
    rate (or a lower rate such as 0.005), never 0.1.
  - (c) If no seed fails, raise `ROUNDS` (bug108_regress.rs:20), or apply S2 first.

## SHOULD

- **S1** conc.rs:472-473 SAFETY: "`&mut Promise` ... cannot exist while this `&self` does" is false in exactly the
  BUG-108 case: the waiter's `Drop` forms a `&mut` while this `&self` is still live. Say what actually holds: no
  `&mut Promise` exists during this read, because the waiter touches the promise only after the publish, which comes
  after this read.
- **S2** bug108_regress.rs:22-46: shorten the waiter's path to the free.
  - End the promise's block right after `wait()` / the poll loop returns, and call `future.get()` after the block.
  - This cuts N by about half, so a hit per round becomes several times more likely.
  - It still matches the tr_sessionLoadTorrents class: the promise is freed right after the wait.
- **S3** PLAN-units-bugs.md:694 says "(Miri SB and TB; fail on the base, pass after)". Write "expected to fail on
  the base (not run)" until the logs exist. Phrase the T1/T2 comments (bug108_regress.rs:50-52, :60-61) the same
  way.
- **S4** bug108_regress.rs:11-13: "repeatable" holds for T1 only. T2 reads the real clock under
  `-Zmiri-disable-isolation` (see check 4). Say so.
- **S5** The PLAN BUG-108 Evidence line (:695) has no unsafe figures, unlike its neighbours. Add:
  "count-unsafe.sh: production 0, tests +1 (bug108_regress.rs:34); shim/ +2 (separate figure, D-610; DEV
  shim.conc.002)".

## Findings outside the task (not fixed, not numbered)

- session.rs:6631-6633 (ClosePromiseGuard SAFETY): "outlives this `&mut`" is stale. After e21699f7 the call takes
  `&Promise`.
- session.rs:6886 (SAFETY before `(*loaded_promise).set_value`): "live for the duration of this access" is no longer
  what holds, and no longer needed. After the fix the promise must be live only until set_value's clone, before the
  publish. tr_sessionLoadTorrents may free it before set_value returns.
