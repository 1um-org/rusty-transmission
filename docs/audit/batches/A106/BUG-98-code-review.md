# BUG-98 code review (107-RC98, opus, read only, no build)

Reviewed: branch A106-C98, `a8fd45cd..59d00d2a` (e5167097 tests + per-timer hook, 76e315b3 fix, 59d00d2a records).
Against: design A106-D98 f574bbc7, design review A106-RD98 7a0a882f, upstream/libtransmission/timer-ev.cc, and the
cross-thread view (ev_loop.rs `LoopCore`, BUG-95 on the cell branch, BUG-101 on A106-C102). Lines are of 59d00d2a,
`crates/libtransmission/src/` unless named.

**Verdict: ACCEPT WITH CHANGES.** The fix is sound for every production path (create, set_callback, start off-loop;
everything else on the loop thread). The field data race is gone, the orderings are justified, the leaf mutex cannot
deadlock, and the drop order is right. Two MUSTs: one wrong evidence claim in the note, and one integration
precondition. The SHOULDs are residual windows reachable only through non-production use of the safe API, plus stale
text.

## 1. Design-review items (RD98): all applied

| item | where | status |
|---|---|---|
| M1 hook per core and per timer id | ev_loop.rs:310-313 (`start_hold: Mutex<Option<(u64, ..)>>` in `LoopCore`), 1228-1245 (`hid == id`); timer_ev.rs:217-219, 622-630 | applied. No static. Other tests' timers are untouched. |
| M2 R6, DEV .011 wording, not linearizable | note "Not linearizable, and what stays open"; DEVIATIONS timer_ev.011 ("closes the arm-to-store window only"); timer_ev.rs:212, 420 | applied |
| M3 Miri per test, SB/TB, seeds | BUG-98-base-miri-{sb,tb}.log (4 of 4 UB each), BUG-98-base-miri-seeds.log (18 runs, 18 UB), head: 4 of 4 clean SB and TB, 18 of 18 seeded runs `1 passed` | applied. The named tests really run: each seeded row prints `test tests::bug98_regress::<name>` and `1 passed ... 2161 filtered out`. The wording of R98b's result is wrong (MUST M1). |
| M4 run contract reworded | ev_loop.rs:572-576 (`run_loop`), 1275-1280 (`EvLoop::run`), 1467-1471 (`event_base_loop`); `event_base_dispatch` 1481 refers to it | applied, true once BUG-98 lands |
| S1 `//|` placement | timer_ev.rs:212-213: store directly after the let-else, tagged; 220-222: `//| is_running_ = true;` kept with the pointer comment | applied. The no-bridge case still never sets the flag (timer_ev.001; timer_test.rs:689 BUG16a still holds). |
| S2 poison-tolerant lock, TR_ASSERT outside the guard | timer_ev.rs:433-435 `cb_lock`; 362-364 (take is one statement, assert after) | applied |
| S4 lock-order and ordering argument | note "Lock ordering", "Orders"; field comment timer_ev.rs:420 | applied (one omission: SHOULD S6) |
| S5 stronger R98a | tests/bug98_regress.rs:103-110 | half applied: no-fire-after-stop is asserted; `isRunning()` false after the final stop is not (SHOULD S2) |
| S3 session Box finding | note "Findings outside the unit" | reported. BUG-101 (A106-C102, session.rs `new_with_rpc_func` returns the raw pointer) is its fix. |

## 2. Checks

**Orderings.** There is no Relaxed, Acquire or Release in the change: every atomic access is SeqCst (timer_ev.rs:7 import).
The argument for that is in the field comment (420) and the note: every cross-thread order comes from the loop's `state`
lock (arm unlock → `take_turn` lock; `RunGuard` unlock, ev_loop.rs:327-331 → `wait_not_running`, 385-391). I re-derived
it. SeqCst is more than needed and costs nothing.

No duplicated fire. No lost fire with one owner thread beyond R6. I traced a prior single-shot turn still running
while the owner calls start: the loop's `is_running_ = false` store is before the callback, so the owner's start reads
false, stores true, and re-arms the PERSIST entry. That is correct. Two residuals exist only off the production paths
(SHOULD S3, S4).

**Leaf mutex and deadlock.** `callback_` is taken in set_callback (231-236) and in handleTimer (363, 379-387). In each
case the guard covers only an `Option` move. Old and superseded closures drop after the guard. handleTimer itself runs
under the entry closure's mutex (ev_loop.rs:546 `(lk(&cb))(fd, res)`). So the order is entry-cb → `callback_`, and
nothing takes them in the reverse order:
- set_callback takes no entry lock;
- `arm_timer` and `free_event` take `state` only, and drop the entry `Arc` after unlock.

The session lock is never taken while `callback_` is held. No cycle.

**callback_ swap while the callback runs.** handleTimer takes the closure out (slot None). An owner set_callback then
installs the new closure and gets None back. On return, the put-back finds Some and drops the old closure on the loop
thread, after the guard. This is the base's behaviour. The closure is Send (BUG-95). R98b checks drops == made.

**Drop order.** `EvTimerHandle::drop` (459-470) disarms through `&*root`. `free_event` removes the entry, then waits
until `RunGuard` cleared the marker, which happens after handleTimer's put-back. Only then is `Box::from_raw` called;
`t` is dead by then (NLL). EvTimer::drop's second disarm is a harmless no-op lookup. A drop from inside the callback
does not wait (BUG-83), and handleTimer touches nothing after `alive` is cleared. Timers are dropped off-loop only in
design table row 6, where they are stopped first.

**`&mut` → `&self`.** The `Timer` trait keeps `&mut self`, so all 70+ trait callers are unchanged. The inherent API has
two kinds of users:
- `EvTimerHandle::with`, 473-476;
- timer_test.rs:689-697, raw `(*timer).method()`, which autoref still compiles.

applyChanges → stop/start worked under `&mut` and works the same under `&self`. No caller relied on exclusivity. The
only semantic loss is linearizability of two owner threads at once, and the records state it.

**SAFETY lines.** All 12 are true, and each is directly above its unsafe, with one exception: at 348-350, the
`[upstream-bug]` tag line sits between SAFETY and `unsafe fn` (NIT S7; count-unsafe.sh accepts it as a continuation).
The SAFETY at 588 ("No lock is held while it runs") predates BUG-98 and is false: see finding F1.

**Unsafe count.** count-base/head logs: timer_ev.rs 14 → 12 and TOTAL 2306 → 2304 (SAFETY 2352 → 2350). Re-counted
by hand:
- the base TR_ASSERT block is gone (the take now feeds the assert);
- `is_none` and the put-back merge into one block (379);
- the pre-disarm folds into the from_raw block (463);
- `unsafe fn handleTimer` is counted on both sides (D-685).

Net -2, consistent with the logs.

**Upstream.** timer-ev.cc:43-71 (stop/start, `evtimer_add` 68, `is_running_ = true` 70) and 146-152 (handleTimer) match
the `//|` lines. UB-timer_ev-001 is correct (plain members, two threads). Upstream's `callback_()` reassignment
re-entrancy is unchanged by this unit (DEV .006).

**Locked-lines patch.** bug95_regress.rs:92 changes from `fn(&mut EvTimer, Box<dyn FnMut() + Send>)` to
`fn(&EvTimer, ..)`. This is a pin update, not a weakening:
- the fn-item-to-fn-pointer coercion needs the exact signature, so dropping `+ Send` still fails to compile;
- only the receiver follows the API.

Without the patch the lib test target does not compile (MUST M2).

**Combination.** A dry merge (`git merge-tree`, base a8fd45cd) onto `heads/A106` (7b76d415, which holds the rebased
BUG-95 and BUG-99) and onto A106-C102 (33d9531b) conflicts only on append files: DEVIATIONS.md, UPSTREAM_BUGS.md and
tests/mod.rs (keep both sides). timer_ev.rs, ev_loop.rs and session.rs merge cleanly. BUG-98 does not touch session.rs.
C102's hunks at 8119-8287 (`new_with_rpc_func` returns `*mut Self`) are disjoint and complementary: C102 closes the
session-object half of the F-1 window, and BUG-98 closes the timer-state half. One text interaction is listed in
SHOULD S5.

## MUST

- **M1 (note evidence, docs/audit/batches/A106/BUG-98-note.md:34).** The note says R98b's base UB is "retag write vs
  non-atomic read of `callback_`". No run shows that:
  - BUG-98-base-miri-sb.log, -tb.log and all 6 seeded R98b runs report the race at offset 0x10 or 0x11 of the timer.
    Under `#[repr(C)]` those are `is_repeating_` and `is_running_` (`self_` is at 0, `interval_` at 8, `callback_` at
    0x18), at e5167097 timer_ev.rs:347, the flag store;
  - Miri stops at the first UB, so the `callback_` race (design D1) has no fails-before evidence of its own.

  Correct the sentence. Either state that R98b's base failure is the flag race and D1 is covered only by the clean head
  run, or add evidence that reaches `callback_` (for example R98b on a single-shot timer started once, so the flag
  store does not race). Records only.
- **M2 (integration precondition).** 76e315b3 changes `EvTimer::set_callback` to `&self`, so locked
  tests/bug95_regress.rs:92 fails with E0308 until BUG-98-locked-lines.patch is applied. Apply that patch, together with
  BUG-95's locked-lines patch, in the same integration step as 76e315b3, by the holder of the track-B files. Run the
  cell gate on the patched tree. Integrating the code commit alone breaks `cargo test --lib`.

## SHOULD

- **S1 (timer_ev.rs:217).** The comment "holds this start between the arm and the is_running_ store" is true only at
  e5167097. At head the hold comes after both the store and the arm. Reword it to "after the arm (and the store)". Also
  ev_loop.rs:310-311 is fine as is.
- **S2 (tests/bug98_regress.rs:103-110, RD98 S5).** R98a does not assert `isRunning()` false after the final `stop()`,
  because the case uses `Box<dyn Timer>`. Create it with `EvTimerHandle::new(st.event_base())`, as R98c does, and add
  `assert!(!t.is_running_for_test())` after the stop.
- **S3 (residual R7, timer_ev.rs:459-470 with 436-447).** If the running callback restarts its own timer (through a
  raw pointer) while another thread drops the handle, this happens:
  - `free_event` has removed the entry, and the callback's start re-creates and arms it;
  - the pre-disarm returns, `Box::from_raw` runs, and `EvTimer::drop(&mut self)` starts;
  - the loop can take a turn of the new entry before that second disarm removes it, so handleTimer runs while a
    protected `&mut EvTimer` is live (the D3 shape).

  It is not reachable in production: self-restarting session timers (on_now_timer, session.rs:4640) are reset on the
  loop thread, where the disarm does not wait. Fix it with a `dying_` flag set before the pre-disarm and checked by
  `arm_timer` under `state`, or name it in DEV timer_ev.012 and the note as R7.
- **S4 (residual R5b, timer_ev.rs:282-296 with 309-327).** The case is an off-loop `set_repeating(false)` on an armed
  repeating timer, racing a fire:
  - handleTimer loads the new `is_repeating_ == false` and stores `is_running_ = false`;
  - applyChanges reads `was_running == false` and neither stops nor restarts;
  - the arming keeps its `repeat` (captured at arm time), and every later `stop()` is a no-op, so the timer fires until
    it is dropped.

  This is not production-reachable (design sec. 1) and the base and upstream have it too. Widen R5 (single shot only
  today) or DEV timer_ev.010 by one sentence.
- **S5 (stale "open race, BUG-98/F-1").** The SAFETY texts at session.rs:8151 (A106-C102: 8240), announcer.rs:635 and
  peer_mgr.rs:3666 still name BUG-98 as an open race. After this unit, the open part is the owner object's
  construction window (F-1) only. The timer-state part is closed. Re-home them to F-1 when the second of BUG-98 and
  BUG-101 lands, to avoid a conflict with C102. announcer.rs:635 also says "1 s interval", but UpkeepInterval is 500 ms
  (announcer.rs:990). That predates this unit.
- **S6 (note, "Lock ordering").** Add that handleTimer runs under the entry closure's mutex (ev_loop.rs:546), so the
  only nesting is entry-cb → `callback_`. The conclusion is unchanged.
- **S7 (NIT, timer_ev.rs:348-350).** Move `// [upstream-bug: UB-timer_ev-001]` above the SAFETY line, so the SAFETY
  line sits directly above `unsafe fn` (rule 11).
- NITs:
  - The head Miri logs' "4 UB 4 clean" summary counts the cumulative results tsv; this run's rows are all clean. A
    one-line remark in the note would avoid misreading.
  - `start` loads `interval()` four times (198, 205, 214, 216). A concurrent set_interval can give the delay and the
    repeat different values. This is the stated non-linearizable class.

## Finding outside the unit (for the COORD; not numbered)

- **F1.** The timer_ev.rs:588 SAFETY says "No lock is held while it runs". `LoopCore::call` calls the entry closure
  through `(lk(&cb))(fd, res)` (ev_loop.rs:546), so the entry's closure mutex is held for the whole handleTimer and user
  callback. A nested loop run on the same thread that fires the same entry would self-deadlock on that mutex. This text
  predates BUG-98 (RW-31f S2).

## Re-review (C98b)

Reviewed: A106-C98 `59d00d2a..a2c19bc8` (8b11203f tests, 6adb691a S3, 7f2bf90e S4, f7315f24 records, a1c38472 M2 pin,
a2c19bc8 handover), read only through `git show` (the branch does not fast-forward from 2260b302). UNBUILT on the fixer
side: nothing below rests on a run. Lines are of a2c19bc8 (pre-fmt), `crates/libtransmission/src/` unless named.

**Verdict: ACCEPT WITH CHANGES.** Both fixes are correct and close S3 and S4 without new production `unsafe`. The F1
text is true and the lock order has no cycle. Two MUSTs: the claims of runs that have not happened, and the tagging of
the one new line inside applyChanges.

### S3 fix (6adb691a, `dying_`)

Drop thread M: `dying_.store(true)` (timer_ev.rs:483), then `disarm` (485). Callback thread L, inside the callback,
in `start`: load (214), store `is_running_` (218), `arm` (221, `state` lock), load again (223), own `disarm` (224).
- L's first load sees true: no arm. Fine.
- L's first load sees false and its arm takes `state` before M's disarm: M's disarm removes the new entry and waits for
  the callback. Fine whether or not L's second load sees true (L's own disarm is then a no-op lookup).
- L's arm takes `state` after M's disarm: M's store happens-before M's disarm unlock, which happens-before L's arm lock,
  so L's second SeqCst load must see true, and L removes its own arm. This is the window between the flag and the
  disarm; it is closed.
- L's own disarm does not wait: `wait_not_running` (ev_loop.rs:390-395) skips the caller's own thread. The entry's
  closure mutex that L holds stays allocated: `free_event` drops the entry Arc after unlock, and the turn holds its own
  clone (`Turn::Many(cb.clone(), ..)`, ev_loop.rs:525).
- Non-drop paths: `dying_` is written only at 483 and never reset, so for a timer whose handle is alive `start` adds
  two loads and nothing else. No fire is lost. Raw `new_raw` timers (timer_test.rs) never set it.

### S4 fix (7f2bf90e, armed counts as running)

The repeating re-arm is made under `state` before the turn is taken (ev_loop.rs:868-875, then `take_turn`). If the
setter's `isRunning()` (328) reads `false` from handleTimer's store (369), that SeqCst load synchronizes with the store,
which comes after the loop's unlock, so the setter's `is_armed` (`pending`, `state` lock, ev_loop.rs:1011-1024) sees the
re-arm unless a third party disarmed it, in which case nothing is left to stop. The result linearizes as "fire, then
set_repeating": the fire ran repeating, and the restart arms one more single shot, which is what upstream gives for
that order. A false `is_armed` with `is_running_` false (single shot whose turn was taken) matches upstream. Other
combinations with `is_armed` true and `is_running_` false need two owner threads, which is the stated non-linearizable
class (DEV timer_ev.010). The residuals named (R6 in DEV .011, two-owner class in .010) are the right ones; S4's own
visible difference is stated in DEV .014 and the note. `is_armed` takes `state` under the entry closure mutex when a
callback calls a setter: entry-cb → `state` already exists through `start` → `arm_timer`; nothing takes `state` →
entry-cb.

### Tests (8b11203f)

- **S4**: deterministic. The hold "apply" (timer_ev.rs:319-323) keeps the setter after its flag store; the test waits
  for a counted fire, which comes after handleTimer's store of `false`. On 59d00d2a `was_running` is false, `stop()`
  returns early and the 1 ms repeat goes on: fails with "the timer fires on after stop() returned". At head the stop
  and restart happen, and the final `t.stop()` either disarms the pending single shot or waits for its running turn.
- **S3**: on 59d00d2a it fails in every interleaving (the restarted single shot with delay 0 fires a second time, so
  `seen_at_hold` is 2), but "for the stated reason" (a fire after the drop's disarm) only when M is inside the disarm
  wait within the helper's 100 ms sleep. At head it can fail falsely: when M has not yet stored `dying_` at the
  restart, the restart is legitimate, L fires it, and `seen_at_hold` is 2. The handover's watch point (b) states the
  opposite (a false pass on base). See SHOULD R-S1.
- **R98a** (S2): now uses `EvTimerHandle::new` and asserts `!is_running_for_test()` after the final stop. Applied.
- **Test unsafe (+2)**, bug98_regress.rs:271-272 and 329-330: each SAFETY line is directly above its block and true
  (271: the timer is live because the drop waits for the callback, or has not begun; 329: the handle outlives the
  join; the shared state is atomic or behind `callback_`'s mutex, and `bridge_`/`id_` are never written after
  construction). The file header (bug98_regress.rs:6) still says "this file has no `unsafe`" (SHOULD R-S2).

### F1 (f7315f24, Bridge::arm SAFETY, timer_ev.rs:614)

True: `LoopCore::call` runs `(lk(&cb))(fd, res)` at ev_loop.rs:551 (546 at 59d00d2a), so the entry's closure mutex is
held across handleTimer and the user callback. Acquisition orders:
- loop thread: entry closure mutex (ev_loop.rs:551) → `callback_` take (timer_ev.rs:379) and put-back (396);
  a callback that calls `set_callback` (243) gives the same order, entry-cb → `callback_`;
- owner thread: `callback_` alone (timer_ev.rs:243), with nothing taken inside the guard;
- reverse (`callback_` → entry-cb): none. Inside every `callback_` guard there is only an `Option` move, and the old
  closures drop after the guard (244, 404). `arm_timer` (ev_loop.rs:1081-1093) and `free_event` take `state` only;
  `take_turn` clones the Arc without locking it.
No cycle. NIT: the "nested loop run ... would self-deadlock" clause is conditional and not reachable: `run_loop`
returns -1 on a re-entrant run (ev_loop.rs `if st.freed || st.sched.running_loop { return -1 }`, event.c:1934-1939).
One clause saying so would help.

### Records

- M1 note (BUG-98-note.md:34): corrected and true. NIT: "native seeds included" should read "seeded runs included";
  the seeded runs are Miri runs (BUG-98-base-miri-seeds.log).
- M2 (a1c38472): the pin follows `&self`; the Send bound is kept. `bug95_regress.rs` was added in this cell by BUG-95
  (7efd875e), is absent from the cell base 15212a09 and is not in BUG-95-locked-lines.patch, so it is not track-B
  locked and a direct commit is right. My M2's patch route is withdrawn. Only BUG-95's patch is still needed for
  builds.
- S1 (timer_ev.rs:226), S6 (note "Lock ordering"): applied, true.
- S5 (session.rs:8151, announcer.rs:635, peer_mgr.rs:3666): text true; announcer "1 s" fixed. The session.rs hunk now
  conflicts with A106-C102 (dry `git merge-tree` from a8fd45cd: one-line conflict on that SAFETY comment; before
  f7315f24 session.rs merged cleanly). SHOULD R-S3.
- DEV timer_ev.013/.014: text true. Line columns: .014 says 318-330, the change runs 319-335 (the store at 334 is
  outside); .010 (233, 361, 420-437), .011 (212, 222) and .012 (461-470) shifted with these commits (now about 243,
  379, 436-449; 218, 231; 477-491). Refresh after fmt (handover point (d) covers .013/.014 only).
- PLAN entry: "not reachable in production today" with the reasons (session timers restarted and reconfigured on the
  loop thread; drop does not wait there) is consistent with design sec. 1 and my first review. Status and evidence
  lines: see MUST R-M1.
- Production size: 6adb691a +9 code lines, 7f2bf90e +5 and 2 visibility changes (`TIMEOUT`, `pending` to
  `pub(crate)`): about 14, as stated. No new production `unsafe` (the only new `unsafe` blocks are the two in the test
  file). Hooks are `cfg(test)` only.

### MUST

- **R-M1 (records claim unrun results).** BUG-98-note.md "Review changes" says S3 and S4 "fail on 59d00d2a, passes
  after"; PLAN-units-bugs.md (BUG-98 entry) cites `C98b-*.log` and says "Status: done". Nothing was built. Run the
  handover plan (worker-107-C98b.md steps 1-5), commit the logs, and only then keep these sentences and the status;
  until then the status is "fix committed, unbuilt".
- **R-M2 (timer_ev.rs:333-335, rule 11 / D-695).** The new `self.is_running_.store(true, SeqCst);` sits between
  `//| stop();` and `self.stop();`. Move it above `//| stop();` with its own `// [deviation: timer_ev.014]` comment
  saying why (stop() returns at once while `is_running_` is false, so an armed entry with the flag false would not be
  disarmed). Include 334 in the DEV .014 line column.

### SHOULD

- **R-S1 (bug98_regress.rs S3, ~245-300).** Replace the helper's 100 ms sleep with a signal: a `cfg(test)` point
  "dying" in `EvTimerHandle::drop` after the `dying_` store and before the disarm (timer_ev.rs:483-485) that only sends
  (no gate). Open `cb_gate` after it is received (plus a short sleep if the stated reason "past its disarm" is to hold
  on base). At head the pass then no longer depends on timing (the store is what the fix needs); on base the test fails
  in every order. Correct handover watch point (b). If the Miri run of S3 flakes before this, the item is blocking.
- **R-S2 (bug98_regress.rs:6).** "this file has no `unsafe`" is false now; say S3 and S4 use the root pointer in two
  `unsafe` blocks. Lines 15-16 can add that S3 and S4 fail natively on 59d00d2a.
- **R-S3 (session.rs:8151).** Revert the session.rs SAFETY-text hunk on this branch and apply it with whichever of
  BUG-98 / BUG-101 lands second (first review S5), or tell the integrator the one-line resolution (C102's surrounding
  code, this branch's text).
- **R-S4 (timer_ev.rs:480).** The SAFETY of `EvTimerHandle::drop` ("after it the entry is gone") now holds because of
  `dying_`; name it: "and `dying_`, stored before the disarm, keeps a start from the running callback from re-arming
  the entry (timer_ev.013)".
- **R-S5 (DEVIATIONS.md timer_ev.010-.014 line columns).** Refresh after fmt, as listed under Records.
- NITs: F1 clause on `run_loop` refusing re-entry; note "native seeds" wording; S4 SAFETY (329) could name
  `callback_`'s mutex beside "atomic".
