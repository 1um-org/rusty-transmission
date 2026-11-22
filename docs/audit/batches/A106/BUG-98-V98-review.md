# BUG-98 V98 review (109-RV98)

Reviewed: 26f128de (test `bug98_panic_regress.rs`) and b7bebecd (fix, DEV timer_ev.015) on A106-C98. Read-only review, no builds; evidence = the committed logs `docs/audit/batches/A106/V98-*.log` and the code at b7bebecd.

## Verdict

**PASS. No MUST.** Five SHOULDs below, all comments or wording; none blocks the landing.

## Checks

1. **The guard covers every exit of handleTimer** (timer_ev.rs:380-423). The two early returns (386-388 re-entrant skip, 397-399 no callback) and the TR_ASSERT at 394 all come before the `running_alive_` store at 402, so there is nothing to reset on those paths. After the store, the guard is built at once (404). `callback()` (405) then either returns, and `drop(guard)` (406) runs, or it unwinds, and the guard is dropped as a local. Locals drop in reverse order, so the guard (declared after `alive`, 400) is dropped before `alive` and before `callback`. Nothing that can panic runs between 402 and 404.
2. **Order on the normal path is unchanged.** Before the fix, the null store was the first statement inside `if alive.get()`, ahead of the callback put-back. Now the guard's Drop runs the same conditional store (371-374) right before the same `if alive.get()` block (407-420). The behaviour is identical. Only lines were added: no `//|` line was removed or moved (D-695), and `V98-line-check.log:114` reports timer_ev.rs OK.
3. **The SAFETY of the moved store holds in Drop, including during unwind.**
   - Self-drop (BUG-83): EvTimer::drop on the loop thread runs `disarm` (free_event, ev_loop.rs:1002-1010). It does not wait here, because `wait_not_running` only waits when `t != me` (ev_loop.rs:390-392). It then clears `alive` (timer_ev.rs:477-478), so the guard sees false and never touches `this`. This also holds when the callback drops its timer and *then* panics.
   - Drop on another thread, for example EvTimerHandle::drop with `dying_` (timer_ev.rs:497-507): the disarm waits while the `running` marker is set. RunGuard clears that marker (ev_loop.rs:328-334). RunGuard is a local of `call` (543), which is an outer frame of the entry closure (timer_ev.rs:633) and of handleTimer, so the unwind drops it *after* RunningAliveReset. So `this` is live in the guard's Drop. The guard's SeqCst store is also ordered before the owner's later load by the `state` mutex: RunGuard locks it, and wait_not_running re-locks it.
   - BUG-98 S3: `dying_` only refuses or undoes a re-arm. It does not interact with `running_alive_`. The atomics are unchanged.
4. **"A panic in a timer callback is not caught" is right.** The timer path is `fire` → `self.call(turn)` (ev_loop.rs:892), and `call` (542-556) has no catch_unwind. The only production `catch_unwind` is the fd fan-out at ev_loop.rs:804, which re-raises with `resume_unwind`. session_thread.rs has no catch: the thread dies, `join()` returns Err (458), and the destructor re-raises at 472-473. No `panic = abort` appears in any workspace Cargo.toml or `.cargo/config.toml` (only vendor-miri/unwinding, which is not ours).
5. **The test fails and passes for the right reason.**
   - On the base, both P98a and P98b fail under SB and TB with "constructing invalid value of type &Cell<bool>: encountered a dangling reference (use-after-free)" at core `ptr::as_ref`. That is the `.as_ref()` in EvTimer::drop (timer_ev.rs:477) on the dead handleTimer frame (V98-base-miri-sb.log:124-125, -tb.log:124-125). This is a use-after-free, not an artefact of the aliasing model, so it discriminates the same way under both models.
   - At head: `failing rows=0` for both models (V98-head-miri-sb.log:125, -tb.log:125). Natively the test passes on the base (V98-base-native.log:406-409), as the test header states.
   - It is deterministic. `started` is stored inside the callback, so the entry is marked running before `drop(t)`. The drop then waits in disarm until RunGuard has cleared, which is after the handleTimer frame is gone. So the dangling pointer is always there at the load on the base, and never at head. The waits are bounded: a 10 s × SLOW poll and a 120 s × SLOW watchdog. I see no flake source.
   - Other head logs: timer 69 passed (V98-head-timer.log:477), ev_loop 35 passed (V98-head-ev_loop.log:441), bug98 prefix 8 passed (V98-head-bug98.log:415), fmt log empty, timer_ev.rs 12 unsafe / 12 SAFETY (V98-count-head.log:122). The diff moves one unsafe block and adds none.
6. **EvTimer::drop SAFETY (timer_ev.rs:475) is now true.** "handleTimer resets it to null before its frame ends whenever the timer is still alive" now holds on unwind as well. Before the fix it held only on return.
7. **DEV timer_ev.015 (DEVIATIONS.md:2443) and the PLAN line (PLAN-units-bugs.md:649) match the logs.** The cited lines 364-376 and 403-406 are correct. One wording point is S3 below.

## SHOULD

- **S1 (timer_ev.rs:372):** the guard's SAFETY names only the self-drop case. Add why a drop on another thread cannot have freed `this`: the guard runs inside handleTimer's frame (also on unwind), and the RunGuard (ev_loop.rs:543) that releases a waiting disarm is an outer frame. The fn-level SAFETY at 378 covers this, but the comment should be true on its own.
- **S2 (timer_ev.rs:365-376):** `RunningAliveReset` can be built in safe code with any `this`, and its Drop then dereferences that pointer. The type is module-private and built once (404), so this is hygiene only. State the invariant on the struct ("`this` is the live timer of a running handleTimer, `alive` its flag; built only in handleTimer"), or build it through an `unsafe fn`.
- **S3 (DEVIATIONS.md:2443 "read freed stack"; bug98_panic_regress.rs:5 "a read of freed stack"):** what happens is the creation of a dangling `&Cell` (timer_ev.rs:477) followed by a *write*, `set(false)` (478), into the dead frame. Natively that is a silent write to freed stack. Reword to "wrote through a dangling pointer to the dead stack flag".
- **S4 (V98-head-miri-*.log:121-124):** the `=== summary` counts add up across runs, because miri.sh appends to its results file (scripts/miri.sh:66, 85). So "2 UB / 2 clean" at head is the base's 2 UB plus the head's 2 clean. The head pass rests on `failing rows=0` and on the clean count going from 0 to 2. No per-test clean row is printed. A reader may take "2 UB" as a head result. A one-line note in the PLAN line, or removing the results file before the head run, would avoid that.
- **S5 (bug98_panic_regress.rs:62-84):** P98b repeats P98a's path, because `EvTimerMaker::create` returns a boxed `EvTimerHandle` (timer_ev.rs:564). It is harmless and can stay. It does not test a second mechanism.

## Notes (no action)

- tests/mod.rs: the test commit appended the `pub mod` line, and the fix commit moved it into sorted position (rustfmt `reorder_modules`). That is still one added line.
- After a panic, the callback Box is dropped by the unwind and `callback_` stays None. This is the same as before the fix and does not matter, because the session thread is dead.

## Findings outside the task

None.
