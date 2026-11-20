# HK-22 fixer note (B74-A2, D-19000): ASan timeouts under load

Base: 1bf2830a (HK-19) on b6458e0c. Heavy slot heavyB5. No production code.

## 1. What fails (before)
Three rounds, ASan groups `tests::peer_msgs_test tests::handshake_test tests::timer_test tests::quark_test others` (others = pkg:difftest and all other packages), ASAN_JOBS=5, own load container B74-A2-load (N busy `yes` processes, N=24/40/60). Logs: `ci-logs/asan-B74-A2-before-round{1,2,3}.log|.uptime` and per-group `asan-B74-A2-before-<group>-<n>.log`.

| Round | 1-min load start -> end | Result |
|---|---|---|
| 1 | 15.55 -> 95.34 | all pass (peer_msgs 39.5 s, quark 145.8 s) |
| 2 | 95.94 -> 80.82 | all pass (peer_msgs 39.2 s, quark 24.9 s) |
| 3 | 35.41 -> 57.12 | all pass (peer_msgs 40.3 s, quark 24.3 s) |

No natural failure in 3 rounds (the V66 failures came at load 40+ in a full 146-group run). The flake did not reproduce; the fix is therefore proven by a forced run (section 3), not by a natural before-failure.
Observed: quark_test took 145.8 s at load 95 (6x the 24 s of a quieter round), so 500 s is reachable under heavier load: harness-timeout class, as diagnosed. pkg:difftest passed 3/3 (the V66 rc=101 stays unexplained; no tools/difftest change made).

## 2. Cause classes and design
| Failure | Class | Fix |
|---|---|---|
| peer_msgs_test (rc 134/1) | wait-for deadline (`recv_timeout` 10 s, read loop 10 s) too short under ASan+load. Forced run confirms rc 134: after `recv_timeout(..).expect` panics the receiver drops and the session thread's `tx.send(()).unwrap()` (peer_msgs_test.rs:332) panics inside an extern "C" callback = "non-unwinding panic, aborting" (`ci-logs/asan-B74-A2-forced-tests__peer_msgs_test-1.log`) | `test_deadline(..)` on the 6 recv deadlines/read loop and the 2 event-loop sleeps |
| handshake_test (rc 1) | `waitFor__2(.., MaxWaitMsec=5000)` give-up deadline (forced run: handshake_test.rs:997 and 14 other asserts fail when the deadline is shrunk) | central: `waitFor` (and `waitFor__2` through it) scale the deadline |
| timer_test (rc 1) | NOT a deadline. It is a timing assertion or pure sleep: `sleepMsec` is `EXPECT_FALSE(waitFor__3(.., \|\| false, msec))`, an exact sleep, with `EXPECT_EQ(0, n_calls)` checked after it. My first attempt scaled `waitFor__3`, which made `sleepMsec` 5x longer and TimerTest_repeatingStop and destroyedTimersStop failed (`ci-logs/asan-B74-A2-afterbad-tests__timer_test-1.log`: timer_test.rs:599, 608, 649, 658 `0 vs 2`). Therefore `waitFor__3` is deliberately NOT scaled (dht_test.rs:122 also uses it as a sleep) and timer_test.rs is untouched. Its V66 flake (0.91 s in, count assertion) is a timing assertion: left for the COORD, not changed | none |
| quark_test (rc 124) | harness per-process timeout (CPU-bound, no test deadline) | asan.sh: this group gets 3x `ASAN_TEST_TIMEOUT` |
| pkg:difftest (rc 101) | not reproduced, cause unknown | none |

Design: `test_deadline_scale()` reads env `TR_TEST_DEADLINE_SCALE` once (integer, clamped 1..=20, default 1, garbage = 1); `test_deadline(Duration)` and `test_deadline_ms(milliseconds)` multiply. `scripts/asan.sh` exports `TR_TEST_DEADLINE_SCALE` default 5 (plain cargo runs: 1 = old values exactly). Applied only to max-wait deadlines. Not scaled: timer Interval/sleepMsec, waitFor__3, handshake.rs 200 ms quiet window (its waitFor__2 predicate is `elapsed >= 200 ms`, so the scaled give-up deadline does not change the 200 ms), counts, bytes, expectations. New test `hk22_deadline_scale_parse` (test_fixtures.rs) covers the parser.

## 3. D-697 changed-line table (existing lines; no test removed or loosened, a longer wait cannot make a wrong value pass)
| File:line | Old | New | Reason |
|---|---|---|---|
| test_fixtures.rs `waitFor` (deadline line) | `let deadline = steady_clock::now() + msec;` | `... + test_deadline_ms(msec); // HK-22` | scaled give-up deadline (also reaches waitFor__2) |
| test_fixtures.rs verify wait (~:750) | `seconds(20)` | `seconds(20 * i64::from(test_deadline_scale()))` | max wait for verify |
| test_fixtures.rs verify wait (~:995) | `seconds(20)` | same | max wait for verify |
| peer_msgs_test.rs:70, 116, 303, 318, 338 | `recv_timeout(Duration::from_secs(10))` | `recv_timeout(test_deadline(Duration::from_secs(10)))` | max wait for session-thread step |
| peer_msgs_test.rs:75 | `Instant::now() + from_secs(10)` | `+ test_deadline(from_secs(10))` | socket read loop max |
| peer_msgs_test.rs:305 | `sleep(from_millis(900))` | `sleep(test_deadline(from_millis(900)))` | lets the event loop read the wire before the probe (wait for progress, the probe still asserts real state) |
| peer_msgs_test.rs:319 | `sleep(from_millis(500))` | `sleep(test_deadline(from_millis(500)))` | flush before drop |
| scripts/asan.sh | none | export TR_TEST_DEADLINE_SCALE default 5; quark_test group timeout x3 | harness |

## 4. After (10 rounds, tag after)
Same 5 groups, ASAN_JOBS=5, own load container (N=40), verdict rc=0 in 10 of 10 (`ci-logs/asan-B74-A2-after-round{1..10}.log`, uptime in the `.uptime` files). 1-min load at start/end per round: 26.75/52.40, 57.81/28.70, 34.23/115.71, 113.82/95.06, 87.12/139.18, 126.58/64.09, 64.26/104.78, 114.08/51.00, 45.28/41.75, 42.25/36.70. Every round: peer_msgs_test 35 passed, handshake_test 17 passed, timer_test 12 passed (2 ignored), quark_test 10 passed, test_fixtures 1 passed, pkg:difftest ok; zero test-failed/timeout/ASAN-ERROR/UNALLOWED lines. (LEAK-EXIT+LEAK(harness) rc=1 is the existing accepted harness-leak verdict.)
Forced proof the helper is on the failing path (temporary, not committed: `test_deadline*` returned `d / 1000`): peer_msgs_test rc=134 and handshake_test 15 failed (`ci-logs/asan-B74-A2-forced-*`).
Plain run: see section 5.

## 5. Plain (non-ASan) runs, scale 1 (env unset)
`cargo test -p libtransmission --lib <module>::` in the dev container, load 16.44 -> 5.57 (`ci-logs/plain-B74-A2-1.log`): peer_msgs_test 35 passed, handshake_test 17, timer_test 12 (2 ignored), quark_test 10, test_fixtures 1; 0 failed.
Open for the COORD: timer_test's flake is a timing assertion (see section 2), not changed; pkg:difftest rc=101 not reproduced (3 before + 10 after rounds clean). Note a pending unrelated item: other cells' gates pass `-e ASAN_TEST_TIMEOUT=500`; quark_test still gets 1500 s through the per-group multiplier.

## Rework 1 (B74-A3, after review R-22 REJECT)
| Finding | Change | Evidence |
|---|---|---|
| 1 medium: peer_msgs_test.rs:305 and :319 are unconditional sleeps, not deadlines (test 40 s -> 194 s) | Restored both lines exactly (`sleep(Duration::from_millis(900))`, `sleep(Duration::from_millis(500))`). They are not the V66 failing path (that is the `recv_timeout` deadlines, which stay scaled). The scaled `recv_timeout` lines (70, 116, 303, 318, 338) and the read loop (75) are unchanged. | ASan group tests::peer_msgs_test 10 of 10 ok (35 passed), run 38.97-39.29 s per round (was 193.8-194.5 s; old 39-40 s): `ci-logs/asan-B74-A3-r{1..10}.log|.uptime`. Plain `cargo test -p libtransmission --lib peer_msgs_test`: 35 passed (`ci-logs/plain-B74-A3-1.log`), hk22 parse test passes, clippy and fmt clean for the crate. |
| 2 low: verify message says "20 s" | both messages now `"verify did not finish in {} s", 20 * test_deadline_scale()` (test_fixtures.rs ~:764, ~:1009) | compiles under clippy; scale 1 prints 20 as before |
| 4 low: quark group timeout compounds | asan.sh: `tmo = min(3 * ASAN_TEST_TIMEOUT, 1500)` for tests::quark_test | scripts/asan.sh |
| 5 info: 41 callers | The central `waitFor` change reaches all 41 `waitFor`/`waitFor__2` callers (handshake, lpd, session, torrent_magnet and others). The review found no expected value or count changed; three callers ignore the return value (lpd_test.rs:279, 343, 420) and wait at most scale x longer for the first entry. | review R-22 check 1 |
| 6 info: session-thread `tx.send(()).unwrap()` (peer_msgs_test.rs:67, 300, 332) turns a test-side timeout into a process abort (rc 134) | no change (info only, outside the unit) | forced log `asan-B74-A2-forced-tests__peer_msgs_test-1.log` |

D-697 table delta: rows for peer_msgs_test.rs:305 and :319 now read old = new (restored; net no change vs the pre-HK-22 lines); the two verify messages (test_fixtures.rs) and the asan.sh quark timeout line are new rows above. 
Load (1-min, start->end per round, shared machine; I started a 12-process load container for rounds 1-3, which pushed it to 62-104 above the ~30 limit, so I removed it by name and rounds 4-10 ran on the machine's own load): r1 62.7->84.2, r2 84.2->104.6, r3 104.6->96.4, r4 49.1->33.2, r5 33.2->43.6, r6 43.6->30.2, r7 30.2->29.8, r8 29.8->25.5, r9 25.5->21.0, r10 21.0->16.9. All at or above 15 during the runs.
