# BUG-98 note (A106-C98): EvTimer's own state shared with the loop thread

Design: A106-D98 f574bbc7 (docs/audit/batches/A106/BUG-98-design.md on that branch), review A106-RD98 7a0a882f (accepted with changes). Base a8fd45cd (BUG-95 head). This note records what was built and the review changes M1-M4, S1, S2, S4, S5 as applied. Form B of the design, as accepted.

## What changed

- timer_ev.rs: `interval_` AtomicI64, `is_repeating_` and `is_running_` AtomicBool, `running_alive_` AtomicPtr, `callback_` `Mutex<Option<Box<dyn FnMut() + Send>>>`. All atomics SeqCst. Every inherent EvTimer method takes `&self`; `EvTimerHandle::with` passes `&EvTimer`. The `Timer` trait keeps `&mut self`.
- handleTimer: only field-scoped accesses through the raw pointer, none held across the callback; one locked step to take the callback, one to put it back; the superseded closure is dropped after the guard.
- D2: `start` stores `is_running_` after the no-bridge early return and before `bridge.arm` (S1 placement: directly after the let-else, tag `[deviation: timer_ev.011]`; the `//| is_running_ = true;` line keeps its place with a pointer comment).
- D3: `EvTimerHandle::drop` disarms through a shared reference first, then rebuilds the Box (`[deviation: timer_ev.012]`).
- ev_loop.rs: the run contract text of `run_loop`, `EvLoop::run` and `event_base_loop` (M4, BUG-95 review M3 handed over): it now says timers of the base may be created, started, stopped and reconfigured from any thread meanwhile. The "no timer rule" statement holds now because the timer's state is atomic or behind the mutex. `event_base_dispatch` refers to `event_base_loop`'s text. The `arm_timer` doc comment names the new store order.
- Test hook (M1): `LoopCore::start_hold` (per core) keyed by the timer id, `Bridge::set_start_hold_for_test`, `EvTimerHandle::id_for_test` / `is_running_for_test`; `EvTimer::start` runs `bridge.start_test_hook(id)` right after the arm, under `#[cfg(test)]`. No static, so no other test's timer is held.
- Design row 6 (RD99 S2): `ip_cache_` is dropped from the "timer drops on the tr_sessionClose caller thread" row; BUG-99 owns that path. The row now reads: the fields not reset in closeImplPart1/2 only.

## Lock ordering (S4)

`callback_` is a leaf lock. It is taken in exactly three places: `set_callback` (replace), handleTimer (take, put back). In each the guard is a temporary or block-local value, and inside the guarded region the code only moves an `Option<Box<..>>`: no closure runs, no drop of a closure runs (the old and the superseded closures are dropped after the guard is released), no `state` lock of the loop, no arm or disarm, no session lock. So no thread holds `callback_` while waiting for anything, and no cycle through it is possible. handleTimer runs under the timer entry's closure mutex (ev_loop.rs `call`, `(lk(&cb))(fd, res)`; the `state` lock is not held), so the only nesting is entry closure mutex, then `callback_`; nothing takes them in the reverse order (`set_callback` takes no entry lock; `arm_timer` and `free_event` take `state` only and drop the entry Arc after the unlock). The loop's `state` lock is never held while handleTimer runs, and `arm_timer` / `free_event` never touch `callback_` (the entry closure holds only a `usize`). Poisoning: the lock is poison-tolerant (the `lk` form), and the `TR_ASSERT!` in handleTimer runs after the guard is released, so an assert panic cannot poison it (S2).

Why not one mutex over all the state: a disarm waits for the running handleTimer, which would need that mutex for its flag stores, so it deadlocks (design 3.2, "Rejected inside B").

## Orders (S4 of the memory model)

Every cross-thread order that matters comes from the loop's `state` lock, not from the atomics: an owner write sequenced before `arm_timer`'s unlock happens-before the loop's `take_turn` lock and so before handleTimer's loads; handleTimer's writes happen-before `RunGuard`'s unlock, which happens-before `wait_not_running` returns to a disarming owner. In particular handleTimer's `is_repeating_` load gets its value from the arm's lock, not from the atomic. SeqCst is kept for simplicity; a later weakening must be reviewed against this paragraph.

## Not linearizable, and what stays open (M2, R6)

The atomics remove the field data race. They do not make owner operations from two threads at once linearizable: a stop between start's store and its arm returns with the timer armed and `is_running_` false (base has the mirror case). Not a regression; no production path calls start and stop on one timer from two threads.

**R6 (new risk).** The D2 fix closes only the window between the arm and the store. The mirror window stays open, as at base and in upstream: the loop has taken the turn of a single shot (`take_turn`) but not yet reached the `is_running_` store in handleTimer; an off-loop `start()` in that window reads `is_running_ == true` and returns; the loop then stores `false`, and that start is lost (the next start works). DEV timer_ev.011 says so; the lost wake-up is not claimed fixed in general. No production path starts an already-armed single shot from a thread other than the loop (design sec. 1).

## Evidence

- Base (a8fd45cd + tests commit e5167097): R98c fails natively (BUG-98-base-native.log: "a fired single shot is marked running"); R98a/b/d pass natively on base, as the design said.
- Miri on base, scripts/miri.sh form (BUG-98-base-miri-sb.log, -tb.log): all four tests report UB in both SB and Tree Borrows (R98a: protected `&mut` vs wildcard access / race on the flags; R98b: the race is reported on the timer's flag bytes, offsets 0x10 and 0x11 (`is_repeating_`, `is_running_`; `callback_` is at 0x18), in every base run, SB and TB, native seeds included; Miri stops at the first UB, so the `callback_` race of design D1 has no fails-before evidence of its own, only the clean head runs; R98d: data race between the owner's drop and the loop's write; R98c as the others). The wildcard-provenance worry of review M3 did not hide R98d from either mode. Seeds 1-3 for R98a, R98b, R98d, SB and TB (BUG-98-miri-seeds.sh, BUG-98-base-miri-seeds.log): 18 of 18 runs UB. R1's model fallback (null base, `pub(crate)` handleTimer) was not needed; no test unsafe was added.
- Head: BUG-98-head-*.logs (native tests, Miri SB and TB, seeds).

## Review changes (BUG-98 code review, COORD 107, C98b)

- S3 (timer_ev.013): `EvTimer::dying_`, set by `EvTimerHandle::drop` before its disarm. `start` refuses when it is set, and re-checks after its arm and removes its own arm, so a callback that restarts its own timer while the drop waits cannot leave the entry armed. Test `s3_a_restart_from_the_callback_during_the_drop_wait_does_not_leave_the_entry_armed` (hold "drop" between the disarm and `Box::from_raw`); fails on 59d00d2a, passes after.
- S4 (timer_ev.014): `applyChanges` counts an armed entry (`Bridge::is_armed`, `LoopCore::pending`) as running, so an off-thread `set_repeating(false)` that races a fire cannot leave a repeating entry that `stop()` skips. Test `s4_set_repeating_false_racing_a_fire_leaves_a_timer_that_stop_stops` (hold "apply"); fails on 59d00d2a, passes after. One visible difference, only in that race: the timer restarts once as a single shot, as it does when no fire intervenes.
- Neither is reachable in production today: session timers are started, restarted and reconfigured on the loop thread (where the drop does not wait and no fire can interleave with the owner's call), or off-loop only before the loop runs them, and none is reconfigured from two threads. Both fixes add no `unsafe`.
- Evidence of the review changes (built and run, C98e): base-fail C98e-base-s3s4.log (production timer_ev.rs and ev_loop.rs of 8b11203f, tests at head: S3 "the loop ran the restarted timer while the drop was past its disarm", S4 "the timer fires on after stop() returned" fail; R98a-d pass); head C98e-head-bug98.log (6 passed) and C98e-head-{timer,ev_loop,bug95,bug83,port02c,rw31f,ip_cache}.log; Miri C98e-head-miri-sb.log and C98e-head-miri-tb.log (6 clean each); C98e-fmt.log, C98e-line-check.log, C98e-devcheck.log (+ -report.txt), C98e-count-base.log and C98e-count-head.log (production unchanged, tests +2 in bug98_regress.rs).
- S1, S2 (R98a asserts `isRunning()` false after the final stop), S5 (the SAFETY texts of session.rs, announcer.rs and peer_mgr.rs now say the timer-state part is closed and the owner object's construction window, F-1, stays), F1 (the SAFETY text of `Bridge::arm`: the entry's closure mutex is held across handleTimer; lock-order argument above), M1 (the sentence above).
- C98f (re-review C98b changes): R-M2: the `is_running_` store in applyChanges moved above the `//| stop();` line with its own `[deviation: timer_ev.014]` tag. S3 no longer depends on a sleep: a `cfg(test)` point "dying" in `EvTimerHandle::drop` (after the `dying_` store, before the disarm; send only, its gate is open) signals the test, so the restart in S3 can no longer be legitimate at head. On the base (no such point) the signal wait times out and S3 still fails. Evidence C98f-*.log.
- S2 (R98a's post-stop `!isRunning()` assert) is a strengthened assertion with no base-fail: it passes on the base (C98f-base-s3s4.log, r98a ok). It is kept as a check on head, not claimed as a regression test.

## Locked test files


tests/bug95_regress.rs:92 pinned `fn(&mut EvTimer, ..) = EvTimer::set_callback`; with `&self` it reads `fn(&EvTimer, ..)`. That file is this cell's own new test file (never locked), so the pin is committed directly (BUG-98-locked-lines.patch is deleted). The pin's intent (the Send bound in the signature) is unchanged. BUG-95's locked-lines patch stays as it was.

## Findings outside the unit

- S3 (review): `new_with_rpc_func` reads `*this_ptr` (session.rs ~8133-8139) and returns `Box::from_raw(this_ptr)` (~8143) after the three session timers were started (~8111-8115) while their closures hold the raw `this`: a `Box<tr_session>` that is Unique while the loop dereferences `this`. Session-object form of the BUG-95 F-1 window, not EvTimer state; not folded in. For the COORD.
