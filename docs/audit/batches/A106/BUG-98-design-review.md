# BUG-98 design r1 review (106-RD98, opus, read only, no build)

Reviewed: docs/audit/batches/A106/BUG-98-design.md (A106-D98 f574bbc7) against the code at 15212a09 and
upstream/libtransmission/timer-ev.cc. Every claim below was re-derived from the code. Lines are of 15212a09,
`crates/libtransmission/src/` unless named.

**Verdict: ACCEPT WITH CHANGES.** Form B (atomics for the flags, a leaf mutex for `callback_`, `&self` methods, the
store moved above the arm, and a pre-disarm in the handle's drop) is the right fix. It is sound against the loop as it
is coded today. M1-M4 must be fixed before the coder starts.

## 1. Facts checked

- The race table (sec. 0) is correct. handleTimer runs from `call` (ev_loop.rs 529-545) with no lock held. The
  `running` marker is set in `take_turn`, under the same `state` critical section that takes the turn (526). `RunGuard`
  clears it under `state` after the closure returns (322-327). `interval_` is never read by handleTimer: the repeat
  period is captured at arm time (timer_ev.rs 211-212).
- Upstream line references are correct: stop 44-54, start 56-71 (`evtimer_add` 68, `is_running_ = true` 70),
  handleTimer 146-152, members 159-162, `~EvTimer` 42. DEV ids timer_ev.010-012 and UB-timer_ev-001 are free.
- Reach (sec. 1) was re-traced: session.rs 8100-8115, ip_cache 530/532, announcer 632/638, peer_mgr 3663-3687, and
  webseed.rs 403/417. The webseed path is `tr_torrentNew` (torrent.rs 5324) → `init` → `addTorrent` (session.rs
  8183) → `tr_peerMgrAddTorrent`, on the caller's thread with no hop. All 5 groups have the same shape: create,
  set_callback, start, off-loop.

## 2. Answers to the checks

1. **Orderings.** SeqCst is enough, and more than needed. Every cross-thread order that matters comes from the
   `state` lock:
   - an owner write sequenced before `arm_timer`'s unlock happens-before the loop's `take_turn` lock, and so before
     handleTimer's loads;
   - handleTimer's writes happen-before `RunGuard`'s unlock, which happens-before `wait_not_running` returns to a
     disarming owner.

   handleTimer's read of `is_repeating_` does not need its own Acquire/Release pair. A setter's value reaches the loop
   through the stop/start (disarm/arm) inside applyChanges. The arm is a synchronising operation. The D2 fix is correct
   because the store is sequenced before the arm's lock release, not because it is SeqCst. Keep SeqCst; it costs
   nothing.
2. **Re-entrancy.** All the cases are fine:
   - stop, start or set_interval from inside the timer's own callback: the mutex is free, and the disarm does not wait
     on the same thread (ev_loop.rs 380).
   - set_callback from inside the callback: the new closure wins and the old one is freed after the call, as base
     lines 359-362 do. That is the only sane reading. Upstream reassigns a `std::function` while it runs, which is
     itself UB.
   - drop from inside the callback: the pre-disarm and `EvTimer::drop`'s disarm both see `running == (id, me)` and
     do not wait. `running_alive_` is then cleared, and handleTimer does not touch `this` again.
3. **Deadlock: none found.** Nothing takes `state` while holding `callback_`:
   - set_callback and handleTimer take only `callback_`;
   - `arm_timer`'s `make` is called under `state`, but it does not touch `callback_`;
   - `free_event` drops the entry closure after unlock.

   The remaining risk is the existing one: an off-loop stop or drop that holds the session lock while the callback
   wants it (EVENT_DEL_AUTOBLOCK). That is pre-existing and as upstream.
4. **Drop across threads.** The pre-disarm is a real "not running" handshake. `free_event` removes the entry, so no new
   turn can start. `wait_not_running` then returns only after `RunGuard` has cleared the marker, and that happens after
   handleTimer has returned (including its 358/361 writes). After that, `Box::from_raw` is the only accessor. No drop
   moves thread:
   - the entry closure (it holds only a usize) is still dropped on the owner thread, after unlock;
   - the user closure is still put back by handleTimer and dropped by the owner's drop glue, as at base.
5. **Reach: confirmed.** One gap: see S3, the session Box.
6. **Tests.** R98c is sound in logic, but its hook is unsafe for a parallel test binary (M1). The "fails before"
   claims for R98a/b/d under Miri are unproven (M3):
   - C104's Miri run (S4c-record 104-M1) exercised posts and the eventfd, with **no timer deadline**. A blocking
     epoll_wait with a timeout under miri.sh's flags has never been run here.
   - R98d's UB is aliasing only. The owner's disarm wait orders the accesses, so the race detector sees nothing. The
     loop reaches the timer through `timer as *mut EvTimer` from a `usize` (timer_ev.rs 538): an int-to-pointer cast
     with wildcard provenance. That weakens SB and TB detection; under TB, detection is doubtful.
   - The race detector depends on scheduling, so a single seed is weak evidence.
7. **BUG-95 interaction.**
   - BUG-95 first, then BUG-98, by one coder in one worktree: agreed. BUG-95's narrowed `Bridge::arm(&self, timer:
     &EvTimer, ..)` fits `&self` start.
   - BUG-95 review M3 holds the ev_loop.rs run-contract rewording (566-568, 1249-1252, 1438-1440) until "the F-1
     unit". The note does not pick that up (M4).
8. **Shape and records.**
   - The 1:1 shape is acceptable once the placement in S1 is fixed.
   - DEV timer_ev.010, 011 and 012 and the correction to 006 are right in substance; 011's wording needs M2.
   - UPSTREAM_BUGS: one row (Q4).
   - Production unsafe delta 0 and test delta 0 are plausible: `with` keeps its block, and the pre-disarm folds into
     the from_raw block.

## Must-fix

- **M1 (R98c hook scope).** Sec. 4 R98c proposes "a static `Mutex<Option<(Sender, gate)>>`" in `EvTimer::start`. A
  process-global hook blocks **every** timer start in the test binary, and cargo runs tests in parallel threads, so
  other tests' timers would block on the gate. The precedent the note cites is per core (`LoopCore.io_hold`, set
  through `Bridge::set_io_hold_for_test`, ev_loop.rs 367-369), not static. Required:
  - store the hook in `LoopCore`, as `io_hold` is, reached by a `#[cfg(test)] Bridge::set_start_hold_for_test`;
  - or key it by the timer id: `Option<(u64, Sender, IoGate)>`, and act only when `id == self.id_`.
  - Sec. 4 R98c and sec. 5 must name the chosen form.
- **M2 (D2 is only half closed; say so).** The fix covers "fire between the arm and the store". The mirror window
  stays open:
  - the loop has taken the turn of a single shot (`take_turn`) but not yet reached 341;
  - an off-loop `start()` in that window reads `is_running_ == true` at 188 and returns;
  - the loop then stores `false`, and that start is lost (the next start works).

  This exists at base and in upstream. Add it as risk R6 in sec. 6. Change DEV timer_ev.011 and sec. 3.1 item 5 to
  "closes the arm-to-store window; a start that overlaps an already-taken single-shot turn is still a no-op (as
  upstream)". Do not claim "the lost wake-up" is fixed in general.

  Also state in sec. 3.1: the atomics remove the field data race, but they do not make owner operations from two
  threads at once linearizable. For example, a stop between start's store and its arm returns with the timer armed and
  `is_running_` false. This is not a regression (base has the mirror case). R5 covers only set_interval/set_repeating.
- **M3 (fails-before evidence).** The tests are planned on an unproven tool path. Sec. 4 must require the coder to run
  R98a, R98b and R98d on the base under `scripts/miri.sh`, both SB and `MIRI_TREE=1`, before the fix, and to record each
  result per test and mode. Also:
  - add `-Zmiri-many-seeds` (or at least 3 seeds) for R98a/b;
  - if a mode reports no UB, or reports an unsupported operation (epoll_wait with a timeout), switch that test to the
    R1 model test (null base, `pub(crate)` handleTimer called directly; +1 test unsafe, stated) instead of claiming
    "fails before";
  - state up front that R98d may be SB-only, because of the wildcard provenance from the `usize` at timer_ev.rs 538.
- **M4 (BUG-95 M3 handoff).** Sec. 3.3 and sec. 5 must take over BUG-95 review M3:
  - the ev_loop.rs run-contract text (566-568, 1249-1252, 1438-1440) is reworded in the BUG-98 commit, now that the
    timer's state is safe to share;
  - or the note says explicitly that it stays and why.

  Either way, the edit list names those lines.

## Should-fix

- **S1.** Exact 1:1 placement for timer_ev.011. Put the Rust store directly after the let-else (207-210), with the tag
  `// [deviation: timer_ev.011]`, so that timer_ev.001's "set only when armed" still holds for the no-bridge case.
  Keep `//|         is_running_ = true;` (214), and put under it the line `// [deviation: timer_ev.011] stored above,
  before the arm`. Sec. 3.1 item 5's "stays under evtimer_add's block, as a comment" is ambiguous.
- **S2.** The callback mutex:
  - take it with a poison-tolerant lock, the `lk` form of ev_loop.rs 33-35;
  - in handleTimer, do `TR_ASSERT` after the guard is dropped (`let cb = lock.take(); drop(guard); TR_ASSERT!(cb.is_some())`),
    so an assert panic never poisons it.
- **S3.** Name what BUG-98 does **not** close. `new_with_rpc_func` reads `*this_ptr` (session.rs 8133-8139) and returns
  `Box::from_raw(this_ptr)` (8143) after the three session timers were started at 8111-8115, while their closures
  hold the raw `this`. A `Box<tr_session>` that is Unique while the loop dereferences `this` is the session-object form
  of the F-1 window (BUG-95 review sec. 2), not EvTimer state. Report it to the COORD as a finding; do not fold it in.
- **S4.** Sec. 3.1 item 1 says "No data is published through them". Add: "handleTimer's `is_repeating_` load gets its
  value from the arm's lock, not from the atomic" (2.1 above). That way a later change to Relaxed is reviewed against a
  written argument.
- **S5.** R98a asserts only "fires > 0". Also assert `isRunning()` is false after a final `stop()`, and that no fire
  happens 50 ms after it (stop's synchronous effect).

## Answers to Q1-Q4

- **Q1.** Yes: form B, the D2 store move (DEV timer_ev.011, worded per M2) and the D3 pre-disarm (DEV timer_ev.012).
- **Q2.** Yes: BUG-95, then R98c's hook-and-test commit, then BUG-98, by one coder with no second agent on
  timer_ev.rs. One opus review covering both timer_ev.rs commits is fine, provided it also checks M4's contract text.
- **Q3.** Accept the `#[cfg(test)]` hook, but only scoped per core or per timer id (M1). As a static global, reject it.
- **Q4.** One row, UB-timer_ev-001. The race and the lost wake-up are the same members on the same two threads, with
  one fix. Name the lost wake-up in why-bug, as the note does. D3 is Rust-only (Box/`&mut` aliasing) and gets no
  upstream row.
