# RW-19b S1: item 32 and 32c (A92, coder 92-C1)

Design: `RW-19b-design.md` r3, sec. 3.1 (items 32, 32c), sec. 4 (G32a-d, Miri), sec. 5 row 1, sec. 6 S1 ranges. Base
1e0db7e4 (S0 goldens). Files: `session_alt_speeds.rs`, `session.rs` (base ranges 255-270, 4963-4980, 6196-6240,
6340-6450 only), `tests/session_alt_speeds_test.rs` (:43, :54, :127), `tests/phase6_regress.rs` (:20),
`tests/rw18_regress.rs` (:1149, the Rw19bReenterStub signature line, the two S0 Miri call lines), plus the record rows
in `DEVIATIONS.md`. No edit outside the list was forced (`cargo check --workspace --tests` rc 0, no warnings).

## Form (option A: the decision is returned, the raw callers apply it)
session_alt_speeds.rs (lines of this commit):
- Trait `tr_session_alt_speeds__Mediator::is_active_changed(&self, ..)` (:295); `time` keeps `&mut self` (32c).
- `check_scheduler_decide_(&mut self) -> Option<bool>` (:673) is today's check_scheduler body under its `//|` lines:
  enabled test (`return None`), `mediator_.time()`, `scheduler_change`, log, `scheduler_set_is_active_to_ = Some(active)`,
  then `return Some(active)` where `set_active(active, Scheduler)` stood (`[deviation: session_alt_speeds.009]`).
- `update_scheduler(&mut self) -> Option<bool>` (:658): update_minutes, reset, `check_scheduler_decide_()`.
- `set_scheduler_enabled_decide` / `set_start_minute_decide` / `set_end_minute_decide` / `set_weekdays_decide`
  (`#[must_use] pub(crate)`, :354, :385, :415, :445): field write, then `update_scheduler()`, under the upstream `//|`
  body lines; same order.
- Upstream `&mut self` API kept for standalone objects (upstream tests): `set_scheduler_enabled`, `set_start_minute`,
  `set_end_minute`, `set_weekdays` (:346, :377, :407, :437) and `check_scheduler` (:704) = decide, then
  `if let Some(a) = d { self.set_active(a, Scheduler) }`.
- `set_active__2` is `pub(crate)` (:732; visibility only, it was already `unsafe fn`).
- `load` (:598): `let d = (*this).update_scheduler(); if let Some(a) = d { set_active__2(this, a, Scheduler, false) }`,
  then today's forced `set_active__2(this, is_active, LoadSettings, true)`; one existing block.

session.rs (each in its existing block, apply on `std::ptr::addr_of_mut!((*s).alt_speeds_)`):
- :261 trait impl and :6211 `tr_session__AltSpeedMediator::is_active_changed(&self)` (holds only `session_`).
- on_now_timer :4977 `check_scheduler_decide_()` + apply (Scheduler).
- tr_sessionUseAltSpeedTime :6359, SetAltSpeedBegin :6390, End :6420, Day :6451: `*_decide` + apply (Scheduler).
- tr_sessionUseAltSpeed :6478: `set_active__2(field place, enabled, User, false)`.
- rpcimpl.rs unchanged (it calls the raw C-API fns).

## Per-path trace (after S1)
| entry | before (base) | after |
|---|---|---|
| on_now_timer (every second) | `check_scheduler(&mut)` -> `set_active(&mut)` protected across the mediator -> inline `update_bandwidth(&mut tr_session)` | decide `&mut` ends with its statement; `set_active__2` gets the field's raw place; mediator borrowed `&self` |
| UseAltSpeedTime, SetAltSpeedBegin/End/Day | setter `&mut` -> update_scheduler -> check_scheduler -> set_active, all protected | `*_decide` `&mut` ends with its statement; apply as above |
| UseAltSpeed (RPC alt-speed-enabled) | `set_active(&mut)` protected across the mediator | `set_active__2` on the raw place directly |
| `load` (setSettings) | statement-scoped `update_scheduler()` -> check_scheduler -> `set_active(&mut self)` protected | `update_scheduler()` returns the decision; apply on `this`; forced set after, as before |
| mediator re-entry (32c, user callback -> UseAltSpeed -> set_active__2 -> mediator) | 2nd `&mut` of the mediator Box contents under the protected first | two shared reborrows (`&self`) |
Order of effects: log -> record -> set_active, and `load`'s scheduler apply before the forced set, unchanged (G32a-d pass
unchanged; no golden or existing assert line changed).

## Site mutations (S1): killed 4/4
Applied by `mut.py` (exact-text edit), run `scripts/dev.sh cargo test -p libtransmission --lib -- rw19b` in the Linux dev
container, file restored from its saved S1 copy (`cmp` checked) after each run. Log `ci-logs/A92-S1-mutations.log`.

| M | mutation (line of this commit) | killed by (assert line) | snapshot under the mutation |
|---|---|---|---|
| M32b | apply dropped at tr_sessionSetAltSpeedDay (:6451, `d` forced to None) | G32a :1279 (also G32b :1305, G32c :1338) | `Some([])` |
| M32d | tr_sessionUseAltSpeed (:6478) reason Scheduler | G32b :1305 (also G32c :1338) | `[(t,f,t),(f,f,f)]` (by_user false) |
| M32g | apply dropped at on_now_timer (:4977) | G32c :1338 | `[R1, R2]` |
| M32i | `load`: scheduler apply moved below the forced set | G32d :1376 | `[(f,f,f),(t,f,t)]` |
Every kill is the one the design states (sec. 4). Each run rc 101; 8-10 other `rw19b` tests passed in each.
M32i applied text (review N4): not recorded. The log has no `<`/`>` lines for it and this note states only the
move (scheduler apply below the forced LoadSettings set in `load`), not the exact text.

## Miri
`MIRI_ONLY=rw19b_miri_alt scripts/miri.sh rw18_regress` (container, nightly miri ac8310ba64 2026-11-09,
`-Zmiri-disable-isolation`); rows in `ci-logs/A92-S1-miri.log` (this run's lines of `ci-logs/miri-p4.log`, which was
restored to HEAD). Script rc 0, "failing rows=0 known=0 xargs_rc=0":
- `rw19b_miri_alt_setter_reads_owner` clean (base: Stacked Borrows UB)
- `rw19b_miri_alt_use_alt_speed_reads_owner` clean (base: UB)
- `rw19b_miri_alt_mediator_reenters` clean (base: UB)
The summary's "4 UB" counts the cumulative results file (`target/linux-nightly/miri-results.tsv`, S0 rows), not this
run. `rw19b_miri_blocklists_load_emit_reads_through_raw` is S3b's and was not run.

## Tests
- Filters (sec. 5): `rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist cache inout move c37 tb17 rw19b alt_speed
  phase6 rpc`, one libtest run (`scripts/dev.sh cargo test -p libtransmission --lib -- <filters>`):
  - before (1e0db7e4): `test result: ok. 370 passed; 0 failed; 2 ignored; 0 measured; 1327 filtered out`
    (`ci-logs/A92-S1-before.log`)
  - after: `test result: ok. 370 passed; 0 failed; 2 ignored; 0 measured; 1327 filtered out` (`ci-logs/A92-S1-after.log`)
  - in both: session_alt_speeds_test 6 ok, phase6_regress 4 ok, rw19b 11 ok (G32a-d among them).
- `cargo check --workspace --tests` rc 0 (no warnings); `cargo fmt --all --check` rc 0 (after one `cargo fmt --all`,
  which only re-wrapped the two rw18 Miri call lines); `python3 -I tools/devcheck/devcheck.py <worktree>` rc 0
  (1852 DEV rows, findings 0); `scripts/count-unsafe.sh` rc 0.

## Unsafe (scripts/count-unsafe.sh, 1e0db7e4 -> this commit)
No per-file change (diff of the two outputs is empty): session_alt_speeds.rs 8 -> 8, session.rs 266 -> 266,
rw18_regress.rs 66 -> 66, session_alt_speeds_test.rs and phase6_regress.rs unchanged. TOTAL unsafe 1843 -> 1843,
SAFETY 1901 -> 1901. Production Δp 0 (booked 0), Δt 0 (booked 0). The new code sits in existing blocks; the S0 Miri
call lines keep their one block each.

## Records
- `DEV session_alt_speeds.009` (p6-refactor, new id; anchors in session_alt_speeds.rs and the session.rs callers).
- `CORRECTION session_alt_speeds.007`: the mediator's `is_active_changed` takes `&self` (sec. 3.1 "DEV row .007 text";
  DEVIATIONS.md is append-only, so the text change is a CORRECTION row, as .003).

## Changed lines of existing tests (D-697)
| file:line (base) | change | reason |
|---|---|---|
| tests/session_alt_speeds_test.rs:43 | mock inherent `is_active_changed(&mut self` -> `(&self` | trait method takes `&self` (32c); the mock delegates to it |
| tests/session_alt_speeds_test.rs:54 | mock inherent `time(&mut self)` -> `(&self)` | called from :43 under `&self`; its state is a `Cell` |
| tests/session_alt_speeds_test.rs:127 | trait impl `is_active_changed(&mut self` -> `(&self` | trait signature (32c) |
| tests/phase6_regress.rs:20 | `P6Mediator` trait impl `&mut self` -> `&self` | trait signature (32c) |
| tests/rw18_regress.rs:1149 | `Rw19AltStub::is_active_changed` receiver `&mut self,` -> `&self,` | trait signature (32c); state is `Rc<Cell>` |
| tests/rw18_regress.rs:1611 | `Rw19bReenterStub::is_active_changed` receiver `&mut self,` -> `&self,` | trait signature (32c), the S0 stub's signature line (sec. 4) |
| tests/rw18_regress.rs:1564 | `(*p).set_weekdays(ALL)` -> `let d = (*p).set_weekdays_decide(ALL); if let Some(a) = d { set_active__2(p, a, Scheduler, false) }` (11 lines after fmt, :1564-1574) | the S0 Miri call line S1 changes: what tr_sessionSetAltSpeedDay now does (sec. 4) |
| tests/rw18_regress.rs:1595 | `(*p).set_active(true, User)` -> `set_active__2(p, true, User, false)` (8 lines after fmt, :1605-1612) | the S0 Miri call line S1 changes: what tr_sessionUseAltSpeed now does (sec. 4) |
No assert line and no other test line changed; no test removed.
