# BUG-108 whole-unit review: `shim/conc.rs` parts 1-3 (worker 110-RV108w, COORD 110, cell A106)

Reviewed: branch A106-D108 at 924143a7 (`git diff 15212a09..924143a7 -- crates/libtransmission/src/shim/conc.rs`, the three
`bug108*_regress.rs` tests, DEV shim.conc.002-.004, PLAN BUG-108, `BUG-108-design.md`, `BUG-108-run-plan.md`, the R108 Miri
logs, earlier reviews A106-RC108 de68bcb9 and A106-RV108c 47f96502). Read only: nothing was built or run (no build, no
docker, no Miri by this worker). Line numbers are those of 924143a7. std and Miri internals cited below are by reading
from memory (no rust-src on the host; the pinned nightly-2026-11-10 library source was not opened); they are marked so.

## Verdict

**ACCEPT WITH CHANGES.** The code of all three parts is correct and closes the three windows it targets; no code change
is required. The two MUSTs are records: what was run is under-stated and some evidence is not cited (M1), and the
"the unlock is the last access" claim leaves out the std unlock tail, which has to be recorded as an accepted reliance (M2).

## 1. The three parts

| Part | Code (924143a7) | Window closed | How |
|---|---|---|---|
| 1 Promise (e21699f7, review fixes 0deb334d) | 465-535 | the waiter frees its stack promise while `set_value` is still running (protected `&mut Promise`, SB+TB), and the shared state is freed before the setter's wake | every promise byte is in one `UnsafeCell`, so the `&Promise` receiver gets no protector (SB `nonfreeze_protector: None`; TB has no protector on `Cell` bytes); the promise is read once (517), before the publish; the lock, notify, unlock and wake run on the setter's own `Arc` count `sh`, which is dropped at 523 after the unlock |
| 2 Condvar (b9b80d84) | 165-269 | (A) the `cv.notify_all()` ran after the generation unlock, so a waiter unblocked by the bump could free the Condvar before that call; (B) the protected `&Condvar` had frozen padding (SB seed 84 log: `<516117> is this argument conc.rs:222 notify_all(&self)`) | (A) notify at 265 while `g` is held, so the waiter sees the new generation only after the unlock at 268; (B) the fields are in one `UnsafeCell`, so no protector covers any byte of the Condvar |
| 3 Mutex (04451801, then root 579f9f8c) | 68-163 | (A) `notify_one` ran after the internal unlock (base 138-141); (B) the protector on `release`'s `&Mutex` covered frozen padding at offset 6 (seed 55 log: TB `deallocation ... at alloc[0x6]`, SB `[SharedReadOnly ...] strongly protected`, argument at bug108_mutex_regress.rs:38 `drop(g)`) | (A) notify at 159 while `l` is held; (B) one `UnsafeCell` as in part 2. The first form (A only) failed at seed 55 exactly on (B); the root form removes the protector, so the seed-55 report cannot recur as long as nothing in the tail is protected (see S1) |

The seed-55 failure is fully explained by (B): the bytes at offset 6-7 are the padding of `sync::Mutex<bool>` (4-byte futex,
1-byte poison flag, 1-byte `UnsafeCell<bool>`, padded to 8). `visit_freeze_sensitive` treats them as frozen, so the
`&Mutex` argument of `release` kept a strong protector on them until `release` returned. With the whole `MutexState`
inside the shim's `UnsafeCell`, those bytes are inside a cell when seen from `&Mutex`, and there is no protector.

## 2. Checks

### 2.1 Every `unsafe` has a true `// SAFETY:` directly above
| Line | Item | SAFETY text | True? |
|---|---|---|---|
| 84 | `unsafe impl Sync for Mutex` | 82-83 | yes: no `get_mut`/`&mut` on `Mutex.0` anywhere in the file; `MutexState` is `Sync` (std Mutex<bool>, std Condvar) |
| 101 | `&*self.0.get()` in `Mutex::inner` | 99-100 | yes: same reason; the shared reference is only ever shared |
| 181 | `unsafe impl Sync for Condvar` | 179-180 | yes, as 84 |
| 198 | `&*self.0.get()` in `Condvar::inner` | 196-197 | yes, as 101 |
| 481 | `unsafe impl<T: Send> Sync for Promise<T>` | 478-480 | yes: the cell is written only in `get_future`/`Drop` through `&mut`; through `&` it is only read (517); the bound equals the former auto bound (`Arc<(Mutex<PState<T>>, Condvar)>: Sync` iff `T: Send`); `T: Sync` is not needed, because `T` only moves through the Mutex |
| 517 | `&*self.cell.get()` in `set_value` | 515-516 | yes (RC108 S1 applied): no `&mut Promise` exists during the read; a raw-pointer caller's waiter retags/frees only after the publish |
| 128/135/142 | `pub unsafe fn lock_raw/unlock_raw/try_lock_raw` | `# Safety` doc sections | unchanged by BUG-108; no caller in `crates/` outside conc.rs tests |
| 781/784/787/790 | test blocks | directly above each | unchanged |

The shim figure from reading the diff: lines containing `unsafe` in conc.rs, 7 at c637cc2f, 11 at 04451801, 13 at 579f9f8c
(+2 per part: one cell read, one `unsafe impl Sync`). This agrees with DEV .004 and PLAN. `scripts/count-unsafe.sh` skips
`shim/`, so the counted delta is +3, one block per test file; each has its `// SAFETY:` directly above
(bug108_regress.rs 31-34, bug108_condvar_regress.rs 30-33, bug108_mutex_regress.rs 30-35).

### 2.2 No `&mut` aliasing; no reference outlives the object across the notify or wake
- `Mutex`, `Condvar`: the cell is never accessed mutably. `inner()` returns `&State` tied to `&self`; it is a plain
  return-value retag, not a function-entry retag, so it has no protector. Drop glue on the owner's side runs only after
  every borrower has returned (the caller contract, as in C++), except in the tails covered by §4.
- `Promise`: `&mut` only through `get_mut` in `get_future` (506) and `Drop` (528). `set_value` makes a temporary `&PromiseCell`,
  clones `sh` and drops the reference before the lock. After the publish no reference into the promise is used.
- In the post-unlock tails (`release` 160-162, `notify_all` 266-268) the live references are: `self` (all bytes in a cell, so
  no protector), `st` (no longer used), and the guard's internal `&sync::Mutex<_>` inside `MutexGuard::drop`. That last
  one is a field behind a `&mut MutexGuard`, so it is not retagged at drop entry. Inside the drop, std makes the
  function-entry references `&Flag` (poison.done) and `&sys::Mutex` (unlock); both are atomics, all bytes in a cell, so
  neither has a protector. The one remaining reference the tail creates after the release store is std's own (§4, M2).
- `set_value` uses `drop(st)` (522), which passes the guard by value. With Miri's default retag-fields, the guard's
  `&sync::Mutex<PState<T>>` field is then retagged with a protector for the whole `mem::drop` call, including the unlock.
  That is harmless here, because `sh` (the setter's own count) keeps the allocation alive until 523 (reading of Miri's
  retag visitor, from memory). The same `drop(l)` written in `Mutex::release` or `Condvar::notify_all` would bring back
  the seed-55 class (S1).

### 2.3 Sync / Send / RefUnwindSafe
- `Send` of `Mutex`, `Condvar`, `Promise` stays automatic (`UnsafeCell<X>: Send` iff `X: Send`), with the same conditions as before.
- `Sync` is explicit and sound (2.1).
- `RefUnwindSafe`: the explicit unconditional impls restore what the auto impls gave before (std `Mutex<T>` and `Condvar` are
  unconditionally `RefUnwindSafe`). `UnwindSafe` of `&Mutex`, `&Condvar` and `Arc<..>` follows from it.
- `Freeze` is lost on all three types. No `const` holds one, and no `static` holds a shim `Mutex` or `Condvar`. `const fn new` is
  kept. The only static is the `RecursiveMutex` in log.rs 350-355, which is unchanged.

### 2.4 Caller-visible behaviour
- `set_value(&mut self)` becomes `(&self)`. All 8 users compile unchanged (RC108 check 3). An untaken value may now be
  dropped on the setter thread (the C++ rule: the last holder destroys it). Values are `usize`, `()` and `SendPtr`.
- Notify under the internal lock (parts 2 and 3): a woken thread now waits for one internal unlock. There is no semantic change; the
  shim makes no fairness promise, before or after.
- `Debug` becomes opaque (`UnsafeCell { .. }`). The holders of a shim `Mutex`/`Condvar` (verify.rs 225/242 `Locked`,
  session_thread.rs 702-703 `tr_session_thread_impl__Shared`) derive no `Debug`, and no golden prints one.
- C++ comparison: std::mutex may be destroyed right after `unlock` (POSIX `pthread_mutex_destroy` rationale). std::condition_variable
  may be destroyed once all waiters are notified ([thread.condition.condvar] `~condition_variable`; RV108c §2). For std::promise,
  libc++ `set_value` reads `__state_` once and touches nothing after (design §1). Upstream callers: verify.cc:142
  notifies under `verify_mutex_`; in session-thread.cc:241-245 the notifier owns the object.

### 2.5 Tests: can fail on base; cannot pass vacuously
| Test | Base failure shown | Head | Vacuity |
|---|---|---|---|
| bug108_regress T1/T2 | SB: many seeds 0..63, T1 UB `[Unique ...] strongly protected` (R108-miri-many-seeds-base.log); TB: default seed T2 UB `deallocation ... is forbidden` (R108-miri-tb-base.log) and many seeds T1. SB default seed clean (R108-miri-sb-base.log) | clean, 0..63 SB+TB (R108-miri-many-seeds-after.log rc=0) | the setter is joined after the free; `get()==42` is asserted; the waiter frees right after the wait (S2 of RC108 applied) |
| bug108_condvar_regress T1/T2 | SB only, seed 84 of 0..127 at rate 0.02 (R108-miri-many-seeds-p2-base-x2-sb-rerun.log); TB not shown; seeds 0..63 clean on both | the root form (b9b80d84) is not run to completion: default seed clean (R108-miri-{sb,tb}-after.log); the many-seeds run stopped at seed 55 on the part 3 test (R108-miri-many-seeds-p23-after.log) | the waiter holds the user lock before the notifier is spawned, so the flag is set only after the waiter's `release()` inside `park`; `park(None)` returns only when the generation changes; Miri injects no spurious wakeups. Not vacuous |
| bug108_mutex_regress T1 | default seed, SB and TB (R108-miri-{sb,tb}-base-mutex.log, FAIL rows=1) | the first form fails at seed 55 (SB+TB); the root form 579f9f8c is not run | the main thread can lock only after the releaser's release; it frees the Box before the join. Not vacuous |

Strength limits (not MUSTs):
- All base failures shown are the protector half (B). Whether the tests also kill a regression of half (A)
  (notify after the internal unlock, with the cell kept) has not been shown. For part 3 such a hit needs the main thread
  to be contended on the internal std mutex, not parked in `cv.wait`, at the releaser's statement end, which is rare (S2).
- At the default seed, `scripts/miri.sh` does not fail the base for part 1 under SB, nor for part 2 at all, so a CI regression of those
  parts would only show under many seeds (S5).

## 3. Records

- DEV shim.conc.002 says "Written, not run", and PLAN BUG-108 says, in its "Tests" line, "expected to fail on the base and pass after; not run".
  Part 1 has been run: base UB under SB and TB, head clean over 64 seeds under SB and TB (logs in 2.5). That under-states what was done (M1).
- DEV .003 says "Fix written, head not run". The head was run at the default seed (clean), and the many-seeds run was cut
  short by the part 3 failure (M1).
- DEV .004 and the PLAN part 3 bullet do not cite the part 3 base failure (R108-miri-{sb,tb}-base-mutex.log, default seed,
  both flavours) (M1).
- PLAN "Evidence: pending; planned `BUG-108-miri-*.log`": the logs that exist are `R108-*.log` (M1).
- The PLAN part 2 bullet and the bug108_condvar_regress.rs / bug108_mutex_regress.rs headers cite
  `docs/audit/batches/A106/BUG-108-condvar-review.md`. That file is only on A106-RV108c (47f96502), and the part 1 review
  `BUG-108-code-review.md` is only on A106-RC108. Neither is on A106-D108 (M1).
- "Written, not run" is correct for the part 3 root form (579f9f8c) and for the native, module, fmt and count-unsafe steps (run plan §8).
- The shim figure is given apart from count-unsafe (PLAN Evidence; DEV .004 11 -> 13). It is correct (2.1).
- DEV line fields are stale: .002 gives 426 (the struct is at 469, marker 465), .003 gives 147 (171, marker 166), .004 gives
  79 (74, marker 69) (S3). The neighbouring row .001 (755, marker 246) shows the file never kept these exact.

## 4. Std unlock tail (M2)

Every shim notify now ends with an unlock of a std mutex inside the object that a woken thread may free. For std's
futex mutex, the unlock is the following (std/src/sys/sync/mutex/futex.rs, from memory):
`if self.futex.swap(UNLOCKED, Release) == CONTENDED { self.wake() }`, with `#[cold] fn wake(&self) { futex_wake(&self.futex) }`.
The swap is the release. After it, std still makes two function-entry references (`&self` of `wake`, `&AtomicU32` of
`futex_wake`) before the syscall.

The woken thread can take the lock without that wake. It sets CONTENDED, and its `futex_wait(.., CONTENDED)` then returns
at once because the swap has already changed the value (EAGAIN). It then spins, swaps, and owns the lock. In the part 3
test it then locks, unlocks and frees the Box; in part 2 it returns from `park` and frees the Condvar.
- **Natively**: the wake is a syscall on an address and reads no memory. This is the POSIX destroy-after-unlock
  tolerance that upstream relies on. The macOS std uses a pthread mutex, which must provide it.
- **In the Rust model**: the two retags happen on an allocation that may already be freed. Miri checks that a reference
  is dereferenceable at retag, so it can report UB inside std's `wake`/`futex_wake` at such a schedule. It needs the
  releaser to be preempted between the swap and `wake`, while the other thread runs its whole path to the free. That is rare,
  and no R108 log shows it.
- `Arc<std::sync::Mutex>` never meets this case in safe code, because the unlocker's guard borrows from its own count.
  The shim, like C++, promises more than std documents.

So "its unlock is the last access to this Mutex/Condvar" (conc.rs 160-161, 266-267; DEV .003/.004) holds natively but not
in the Rust model. This is not a regression: the base had this tail and worse. It is a reliance that has to be
written down (M2). Part 1 does not have it, because the setter's own `Arc` count covers its unlock.

## MUST

- **M1 (records)**: PLAN BUG-108 (Tests, Evidence, Status) and DEV shim.conc.002/.003/.004 must state what was run and cite the
  R108 logs, as in §3. That covers: part 1 base UB under SB and TB and head clean over 64 seeds; part 2 base UB under SB at seed 84,
  not shown under TB, head clean at the default seed and not run to completion over many seeds; part 3 base UB at the default seed
  under SB and TB, the first form failing at seed 55, the root form not run. Also land `BUG-108-condvar-review.md`
  (A106-RV108c) and `BUG-108-code-review.md` (A106-RC108) with the unit, or drop the citations.
- **M2 (std unlock tail)**: DEV .003 and .004 (one clause each) must record the accepted reliance of §4: after the internal
  release store, std's futex unlock still enters `wake(&self)` and `futex_wake(&AtomicU32)` on memory a woken thread may
  have freed. This is safe natively (a syscall on an address, as POSIX) and can be reported by Miri inside std at a rare
  schedule. Tell the run worker of run plan §8 the signature, so that it is not misread as a shim defect: UB at a retag in
  `std::sys::sync::mutex::futex::Mutex::wake` or `futex_wake`, reached from `Mutex::release` / `Condvar::notify_all`. If the
  OWNER does not accept the reliance, the alternative is a ruling on an `Arc`-held state or an address-only wake, not a
  change inside this unit.

## SHOULD

- **S1** conc.rs 160-161 and 266-267: add to each comment that the guard must stay an implicit end-of-scope drop. An
  explicit `drop(l)` / `drop(g)` passes the guard by value, and retag-fields then protects the guard's
  `&sync::Mutex<_>` (frozen padding at offset 6-7) through the unlock: the seed-55 class again.
- **S2** In the pending run (run plan §8), add one mutation per part 2 and 3: keep the cell, but move the notify back after the
  internal unlock. Record whether many seeds at 0.02 kill it. If they do not, write that half (A) is guarded by reading only.
- **S3** Update the DEV line fields to 469 / 171 / 74 (or to the markers 465 / 166 / 69).
- **S4** bug108_mutex_regress.rs 20-21 ("After the fix (notify under the internal guard)") and the run plan §7 sentence "owner ruled
  0 unsafe": name the root form (one `UnsafeCell` plus the notify under the guard) as the fix.
- **S5** PLAN BUG-108: state that the part 1 SB and part 2 tests catch a regression only under many seeds (rates per run plan §7),
  not in a default-seed `scripts/miri.sh` pass.

## Findings outside the unit (not fixed, not numbered)

- crates/libtransmission/src/shim/conc.rs 278-283, 351-358: `RecursiveMutex` keeps bare fields. `release(&self)` holds a
  strong protector over frozen padding: the padding of `sync::Mutex<Owner>` and the tail after `cv`. That protector spans
  the internal unlock, so a thread that frees a `RecursiveMutex` right after locking it would hit the seed-55 class under
  Miri. The notify itself is under the guard, so this is native-safe. No current reach: every holder is an `Arc` that the
  guard owns (session.rs 1710-1726, 3395, 8280; torrent.rs 462-470; session_thread.rs 784, 907, 1029; webseed.rs 246, 580-663)
  or the static log_state (log.rs 350-355). Hardening candidate only.
- docs/audit/batches/A106/BUG-108-design.md §3 last bullet and §6 ("No change is proposed for `Condvar`") are stale
  after parts 2 and 3. The design is part 1's, and a one-line pointer to PLAN BUG-108 parts 2 and 3 would avoid misreading.

## WHOLE-FILE NOTIFY STATEMENT (conc.rs at 924143a7)

conc.rs contains no `unpark` and no direct futex call. Every wake goes through a std `Condvar::notify_*`, or through the
futex wake inside a std `MutexGuard`/`RwLock` guard drop (std unlock: release swap, then `wake` if contended).

| # | Line | Function | Lock / guard held at the call | Memory the call touches | Why the object is alive there |
|---|---|---|---|---|---|
| 1 | 159 | `Mutex::release` `st.cv.notify_one()` | internal guard `l` on `MutexState.locked` (shim flag just cleared) | the internal std Condvar's futex word (fetch_add) plus a futex wake on it, inside the shim Mutex | any thread that could free it must first take `locked`, which `l` holds; the caller of `release` holds the shim lock until here (contract of guard / `unlock_raw`) |
| 2 | 162 (end of scope) | `Mutex::release`, drop of `l` | none after the release swap | std unlock: swap on `locked`'s futex, then, if contended, `wake(&self)` → `futex_wake` on that address | up to the swap: as row 1. After the swap the object may be freed by the thread that took the lock: natively a syscall on an address only; in the Rust model std's two retags (§4, M2) |
| 3 | 259 | `Condvar::notify_one` | (delegates to row 4) | as row 4 | as row 4 |
| 4 | 265 | `Condvar::notify_all` `st.cv.notify_all()` | internal guard `g` on `CondvarState.generation` (just bumped) | the internal std Condvar futex word plus a wake-all on it | a waiter can leave `park` only after it re-takes `generation` (`wait_while` / `wait_timeout_while` / 211), which `g` holds; the notifier entered with a live `&Condvar` (caller contract, as C++: an owning count or the user lock, RV108c §1) |
| 5 | 268 (end of scope) | `Condvar::notify_all`, drop of `g` | none after the swap | std unlock of `generation` plus a conditional futex wake | as row 2 |
| 6 | 356 | `RecursiveMutex::release` `self.cv.notify_one()` | internal guard `st` on `RecursiveMutex.st` | the internal std Condvar futex word plus a wake | an acquirer must take `st` first; the caller holds the recursive lock until here, and every holder keeps it alive by `Arc` or a static (outside-unit finding) |
| 7 | 358 (end of scope) | `RecursiveMutex::release`, drop of `st` | none after the swap | std unlock plus a conditional wake | no current path frees a `RecursiveMutex` while a guard is releasing it (the `Arc` is held by the guard, `RecursiveRawGuard`, or the borrow's owner); otherwise as row 2, plus the protected `&RecursiveMutex` under Miri |
| 8 | 521 | `Promise::set_value` `sh.1.notify_all()` | `st` on the shared state's std Mutex | the shared state's std Condvar on the `Arc` heap | the setter's own count `sh` (cloned at 517) |
| 9 | 522 | `Promise::set_value` `drop(st)` | none after the swap | std unlock plus a conditional wake on the `Arc` heap | `sh` is dropped only at 523, after the unlock, so the allocation is alive through the swap and the wake. The promise itself is not touched after 517 |
| 10 | 523 (end of fn) | `Promise::set_value`, drop of `sh` | none | the `Arc` strong count (fetch_sub; frees if last) | the `Arc` protocol: `sh` is a counted owner |
| 11 | 532 | `Promise::drop` `sh.1.notify_all()` | `st` on the shared state | the shared state's Condvar | the `Arc` field of the promise (`&mut self`) is dropped only after `Drop::drop` returns |
| 12 | 534 (end of `if` scope) | `Promise::drop`, drop of `st` | none after the swap | std unlock plus a wake | as row 11 |
| 13 | 104-114, 149-153 (incl. 151 `cv.wait`, which unlocks inside), 204-211 (incl. 208/209 waits), 305-319, 333-349 (incl. 347), 541-550, 554-560 | lock-side guard drops and wait-internal unlocks in `try_acquire`, `acquire`, `park`, `Future::get/wait/wait_for` | the thread is a locker or waiter on the object | std unlock plus a conditional wake on the object's own internal mutex | the calling thread is inside a method on the object. Freeing an object that a thread is blocked on or locking is outside the contract (C++ UB too). Future: its own `sh` count |
| 14 | 382-393 guards; dropped at the callers | `SharedMutex` (std `RwLock`) | the shared or exclusive lock | std RwLock unlock and its writer/reader wakes | `SharedGuard`/`ExclusiveGuard` borrow the `SharedMutex` for `'a` (safe Rust: alive until the drop returns) |
| 15 | 47 / 64 / 136 / 441 / 446 | `Guard::unlock`, `Guard::drop`, `unlock_raw`, `lock_all` back-off drops | they call `release` | rows 1-2 or 6-7 | as rows 1-2 or 6-7. For `RecursiveRawGuard` the guard's own `Arc` (field `m`) outlives `release` |
| 16 | 573, 599 / 614, 624 | `packaged_task` / `async_launch` threads, joins | none | std thread packet (`Arc`), owned by the `JoinHandle` | std-owned; no shim notify |

**Verdict: no notify, wake or condvar call in conc.rs touches freed memory natively. In the Rust model, the only remaining
site is the std futex-unlock tail after the release swap in rows 2 and 5 (and 7 with no current reach). There std's
`wake(&self)` / `futex_wake(&AtomicU32)` may retag an internal mutex that the woken thread has already freed. This is a
std-internal reliance, to be recorded (M2), not a shim access.**
