# HK-38: K4 share-one-heap test assumed same delay => same EVLOOP_ONCE batch (C104-H38, test-only)

Test: `tests::rw31f_golden::ev_loop_unit::bridge::ev_loop_ev_timer_and_event_timer_share_one_heap`
(crates/libtransmission/src/tests/rw31f_ev_loop_unit.rs:1265-1298 on 15212a09). Found: one failure in a loaded
container, panic at :1288 "EvTimer armed first: true", passed on re-run.

## Cause
- Each arm path reads its own `Instant::now()`: the EvTimer path timer_ev.rs:212 (`bridge.arm`) -> ev_loop.rs:1075
  (`arm_timer`), the evcompat path ev_loop.rs:963 (`event_add` timeout). Same delay, two different deadlines.
- The heap key `(deadline, seq)` never swaps their order (the later-armed one has the later deadline and seq).
- `fire` (ev_loop.rs:840-853) takes only entries due by post-poll `now + 1 ms`. A preemption of more than about 1 ms
  between the two arm calls puts the second timer in a later pass; `EVLOOP_ONCE` exits after one pass, so the log
  is `["EvTimer"]`, not `["EvTimer", "event"]`.
- Only (deadline, seq) order is promised, not "same delay => same batch". Production code is not wrong; the test is.
- About 90% by analysis, confirmed by the deterministic reproduction below.

## Reproduction (scratch edit, reverted)
`std::thread::sleep(Duration::from_millis(5))` between `t.start_single_shot(...)` and `add_tv(...)` in the
`ev_timer_first` branch; `scripts/dev.sh cargo test -p libtransmission --lib -- --exact <test>`:
rc 101, panic at rw31f_ev_loop_unit.rs:1289 (= :1288 shifted by the one scratch line), `EvTimer armed first: true`,
`left: ["EvTimer"]`, `right: ["EvTimer", "event"]`. Log: ci-logs/C104-H38-repro.log (+ .rc). Reverted; `git diff` empty.

## Fix (commit 04bd5202, test-only, 2 lines added, this test only)
After both arm calls (one line after the if/else, so it covers both branches) and before `run(base, EVLOOP_ONCE)`:
`std::thread::sleep(Duration::from_millis(20 + 10))` (delay 20 ms + 10) with a one-line HK-38 comment. Both branches
and the order assertion are unchanged. No existing line changed.

## Mutation
K4heap (S1-native.md mutation table; texts of ci-logs/C100-S1b-mutations.py: EvTimer entries in a second heap fired
after the first), applied alone on the fixed test: rc 101, `left: ["event", "EvTimer"]`, `right: ["EvTimer", "event"]`,
killed. Log: ci-logs/C104-H38-mutation.log (+ .rc). Reverted; diff only the fix.

## Repeat (docs/audit/batches/C100/hk38-repeat.sh = hang-loop.sh at 16e0f9d4 with HK-38 SPECS)
Fixed head, host load 16.42 at start, 49.26 at end:
- hk38_alone (`--exact`): 200 runs, 200 pass, 0 fail, 0 hang.
- hk38_module (`rw31f_golden::ev_loop_unit`, 35 tests, parallel threads): 100 runs, 98 pass, 2 fail (runs 50, 62),
  0 hang. Both failures are another test, `ev_loop_waker_coalesces_cross_thread_activations` (:359, "wakes coalesce:
  100 for 100 activations"); the HK-38 test was `ok` in both. HK-38 test: 0 failures in 300.
- Logs: ci-logs/C104-H38-repeat.log (+ .rc, .load), ci-logs/C104-H38-repeat/.

## Natural rate on unfixed 15212a09
hk38_module 300 runs (host load 26.72 at start, 28.30 at end; above 20, no permitted wait): 298 pass, 2 fail, 0 hang.
HK-38 test: 0 failures in 300 (ok in both failing runs). The 2 failures are other tests:
run 117 `ev_loop_waker_coalesces_cross_thread_activations` (:359, 100 wakes for 100 activations), run 191
`ev_loop_socket_wake_does_not_fire_timer_early` (:904, "the socket callback ran": writer thread sleeps 25 ms against
a 50 ms timer that exits the loop). Logs: ci-logs/C104-H38-natural.log (+ .rc, .load), ci-logs/C104-H38-natural/.
These two are new findings for the COORD/OWNER (not fixed here).

## Group repeat (C104-R2)
Head b9e0b162, whole rw31f group per run (libtransmission lib filter `rw31f`, 100 tests, + daemon lib filter `rw31f`,
3 tests), 300 group runs = 4 parallel workers x 75 in ONE container (swc-c104-r2), script
docs/audit/batches/C100/group-repeat.sh. 51 runs with at least one failure, 0 hangs, every run a non-zero passed count.
Loads: macOS host 28.03 at start (above 20; waited about 8 min on the build, no permitted wait tool), 38.97 at end;
inside the container VM 14.50 at start, 10.30 at end; disk 26 GiB free at start (during run), 38 GiB at end.
| test | failures/runs | panic line(s) |
|---|---|---|
| tr_dht ... rw31f_s4d_get_nodes_from_name_failure_adds_nothing_and_warns | 43/300 | tr_dht.rs:1513:9 queue lacks the expected message, queue `[]` |
| rw31f_golden::thread_cases::t8_repeating_timer_does_not_drift | 3/300 | rw31f_thread_cases.rs:323:9 20th fire after 1.16-1.20 s |
| rw31f_golden::loop_cases::l12_socket_wake_does_not_fire_a_timer_early | 3/300 | rw31f_loop_cases.rs:617:45 "the socket was not served" |
| rw31f_migrated::regress::test_loopexit_multiple | 2/300 | rw31f_migrated.rs:82:9 322 ms vs 200 +- 50 (fail-w4-i41.log:109); 264 ms vs 200 +- 50 (fail-w1-i50.log:109) |
| rw31f_golden::thread_cases::t9_queue_from_another_thread_wakes_the_idle_loop | 2/300 | rw31f_thread_cases.rs:349:13 round 5 ran after 138 ms; round 143 after 53 ms |
| rw31f_migrated::regress::test_loopexit | 1/300 | rw31f_migrated.rs:82:9 356 ms vs 300 +- 50 (fail-w4-i41.log:114) |
(2026-11-22, HK-41: the two test_loopexit rows corrected; the first version gave 356 ms to test_loopexit_multiple and
264 ms to test_loopexit. Counts unchanged. See HK-41-note.md.)
All other tests: 0 failures. The HK-38 test (ev_loop_ev_timer_and_event_timer_share_one_heap) did not fail. Logs:
ci-logs/C104-R2-group/ (runs.log, summary.txt, fail-*.log), ci-logs/C104-R2-group.load.
