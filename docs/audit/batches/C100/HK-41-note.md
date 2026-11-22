# HK-41: rw31f timing tests under load (C104-H41a, test-only)

OWNER ruling HK-41, part a (test side only), two items: A the coalesce unit test, B the calibrated k of the rw31f
harness. Part b: pending. Fix commit 3602a1ae on branch C100-H38 (base ea461e09).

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

## Part b
Pending.
