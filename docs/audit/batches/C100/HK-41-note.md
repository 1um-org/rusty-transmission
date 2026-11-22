# HK-41: rw31f timing tests under load (C104-H41a, test-only)

OWNER ruling HK-41, part a (test side only), two items: A the coalesce unit test, B the calibrated k of the rw31f
harness. Part b (C108-H41b): done, see "Part b" at the end. Part a fix commit 3602a1ae on branch C100-H38 (base ea461e09).

## Part a

### A. `ev_loop_waker_coalesces_cross_thread_activations`
Test `tests::rw31f_golden::ev_loop_unit::ev_loop_waker_coalesces_cross_thread_activations`
(crates/libtransmission/src/tests/rw31f_ev_loop_unit.rs:325-366 on ea461e09). Found: HK-38 module repeat 2/100 (runs 50,
62) and HK-38 natural run 1/300 (run 117), panic at :359 "wakes coalesce: 100 for 100 activations"; passed on re-run.

Cause
- `LoopSched::wake_needed` (ev_loop.rs:114-123) wakes only when `polling && !wake_pending` and then sets
  `wake_pending`; the post-poll section (ev_loop.rs:637-641) clears `polling` and `wake_pending`. Producers:
  `push_activation` (ev_loop.rs:895), `activate` (ev_loop.rs:918).
- Under load the loop thread can return from the poll, run the activation and be back in the poll before the producer
  makes its next `activate()`. Then every activation finds `polling && !wake_pending` and wakes: 100 wakes for 100
  activations is correct behaviour, not a lost coalescing.
- Design promise: at most one wake per poll return, not fewer wakes than activations. RW-31f-design.md sec. 2.3
  (Invariant W, lines 406-410: `if polling && !wake_pending && (...) { wake_pending = true; ... }`) and ev_loop.rs:113
  ("Wakes coalesce: once a wake is pending no other producer wakes until the loop returned from its poll").
  libevent the same: `evthread_notify_base` returns without notifying while `is_notify_pending` (event.c:2546-2548);
  the drain callbacks clear it after the loop woke (event.c:3594, 3613).

Reproduction (scratch, reverted; ci-logs/C104-H41a-repro.log + .rc)
On ea461e09, line count kept: after each `e.activate()` the test waited until that activation ran and the loop was
polling again (`wait_until(.., || ran == i + 1 && test_hooks::polling(..))`). `scripts/dev.sh cargo test -p
libtransmission --lib -- --exact <test>`: rc 101, panic at rw31f_ev_loop_unit.rs:359:9 "wakes coalesce: 100 for 100
activations". Nothing else showed. Reverted; `git diff` empty. Load 22.70 at start, 21.84 at end.

Old and new assertion
| | old (ea461e09) | new (3602a1ae) |
|---|---|---|
| runs | one burst of 100 activations | up to 5 rounds on the same loop; each round waits until the loop polls, then 100 activations |
| every activation ran | `ran == 100` within 5 s x k, "every activation ran" (:353-356) | `ran == 100 x round` within 5 s x k, "every activation ran (round r)", every round (:361-365) |
| wake count | `(1..100).contains(&wakes)`, "wakes coalesce: {wakes} for 100 activations" (:357-360) | every round `(1..=100).contains(&wakes)` (:367-370); the test passes on the first round with < 100 (coalescing seen) |
| no round coalesces | (one round: the panic above) | panic "HK-41: wakes never coalesced: [..] for 100 activations in each of 5 rounds" (:376-379); no vacuous pass |
Changed lines of the existing test: the setup wait, `w0`, the activation loop and the two assertions moved into the
round loop (re-indented); the upper wake bound 99 -> 100 inside a round (reason above), with the "< 100 seen" assertion
after the rounds. The doc comment line (:325) and the rest of the file are unchanged. A 5-line HK-41 comment added.

Mutation (ci-logs/C104-H41a-mutation-coalesce.log + .rc, ci-logs/C104-H41a-mutation-coalesce-counts.log)
- Mutation 1 as ruled, "activate/push_activation wake whenever `polling` is set, ignoring `wake_pending`":
  ev_loop.rs:895 and :918 `st.sched.wake_needed(true, None) || st.sched.polling`. Fixed test: rc 0 in 5 of 6 runs
  (SURVIVED); in the 6th run (a scratch copy that printed every round, ci-logs/C104-H41a-mutation-coalesce-counts.log)
  all 5 rounds gave 100 and it panicked at the HK-41 assertion. NOT reliably killed. Reason: with this mutation the
  extra wakes happen only while the loop is still inside its poll after the first wake (microseconds); whenever the
  loop thread leaves the poll during the burst, later activations find `polling == false` and do not wake, so a round
  has < 100 wakes and the test passes. The old test (one round, same `< 100` check) does not kill it either. Killing it
  deterministically needs a count of poll returns (a new test hook in ev_loop.rs: product file, outside "test side
  only"). For the COORD / OWNER.
- Mutation 2 (supporting, shows the test is not vacuous): both producers wake on every activation
  (`{ let _ = st.sched.wake_needed(true, None); true }`): rc 101, "HK-41: wakes never coalesced: [100, 100, 100, 100,
  100] for 100 activations in each of 5 rounds". Killed.
- Both reverted; `git diff` of ev_loop.rs empty.

Repeat (docs/audit/batches/C100/hk41-repeat.sh = hk42-repeat.sh with HK-41 SPECS and counts; ci-logs/C104-H41a-repeat.log
+ .rc, .load, ci-logs/C104-H41a-repeat/)
Head 3602a1ae, one container swc-c104-h41a, per-run timeout 120 s. macOS host load 21.54 at start, 18.99 at end; inside
the container VM 5.06 at start, 2.13 at end (other tracks running; no wait).
| spec | runs | pass | fail | hang |
|---|---|---|---|---|
| hk41_alone (`--exact`) | 200 | 200 | 0 | 0 |
| hk41_module (`rw31f_golden::ev_loop_unit`, parallel threads) | 100 | 100 | 0 | 0 |
The test: ok 300, FAILED 0, "never coalesced" panics 0.

### B. k calibration (OWNER ruling option 1)
Where: the rw31f harness `k()` only (crates/libtransmission/src/tests/rw31f_loop_cases.rs:27-50 on 3602a1ae; was
:23-26). test_fixtures.rs not touched; no migrated or golden body line changed; no retry wrapper. One dated header
line at the file's "never changes" marking (:11-12).

Reason (difference to libevent's runner): libevent's regress tests run under tinytest with TT_FORK, each test in its own
forked process, one at a time: `LEGACY(loopexit, TT_ISOLATED)` and `LEGACY(loopexit_multiple, TT_ISOLATED)`
(regress.c:3548, 3549; also simpletimeout :3546), `#define TT_ISOLATED TT_FORK|TT_NEED_SOCKETPAIR|TT_NEED_BASE`
(regress.h:101), forked run in tinytest.c:335-336. Here the migrated tests run as threads of one test binary, in
parallel with the other rw31f tests, and the C104-R2 group repeat ran 4 such binaries at once in one container. The
same C bounds therefore see scheduling delays the C runner never sees. The three late measurements in the C104-R2 group
repeat (ci-logs/C104-R2-group/):
- test_loopexit_multiple: 322 ms, expected 200 +- 50 (fail-w4-i41.log:109)
- test_loopexit: 356 ms, expected 300 +- 50 (fail-w4-i41.log:114)
- test_loopexit_multiple: 264 ms, expected 200 +- 50 (fail-w1-i50.log:109)
All at k=1. (HK-38-note.md group table corrected: it had 356 ms under test_loopexit_multiple and 264 ms under
test_loopexit; counts 2/300 and 1/300 unchanged.)

The migrated lower bounds stay the C ones: `test_timeval_diff_eq` (rw31f_migrated.rs:75-87) keeps `actual >= diff - 50`
unscaled; only its upper bound `diff + 50 x k` (a deadline) moves with k.

Form: at the first `k()` call of a test binary (OnceLock): o = worst overshoot, in whole ms (truncated), of 20 sleeps of
10 ms; k = max(`test_deadline_scale()` (env TR_TEST_DEADLINE_SCALE), clamp(1 + ceil(o / 50 ms), 1, 4)); one stderr line
"rw31f k=<k> (env <e>, overshoot <o> ms)", written with `writeln!(std::io::stderr())` so libtest's capture does not hide
it. Note on the formula: any worst overshoot of 1 ms or more gives k >= 2; only o = 0 ms gives 1.

Calibrated k seen (env unset): k=2 (overshoot 4 ms, ci-logs/C104-H41a-fixed.log, load 20.19 -> 23.06; all 100 rw31f lib
tests ok); k=2 (overshoot 5 ms, ci-logs/C104-H41a-mutations-k4/N-T8-detail.log run B). With env 4: k=4 in every run
(overshoot 3-5 ms).

Mutations re-run at k=4 (TR_TEST_DEADLINE_SCALE=4; runner target/h41/mk4.py, not kept: S2m mutations by `git apply` of
the diff at the top of ci-logs/C100-S2m-mut-<id>.log, N-T5 re-made by hand on the moved code (same change, second
`self.evbase_.loopexit()` in Drop removed); S1b mutations by ci-logs/C100-S1b-mutations.py; each alone on 3602a1ae,
reverted, ev_loop.rs / session_thread.rs / timer_ev.rs checked clean). Summary ci-logs/C104-H41a-mutations-k4.log, per
mutation ci-logs/C104-H41a-mutations-k4/<id>.log + .rc. Unmutated baseline at k=4: rw31f 100 passed
(ci-logs/C104-H41a-k4-baseline.log). Selection: every mutation whose recorded kill is a k-scaled bound (watchdog
`deadline_ms`, `wait_until`/`recv_timeout` limits, upper bounds `x k`) or that the ruling named.
| mutation | golden(s) | bound that kills | k=4 |
|---|---|---|---|
| N-T6 | T6 | fire within 50 + 200 x k ms | killed (T6 "the 50 ms timer did not fire", also T11) |
| N-T7 | T7 | served within 200 x k ms | killed (T7 "the readable fd was not served") |
| **N-T8** | T8 | 20th fire <= 1000 + 150 x k ms | **SURVIVED** (20th fire after 1287 ms, bound 1600 ms) |
| K10b | T9 (+T1, T5, T6, T11) | latency <= 50 x k, recv 1 s x k, watchdogs | killed (T9 "round 1: did not run", T11 round 0, T1/T5/T9 watchdogs 80 s / 37 s) |
| K10a | T11 | fire within 1 s x k | killed (T11 "round 1: the 1ms timer did not fire within 1 s x k") |
| N-T5 | T5 | watchdog 8 s x k + 5 s | killed (T5) |
| N-R2 | R2 (+R3, R5, R14) | watchdog 10 s x k | killed |
| N-R3 | R3 | (named by the ruling) | killed |
| N-R12 | R12 (+R2, R3) | (named; C lower bound, unscaled) | killed |
| N-R14 | R14 | (named) | killed |
| N-R7 | R7 | watchdog 10 s x k | killed |
| N-R8 | R8 | watchdog 10 s x k | killed |
| N-L6 | L6 | recv 1 s x k | killed |
| W23 | L6 | recv 1 s x k | killed |
| N-L8 | L1, L6-L10, F1g | watchdogs, recv 1 s x k | killed |
| N-F1c | F1c (+F1d, F1h) | wait_until 1 s x k | killed |
| N-F1d | F1d | wait_until 1 s x k | killed |
16 of 17 still killed at k=4. Not re-run (kill not a k-scaled bound: order or value assertions): N-T1, N-T2, N-T3,
N-T4, N-R1, N-R4b, N-R5, N-R6, N-R9..N-R11, N-R13, N-R15, and the other S1b L/F mutations.

N-T8 (finding for the COORD / OWNER): T8's bound 1000 + 150 x k ms (rw31f_thread_cases.rs:324) kills N-T8 only at k=1
(S0: mutated 1287 ms; S2m: 1330 ms; bound 1150). At k=2, the value the calibration gives on this host, the bound is
1300 ms, and N-T8 measured 1276 ms: it SURVIVES at the calibrated k too (ci-logs/C104-H41a-mutations-k4/N-T8-detail.log,
run A k=4: 1287 ms, run B k=2: 1276 ms, both ok). The design (RW-31f-design.md:728) says "T8 assumes k <= 4", but the
kill margin is only at k=1. With this calibration T8 no longer guards against its mutation. Options are the OWNER's
(e.g. T8 outside the calibrated k, or a T8 bound that does not scale linearly); nothing changed here.

Checks: `scripts/dev.sh cargo fmt --all -- --check` rc 0 (ci-logs/C104-H41a-fmt.log); `scripts/dev.sh cargo clippy -p
libtransmission --lib --tests -- -D warnings` rc 0 (ci-logs/C104-H41a-clippy.log); rw31f lib tests 100 passed
(ci-logs/C104-H41a-fixed.log); devcheck rc 0 (ci-logs/C104-H41a-devcheck.log).

## Part b (C108-H41b, test-only, OWNER rulings 1-7)
Branch C100-H38, base 0d5afd5c. No production file changed (`git diff` of ev_loop.rs, session_thread.rs, timer_ev.rs empty after
every mutation run; each runner compares the three files with copies and prints "restored identical: yes"). Changed files:
rw31f_loop_cases.rs (k(), L6, header), rw31f_thread_cases.rs (T6-T9, header), RW-31f-design.md (sec. 3.2, bound text and a
dated HK-41 paragraph). rw31f_ev_loop_unit.rs and rw31f_migrated.rs not touched. Runners (committed, in-container):
hk41b-mutations.sh, hk41b-t8.sh, hk41b-coalesce.sh, hk41-repeat.sh (extended). Dated "never change" lines (2026-11-22) in the
headers of rw31f_loop_cases.rs (L6, k()) and rw31f_thread_cases.rs (T6-T9) point to this note. Old failure reproduction: none of
these failures is deterministic (late wakes and late fires on a loaded host; HK-38 / C104-R2 group repeat), so there is no
same-panic reproduction to record; the named mutation of each is re-run and killed instead (below).

### 1. k calibration (ruling 1)
k = max(env TR_TEST_DEADLINE_SCALE, clamp(1 + floor(o / 50 ms), 1, 4)); o = worst overshoot in whole ms of 20 sleeps of 10 ms. k is
1 unless the worst overshoot reaches 50 ms. Part a text above said "ceil" and "any overshoot of 1 ms or more gives k >= 2": superseded
(that gave k=2 at every observed overshoot of 3-5 ms). Observed with the env unset: k=1 (overshoot 4 ms, ci-logs/C108-H41b-fixed.log).

### 2. Coalesce mutants -> tests (ruling 2) ci-logs/C108-H41b-coalesce.log, C108-H41b-coalesce/ (hk41b-coalesce.sh, 6 runs per cell)
| mutant (ev_loop.rs, both producers :895 and :918) | `ev_loop_waker_coalescing_rule` | `ev_loop_waker_coalesces_cross_thread_activations` |
|---|---|---|
| none (control) | 6 of 6 pass | 6 of 6 pass |
| M1 ruled: `st.sched.wake_needed(true, None) \|\| st.sched.polling` (wake whenever polling, ignoring wake_pending) | 6 of 6 PASS: mutant NOT killed | 2 of 6 fail: killed in 2 of 6 only |
| M2: wake on every activation (`{ let _ = ..; true }`) | 6 of 6 pass: not killed | 6 of 6 fail: killed |
RESULT: the rule test does NOT kill the ruled mutant (0 of 6, not 6 of 6). Reason: it calls `LoopSched::wake_needed` directly; M1 changes
the two callers (`activate`, `push_activation`), which the rule test never reaches. Per the ruling this item stops here: no test
changed. "Wake on every activation" -> cross-thread coalesce test (6 of 6). Ruled mutant M1 -> the cross-thread test in 2 of 6
runs only, as in part a (5 of 6 survived there); a deterministic kill needs a hook counting poll returns or a test of the
producers (`activate` / `push_activation`) on a `LoopCore` without a loop thread: both are product-side, outside this task. For the OWNER.

### 3. T8 (ruling 3) ci-logs/C108-H41b-t8.log, C108-H41b-t8/ (hk41b-t8.sh, 10 runs per cell, unmutated and N-T8, k = 1, 2, 4 forced and the calibration)
Measured median of the 19 intervals: unmutated 42-52 ms in all 40 runs; N-T8 52-71 ms. The ruled rule alone (median <= 60 ms) does NOT
kill N-T8 in every run: first measurement (8 runs per k, 20 fires; log overwritten by the second measurement) it passed in 3 of 8 at k=1,
3 of 8 at k=2, 2 of 8 at k=4 (medians 53-57 ms); second measurement (10 per k, 40 fires, ci-logs/C108-H41b-t8.log): median <= 60 ms in 4 of
10 at k=1, 4 of 10 at k=2, 2 of 10 at k=4, 1 of 10 calibrated (medians 52.6-59.5 ms; mutated rounds are quantised by the 20 ms callback, 3
passes = 63 ms, sometimes fewer). So the bound is FIXED (not x k), and the median alone is not enough: T8 now collects 40 fires and also
bounds the 40th fire at 2200 ms after T0. Measured 40th fire: unmutated 2.022-2.050 s (40 of 40), N-T8 2.395-2.652 s (40 of 40, drift 10-17 ms
per round, so at least 350 ms late). Result: N-T8 killed in 40 of 40 runs (k = 1, 2, 4, calibrated; 10 each; unmutated 40 of 40 pass).
| | old | new |
|---|---|---|
| fires collected | 20 (`>= 20`, within 3 s x k) | 40 (`>= 40`, within 5 s x k) |
| lower bound | `fires[19] >= 998 ms` | unchanged |
| upper bound | `fires[19] <= 1000 ms + 150 ms x k` | median of the first 19 intervals `<= 60 ms` (fixed) and `fires[39] <= 2200 ms` (fixed) |
The old upper bound is withdrawn (it let N-T8 survive at k = 2 and 4).

### 4. T9, T6, T7, sleeps (ruling 4)
| test | old | new |
|---|---|---|
| T9 (`t9_queue_from_another_thread_wakes_the_idle_loop`) | every round `latency <= 50 ms x k` | every round `latency <= 1 s x k` (recv_timeout 1 s x k as before) and the median of the 200 round times `<= 50 ms x k` |
| T6 upper bound | `fired - start <= 50 ms + 200 ms x k`, `start` before `start_single_shot` | `fired - after_start <= 50 ms + 200 ms x k`, `after_start` taken after the call returned; the lower bound `fired - start >= 49 ms` still counts from before the call (never early) |
| T7 | `served <= 200 ms x k` | `served <= 1 s x k` |
| L6 sleep | `sleep(100 ms)`, "loop is now blocked" | `wait_until(5 s x k, test_hooks::polling(base))` |
| T7 sleep | `sleep(100 ms)` | `wait_until(5 s x k, test_hooks::polling(base))` |
| T6, T11 sleep | `sleep(100 ms)` after arming the 30 s timer | KEPT (reported, no new hook). Tried first: waiting on `polling` there. The hook is already true while the loop is still in the poll that the 30 s arm's own wake interrupts, and that pending wake covers the next arm: with it N-T6 passed T6 (killed by T11 only). No existing hook shows "back in the poll with a 30 s sleep" |
All hook waits use the existing `test_hooks::polling` (no production change). T6 lines changed also: `at`/`at_after` computed with `saturating_duration_since`.

### 5. Design text (ruling 5)
RW-31f-design.md sec. 3.2: line 728 (k text), rows T6, T7, T8, T9, T11, and a dated HK-41 paragraph after the T table: product promise
(at most one wake per poll return; a timer never fires early; a repeating timer is rescheduled from its deadline, drift as libevent) versus test
tolerance (lateness bounds, T8 bounds, waits). The "T8 assumes k <= 4" sentence is gone.

### 6. Mutations re-run at k = 4 (ruling 6) ci-logs/C108-H41b-mutations.log, C108-H41b-mutations/ (hk41b-mutations.sh, TR_TEST_DEADLINE_SCALE=4; diffs from
ci-logs/C100-S2m-mut-<id>.log and C100-S1b-mut-<id>.log applied alone with patch, `git diff` of the product files empty after)
All 17 KILLED, final head, load 2-4 in the container VM: N-T6 (T6 "the 50 ms timer did not fire", T11), N-T7 (T7 "the readable fd was not served"),
N-T8 (T8 median interval 62.2 ms; "40th fire" bound shown in section 3), K10b (T9 "round 1: did not run", T11, T1/T5 watchdogs), K10a (T11), N-T5, N-R2,
N-R3, N-R12, N-R14, N-R7, N-R8, N-L6 (L6 "did not end within 1 s x k of loopexit"), W23 (L6), N-L8, N-F1c, N-F1d. No survivor. (An earlier run of
the same 17 on a version of T6/T11 that waited on the polling hook showed N-T6 surviving T6: that is why T6 and T11 keep their sleep, section 4.)

### 7. Checks and repeat (ruling 7)
- fmt: `scripts/dev.sh cargo fmt --all -- --check` rc 0 (ci-logs/C108-H41b-fmt.log); clippy `-p libtransmission --lib --tests -- -D warnings` rc 0
  (ci-logs/C108-H41b-clippy.log); devcheck rc 0 (ci-logs/C108-H41b-devcheck.log); all rw31f lib tests once on the final head: 100 passed, k=1
  (overshoot 5 ms, env unset; ci-logs/C108-H41b-fixed.log).
- Repeat (hk41-repeat.sh, specs hk41b_set and hk41b_all; ci-logs/C108-H41b-repeat.log, .load, C108-H41b-repeat/; head = the fix commit, env
  TR_TEST_DEADLINE_SCALE unset so the calibration is tested; one container swc-h41b-rep, per-run timeout 300 s):
| spec | runs | pass | fail | hang |
|---|---|---|---|---|
| hk41b_set (L6, T6, T7, T8, T9 together, parallel threads) | 300 | 300 | 0 | 0 |
| hk41b_all (all 100 rw31f lib tests, parallel threads) | 40 | 39 | 1 | 0 |
  Changed tests over the 340 runs: L6, T6, T7, T8, T9 each ok 340, FAILED 0. Coalesce test in the 40 full runs: ok 40.
  k seen by the 340 runs (hk41-k.txt): k=1 in all 340; worst overshoot seen 30 ms (so the calibration never reached 2).
  Loads: macOS host 14.92 (1-minute) at start, 4.34 at end (ci-logs/C108-H41b-repeat.load); container VM 2.00 at start, 1.20 at end (summary).
  The one failure (hk41b_all run 7, ci-logs/C108-H41b-repeat/fail-hk41b_all-7.log): `tr_dht::rw31f_s4d_dht_tests::
  rw31f_s4d_get_nodes_from_name_failure_adds_nothing_and_warns`, panic at tr_dht.rs:1513:9, expected `[]` (13 s into a run of 100 parallel
  tests); not a test of this unit and not touched by it; 39 of 40 other full runs passed it. FINDING for the COORD / OWNER, needs a home
  (not reproduced here; likely an assertion on a log or DNS-failure result shared with parallel tests).
- Load note: the load at the repeat was 15 on the host at start (tests ran in the container VM at 1-2), lower than the part a repeat
  (host 21.5); the calibration measured at most 30 ms of overshoot, so it chose k=1 throughout.

## Part c (C108-H41c, OWNER rulings 1-3)
Branch C100-H38, base db274bfe, fix commit 7a0f24d7. Changed: ev_loop.rs (`#[cfg(test)]` only), rw31f_ev_loop_unit.rs (new test),
rw31f_thread_cases.rs (T8, header), RW-31f-design.md (T8 row, HK-41 paragraph). Runners (committed, in-container unless noted):
hk41c-coalesce.sh (new), hk41c-cfgtest-strip.py (new, host), hk41b-mutations.sh (+ COAL-M1), hk41-repeat.sh (+ hk41c_pair).

### 1. Coalesce: poll-return counter and new test (ruling 1)
ev_loop.rs, three `#[cfg(test)]` additions, nothing else (git diff --numstat 15212a09: 12 added, 0 removed): field `sleep_returns: u64`
in `CoreState` beside the existing hooks `rearm_mods` / `epoll_log` (ev_loop.rs:237-240); in the post-poll section, under `state`, before
`polling` is cleared: `#[cfg(test)] if st.sched.polling { st.sleep_returns += 1; }` (:644-647); accessor `test_hooks::sleep_returns(base)`
beside `test_hooks::polling` (:1343-1346).
Token identity (ci-logs/C108-H41c-cfgtest-strip.log, hk41c-cfgtest-strip.py): ev_loop.rs lexed (comments dropped, doc comments kept),
every `#[cfg(test)]` construct with its attributes stripped (21 at 15212a09, 23 on the head, each printed), then compared:
10732 tokens each side, TOKEN-IDENTICAL: yes, rc 0. The non-test build of ev_loop.rs is that of 15212a09.

The inequality: at every moment, `wakes` (Waker::wake calls) <= `sleep_returns` (returns from a blocking poll, i.e. a poll entered with
`polling` set) + 1, reading `wakes` first. Why it can never fail on correct code:
- every `self.wake()` in ev_loop.rs (activate :926, push_activation :903 (15212a09 :918, :895), the two deadline producers via `wake_needed`, `removal_wake`
  in del / free_event / fd changes / remove_watch, event_base_free) is called only after its caller turned `wake_pending` false -> true
  under `state`, and that requires `polling` (`wake_needed` :116, `removal_wake`, the free path);
- `polling` is set only in the pre-poll section of a poll that sleeps (:625) and cleared in that poll's post-poll section, which also
  clears `wake_pending` (:648-649) and counts the return when `polling` was set; `wake_pending` is cleared nowhere else and set only
  while `polling`; so one blocking poll holds at most one false -> true turn;
- hence every wake but the one of a poll still in progress is followed by a counted return: wakes <= turns <= returns + 1. Reading
  `wakes` before `sleep_returns` (both monotonic) keeps it. Busy (zero-timeout) polls are not counted: they cannot hold a turn.
Test `tests::rw31f_golden::ev_loop_unit::ev_loop_wakes_at_most_one_per_poll_return` (rw31f_ev_loop_unit.rs:386-464): 50 rounds from the
test thread (not the loop thread), each started once `test_hooks::polling` is true, of 20 activations back to back (odd rounds
`ActiveEvent::activate` of 20 events, even rounds 20 `EvLoop::once_now`, so both producers); every round asserts that all activations so
far ran (20 x round within 5 s x k) and the inequality (:448); all 1000 run. Seen on correct code: wakes = returns (50-326) in all runs.

Mutants (ci-logs/C108-H41c-coalesce/summary.txt, hk41c-coalesce.sh, 20 runs per cell, env unset, container load 1.9-2.3):
| mutant (ev_loop.rs :895 and :918) | new test (wakes <= returns + 1) | cross-thread test (unchanged) |
|---|---|---|
| none (control) | 20 of 20 pass (50-51 wakes, 50-51 returns) | 20 of 20 pass |
| ruled: `st.sched.wake_needed(true, None) \|\| st.sched.polling` | **20 of 20 killed**, with high probability by construction, not deterministic (part d) ("wakes 20 > blocking-poll returns 1 + 1 (round 1)", once 2 + 1) | (not run) |
| wake on every activation (`{ let _ = ..; true }`) | 20 of 20 killed (shown) | **20 of 20 killed** ("wakes never coalesced: [100 x 5]") |
Mapping: ruled mutant -> `ev_loop_wakes_at_most_one_per_poll_return`; wake on every activation -> `ev_loop_waker_coalesces_cross_thread_activations` (part d replaced that test's body, see Part d)
(that test stays as part a left it).

### 2. T8 (ruling 2) ci-logs/C108-H41c-t8/summary.txt (hk41b-t8.sh, HT_RUNS=40; container load 2.2 -> 3.3, host 6-19)
The N-T8 drift per interval is set by the busy fd callback that runs before the timer in every pass: 20 -> 40 ms. Without drift the
deadlines stay 50 ms apart and each fires at the first pass start after it: most intervals are one pass (40-50 ms). With N-T8 (`now +
every`) a round starts its 50 ms from the start of the pass that fired it, which a 40 ms pass never reaches in one pass: every interval
is two passes, >= 80 ms. The median (now over all 39 intervals of the first 40 fires) is the discriminator, fixed at 60 ms.
| | unmutated (40 runs each) | N-T8 (40 runs each) |
|---|---|---|
| k=1 | 40 pass; median 41.6-47.8 ms; 40th fire 2.045-2.090 s | 40 killed; median 80.4-92.1 ms; 40th 3.145-3.621 s |
| k=2 | 40 pass; median 41.0-47.6 ms | 40 killed; median 80.3-90.5 ms |
| k=4 | 40 pass; median 41.0-47.9 ms | 40 killed; median 81.9-91.6 ms |
| calibrated (env unset, k=1) | 40 pass; median 40.1-48.7 ms | 40 killed; median 81.8-92.3 ms |
Every N-T8 kill is by the median (the 40th fire, at most 3.621 s, is under the 4 s x k cap even at k=1).
| | part b (old) | part c (new) |
|---|---|---|
| busy callback | 20 ms | 40 ms (:318) |
| fires collected | 40, within 5 s x k | 40, within 6 s x k |
| lower bound | `fires[19] >= 998 ms` | unchanged (:347) |
| median | of the first 19 intervals `<= 60 ms` (fixed) | of the 39 intervals `<= 60 ms` (fixed; the discriminator) (:354-357) |
| 40th fire | `<= 2200 ms` (fixed; the discriminator) | `<= 4 s x k` (only a cap against a hang) (:358-361) |
Changed lines of T8: the comment above it (20 -> 40 ms), the sleep, the wait limit, the gaps/median lines, the eprintln text, the
comment and the two upper assertions. Header "never change" line of rw31f_thread_cases.rs: dated part c addition (:5-7). Design:
RW-31f-design.md T8 row and the HK-41 paragraph (T8 bounds; the inequality and its test named under the product promise).

### 3. T6 and T11 sleeps (ruling 3)
T6 and T11 keep their 100 ms sleep after arming the 30 s timer: waiting on the `polling` hook there let N-T6 pass T6 (part b section 4;
accepted by the OWNER).

### 4. Mutations at k = 4, 18 (ci-logs/C108-H41c-mutations/summary.txt, hk41b-mutations.sh, head = the fix, container load 3-9)
All 18 KILLED, files restored identical: N-T6 (T6, T11), N-T7 (T7), N-T8 (T8 "median interval 82.67 ms"), K10b (T9, T6, T11, T1/T3/T5
watchdogs), K10a (T11), N-T5, N-R2, N-R3, N-R12, N-R14, N-R7, N-R8, N-L6 (L6), W23 (L6), N-L8, N-F1c, N-F1d, and COAL-M1 = the ruled
coalesce mutant (new test, "wakes 15 > blocking-poll returns 2 + 1 (round 1)").

### 5. Checks and repeat
- fmt rc 0 (ci-logs/C108-H41c-fmt.log), clippy `-p libtransmission --lib --tests -- -D warnings` rc 0 (ci-logs/C108-H41c-clippy.log),
  devcheck rc 0 (ci-logs/C108-H41c-devcheck.log); all rw31f lib tests once, env unset: 101 passed, k=1 (overshoot 4 ms;
  ci-logs/C108-H41c-fixed.log, host load in the log).
- Repeat (hk41-repeat.sh spec hk41c_pair: the new test and T8 together, --nocapture, env unset; ci-logs/C108-H41c-repeat/, .load):
  300 runs, 300 pass ("2 passed" in each), 0 fail, 0 hang. k=1 in all 300 (worst overshoot 24 ms). T8 median 40.1-50.1 ms, 40th fire
  2.041-2.310 s; new test wakes = returns in all 300 (50-326). Loads: macOS host 16.07 at start, 26.68 at end (other tracks); container
  VM 3.57 at start, 4.13 at end.

## Part d (C108-H41d, OWNER ruling A, test-only)
Branch C100-H38, base f7f1c4f0 (+ C108-R2 logs 4b7c47e0), fix commits 58fcd89a (+ 28a9307b, HK-43 only). ev_loop.rs untouched (no production
line changed). Changed: rw31f_ev_loop_unit.rs (`ev_loop_waker_coalesces_cross_thread_activations` body and doc comment), rw31f_thread_cases.rs
header (:5-6: "T6-T9 and T11 changed once by ... part b" was stale, T11 got only a comment in part b; now "T6-T9 changed once ...; T11 got only
a comment there"). Runners: hk41d-mutations.sh (new), hk41-repeat.sh (+ spec hk41d_alone).

### The coalesce test: three forms
| | old (ea461e09) | interim (3602a1ae .. f7f1c4f0) | new (58fcd89a) |
|---|---|---|---|
| burst | one burst of 100 `activate()` from the test thread while the loop is polling | up to 5 such bursts, each started once the loop polls | one burst of 100 `activate()` while the loop thread is held inside the test's own callback (it reports entry on a channel and blocks on a second channel until the burst is done) |
| wake bound | `1..100` (fewer wakes than activations) | `1..=100` per round, and `< 100` in at least one of the 5 rounds | exactly 0 wakes during the burst and 0 until all 100 ran (`assert_eq!((burst, wakes), (0, 0))`, :389-393) |
| all ran | `ran == 100` within 5 s x k | `ran == 100 x round` within 5 s x k | `ran == 100` within 5 s x k, after the release (:383-387) |
| why wrong | correct code may wake on every activation: under load the loop can return from its poll, run the activation and be polling again before the producer's next `activate()`; then each activation finds `polling && !wake_pending` and wakes (100 wakes is correct). Failures: HK-38 2/100, 1/300 | the same assumption, only made less likely: 5 rounds in a row of "loop back in the poll between activations" still happens on correct code. C108-R2 group repeat on f7f1c4f0: 1 of 300 runs failed, run w1-i72, rw31f_ev_loop_unit.rs:376 "wakes never coalesced: [100, 100, 100, 100, 100]", k=1 (ci-logs/C108-R2-group/table.md) | - |

The bound 0 and why it cannot fail on correct code (ev_loop.rs on this head):
- both producers wake only through `LoopSched::wake_needed` (`push_activation` :896-908, `activate` :911-932), which returns true only when
  `polling && !wake_pending` (:116);
- the post-poll section clears `polling` (and `wake_pending`) under `state` (:648-650) before any callback of that pass runs; `polling` is set
  again only in the pre-poll section of the next poll, and only when that poll sleeps (`sleeps = timeout != ZERO`, :624-626);
- while the loop thread is inside the holding callback it cannot reach that pre-poll section, so every one of the 100 `activate()` finds
  `polling == false`: no wake. After the release the active queue is not empty, so the next pre-poll section (if the pass did not already
  run them in `run_active(None)`) chooses a zero timeout (`busy`, :611-616) and does not set `polling`: no wake until all 100 ran. No other
  producer (timer, fd, removal) exists in this test, so the count stays at w0. `w0` is read after the callback reported entry, so the
  holding event's own (possible) wake is not counted. The test also asserts `!test_hooks::polling` once the callback was entered.
Mutant "wake on every activation" (both producers `{ let _ = st.sched.wake_needed(true, None); true }`): killed 20 of 20, every run
`left: (100, 100)` (ci-logs/C108-H41d-mutations/summary.txt, cell WAKEALL; control 20 of 20 pass). The ruled mutant (`wake_needed(..) ||
st.sched.polling`) is not this test's: `polling` is false during the hold; it stays with `ev_loop_wakes_at_most_one_per_poll_return`.

### Kill of the ruled mutant by `ev_loop_wakes_at_most_one_per_poll_return`: high probability, not deterministic
Part c's "20 of 20 killed" holds with high probability by construction, not deterministically: the mutant extra-wakes only when two
activations of a round reach a producer while the loop is still inside the blocking poll after the round's first wake (the loop has
not yet run its post-poll section). Each round makes 20 activations back to back, microseconds apart, against an epoll return plus a lock
round trip; the test survives only if that window is missed in all 50 rounds.

### Stated limit (T8)
T8's kill of the drift mutant N-T8 (part c, 160 of 160 at container load 2-3, all by the 60 ms median) is shown at low load. Under heavy
load the mutant can survive (late passes stretch the unmutated intervals too and blur the 40 ms vs 80 ms separation) while correct code
still passes (the median bound is the discriminator, the 40th fire only a 4 s x k cap). Gates therefore run below host load 20.

### Evidence
- First run on 58fcd89a: the six changed tests ok (ci-logs/C108-H41d-first.log).
- Repeat, hk41-repeat.sh spec hk41d_alone (`--exact`, 300 runs, per-run timeout 120 s; ci-logs/C108-H41d-repeat41/): 300 pass, 0 fail, 0 hang.
  Container VM load 5.01 -> 3.13; macOS host 7.95 at launch (ci-logs/C108-H41d-repeat.load), 5.27 at end.
- fmt rc 0, clippy `-p libtransmission --lib --tests -- -D warnings` rc 0, devcheck rc 0 (ci-logs/C108-H41d-{fmt,clippy,devcheck}.log), all
  rw31f lib tests once on 28a9307b, env unset: 101 passed, k=1 (ci-logs/C108-H41d-fixed.log; host load 41-49 then, from other work).
- `git diff f7f1c4f0 HEAD -- crates`: hunks in ci-logs/C108-H41d-diff-crates.log, only in the tests named here and in HK-42/HK-43 notes.
