# RW-19b S1 code review (A92, reviewer 92-R1 opus)

Commit b6935bcc ("A92: RW-19b S1 item 32 (alt-speed decision returned)"), parent 1e0db7e4 (S0). Against
`RW-19b-design.md` r3 sec. 3.1, 4, 5, 6 and `RW-19b-S1-note.md`. Read-only review; no cargo run (the logs were
checked instead); `devcheck` re-run here.

## Verdict: ACCEPT

No blocking finding. Four non-blocking notes (N1-N4) below. The COORD may take them or not; none changes behaviour.

## Checks

1. **No `&mut` live across re-entry.** Every caller traced (grep of `crates/` and `tools/` for check_scheduler,
   update_scheduler, the four setters, `set_active(`, `set_active__2`, the five C-API fns, `load`):
   - session.rs:4977 on_now_timer, :6359 UseAltSpeedTime, :6390 Begin, :6420 End, :6451 Day: the `*_decide` /
     `check_scheduler_decide_` call is a statement-scoped `&mut tr_session_alt_speeds`; under it only
     `mediator_.time()` runs (`tr_time()`, no re-entry). The apply is `set_active__2(addr_of_mut!((*x).alt_speeds_), ..)`,
     a raw place from the raw session pointer; no reference is held across the mediator.
   - session.rs:6478 UseAltSpeed: raw place directly (base: `set_active(&mut self)` protected across the mediator).
   - session_alt_speeds.rs:607-612 `load`: `update_scheduler()` `&mut` ends with its statement; both applies on `this`.
     Its only production caller is session.rs:5330 (`addr_of_mut!((*this).alt_speeds_)`).
   - Mediator: `set_active__2` (:742-745) reads the flag first, then `(*this).mediator_.is_active_changed(..)` borrows
     only the Box contents, now shared (`&self`, 32c). `tr_session__AltSpeedMediator` holds only `session_` (no
     interior state), so the inline `update_bandwidth(&mut tr_session)` and a user callback re-entering
     `tr_sessionUseAltSpeed` form a second shared reborrow of the mediator only; the `&mut tr_session` retag covers the
     Box pointer field, not the heap mediator.
   - rpcimpl.rs:1772-1799 reach the C-API fns through `sess_set!` (raw `tgt`, rpcimpl.rs:301-321); session_test.rs:706
     passes `this.session_` (raw). The `&mut self` upstream API (`set_*`, `check_scheduler`) has no production caller
     left: only session_alt_speeds_test.rs and phase6_regress.rs:35-36, :100-103 (standalone objects), as designed.
   - All trait impls updated (session.rs:261, session_alt_speeds_test.rs:127, phase6_regress.rs:20,
     rw18_regress.rs:1148, :1627); no impl in crates/daemon or tools.
   - Miri evidence: ci-logs/A92-S0-miri.log shows the three S1 tests UB at base (protected Unique popped at
     rw18_regress.rs:1156, :1611); ci-logs/A92-S1-miri.log shows all three clean, `failing rows=0 xargs_rc=0`.
2. **Order of effects identical.** check_scheduler_decide_ keeps log -> `scheduler_set_is_active_to_ = Some(active)`
   and returns where `set_active` stood; every caller applies immediately after with reason Scheduler, before anything
   else (on_now_timer's `set_interval` stays after the apply; setters end with the apply as upstream's setters end with
   update_scheduler). `load`: scheduler apply before the forced LoadSettings set, as base. UseAltSpeed: same
   `set_active__2(.., User, false)` that `set_active` called. The callback runs inline in the same place; RPC-visible
   state (settings_.is_active, scheduler record) is written in the same order. G32a-d pass unchanged (after log).
3. **Unsafe.** `+`/`-` unsafe lines pair one for one (6 blocks in session.rs, the `set_active__2` signature
   visibility only, 2 S0 Miri call blocks in rw18); the decide fns and wrappers are safe and contain no `unsafe`;
   no unsafe moved into a helper. Note's count-unsafe 1843 -> 1843, production Δp 0 = booked 0.
4. **File list / ranges.** All hunks against f3c2ce21 fall in the S1 ranges: session.rs 261, 4974-4975, 6204,
   6349-6350, 6374-6375, 6398-6399, 6423-6424, 6445-6446 (session.rs is unchanged between f3c2ce21 and 1e0db7e4);
   session_alt_speeds.rs 294, 342-408, 560-565, 612-668 (661 is S0's hook); test lines exactly :43, :54, :127, :20,
   rw18 :1149, :1564, :1595, :1611. No other file. See N3 for :1611.
5. **Changed test lines (8).** Each row in the note's D-697 table is forced: five are the `&self` trait signature
   (32c) or the mock's inherent `time` called from `&self` (state already a `Cell`); two are the S0 Miri call lines
   the design names (sec. 4) and now read exactly the session.rs call they mirror; :1611 is the S0 stub signature the
   design names. No assert line changed, no test removed.
6. **DEVIATIONS rows.** `DEV session_alt_speeds.009`: 6-field form as .008, category p6-refactor, anchor :344 is the
   first `[deviation: session_alt_speeds.009]` marker; upstream locators verified (session-alt-speeds.h:114-152 the
   four setters, .cc:22-69 load..check_scheduler, session.cc:626 the on_now_timer call, session.cc:1292-1345 the five
   C-API fns). Text matches the code. Cross-file markers in session.rs have precedent (session.rs at base carries
   rpc_server/session_id/timer ids). `CORRECTION session_alt_speeds.007`: 2-field form as `CORRECTION
   session_alt_speeds.003`; content correct (trait `is_active_changed` `&self`, `time` keeps `&mut self`). devcheck
   here (upstream rsynced into this worktree): `checked 1852 DEV rows ... findings 0`.
7. **Mutations.** ci-logs/A92-S1-mutations.log: M32b (Day apply dropped) -> G32a :1279 `Some([])`, plus G32b/G32c;
   M32d (UseAltSpeed reason Scheduler) -> G32b :1305 by_user false; M32g (timer apply dropped) -> G32c :1338
   `[R1,R2]`; M32i (load apply below forced set) -> G32d :1376 `[(f,f,f),(t,f,t)]`. Each is the design's sec. 4 kill
   with the design's predicted snapshot; rc 101 each; restored.
8. **L2.** No assert, unwrap, expect or RefCell borrow added (grep of the `+` lines); the `unwrap` in on_now_timer's
   `set_interval` line is base code outside the hunk.
9. **`//|` lines.** None added, removed or moved (`git show b6935bcc -- crates | grep '^[-+]\s*//|'` empty).

## Notes (non-blocking)

N1. session_alt_speeds.rs:729-732 `set_active__2` is now `pub(crate)` and called from session.rs, but its contract is
only the `// SAFETY:` line, while its sibling `load` (:595-597) carries a `/// # Safety` doc. Suggested (later stage or
now, doc only, inside range 605-690 of f3c2ce21): add above :731
`/// # Safety` / `/// \`this\` must point at a live object; no reference to the whole object may be live across the call (the mediator may reach it through another pointer).`

N2. session_alt_speeds.rs:658 `update_scheduler` and :673 `check_scheduler_decide_` return the decision without
`#[must_use]` (the design asks it only on the four `*_decide` setters). A future caller that drops it reproduces
M32b/M32g silently; the goldens catch the present sites. Optional: add `#[must_use]` to both.

N3. target/sched/inflight-A.txt S1 line lists `tests/rw18_regress.rs(1149; S0 Miri call lines)` but not :1611
(Rw19bReenterStub signature), which design sec. 3.1 and 4 assign to S1. Same cell, file already held by S0/S1; no
other holder affected. Record-only: the COORD may add `1611` to the S1 line.

N4. ci-logs/A92-S1-mutations.log shows the applied text (`<`/`>` lines) for M32b, M32d, M32g but not for M32i. The
snapshot equals the design's prediction for that mutation, so the kill is not in doubt; for the record the mutated text
could be appended to the log.

## Evidence
- `git show b6935bcc` (11 files, +1112 -36); `git diff -U0 f3c2ce21 b6935bcc` hunk headers for the range check.
- ci-logs/A92-S1-before.log / -after.log: `370 passed; 0 failed; 2 ignored` both; rw19b 11 ok, session_alt_speeds_test
  6 ok, phase6_regress 4 ok.
- ci-logs/A92-S1-miri.log (3 clean), ci-logs/A92-S0-miri.log (same 3 UB at base).
- devcheck rc 0, findings 0 (this worktree, upstream copied with the rsync form).
