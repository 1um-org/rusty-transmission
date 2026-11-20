# HK-22 review 1 (R-22, COORD 74 track B), commit a75b1fc5 on B74-A (parent 1bf2830a, HK-19, out of scope)

Read-only. Inputs: `git show a75b1fc5`, docs/audit/batches/B74/HK-22-fixer-note.md, target/sched/b74/HK-22-diagnosis.md,
DECISIONS.md D-19000, docs/audit/batches/V66/VERIFY.md "Flakes", ci-logs/asan-B74-A2-{before,after,afterbad,forced}-*.log, plain-B74-A2-1.log.

## Verdict: REJECT (one Medium finding: two scaled values are fixed sleeps, not deadlines)

## Checks
1. Scaled values (each changed line):
   - peer_msgs_test.rs:70, 116, 303, 318, 338 `recv_timeout(10 s)`: deadlines (give-up time for a session-thread step). OK.
   - peer_msgs_test.rs:75 read-loop end time: deadline. The loop exits only on the deadline or on a complete message, so the scaled value is a maximum. OK.
   - peer_msgs_test.rs:305 `sleep(900 ms)` and :319 `sleep(500 ms)`: NOT deadlines. They are unconditional sleeps: the scaled value is always spent in full and it sets the window in which the peer's output is collected. Tests then assert the exact bytes in that window (`EXPECT_EQ!(expected, o.out)` at :540, 549, 561, 574, 690, 719, 753, 787, 825, 828, 894, 927). See finding 1.
   - test_fixtures.rs:174 `waitFor` deadline (and `waitFor__2` through it, :206): deadline. I checked all 41 `waitFor`/`waitFor__2` callers. Three uses ignore the return value: lpd_test.rs:279, 343, 420. They wait for the first `found_` entry, and their 0-count expectation (:420) relies on `announce_after = now + 60`, so a wait of up to 5 s (scale 5) does not change the result. handshake_test.rs:1323 uses the predicate `elapsed >= 200 ms`, so the 200 ms quiet window is unchanged. OK.
   - test_fixtures.rs:764, 1009 verify `wait_for(20 s * scale)`: these are deadlines, because the condition variable returns when verify finishes. OK. (Message text: finding 3.)
2. Scale 1 gives the old values exactly (`d * 1`, `m * 1`, `seconds(20 * 1)`). Parsing: invalid input, 0 or a negative value gives 1; 999 gives 20; whitespace is trimmed; the value is read once (OnceLock). Overflow is not reachable (max 10 s x 20). No production code changed: `mod tests` is `#[cfg(test)]` (lib.rs:541-543), and test_fixtures.rs is under it. scripts/asan.sh is the harness. OK.
3. Leaving waitFor__3 unscaled is correct. `TimerTest::sleepMsec` is `EXPECT_FALSE!(waitFor__3(.., || false, msec))`, an exact sleep, and the count assertions follow it. dht_test.rs:120-122 uses waitFor__3 the same way, with `MockTimerInterval` multiples. The afterbad log shows the failures that scaling it causes (timer_test.rs:599, 608, 649, 658). Side effect: timer_test's own 5000 ms pump deadlines and announcer_udp_test's one call stay unscaled. This is acceptable because the V66 timer failure came at 0.91 s and was not a deadline expiry.
4. quark_test x3 (asan.sh:129). The absolute value is 1500 s at the default ASAN_TEST_TIMEOUT=500 (asan.sh:145), against 10-146 s observed in the B74 runs (25-35 s quiet). V66 exceeded 500 s under heavier load. A real hang is still killed and reported as rc 124 timeout. The only cost is up to 1000 s more wall time when it hangs. This is justified, since the test is CPU-bound and has no internal deadline. The multiplier is relative, so `-e ASAN_TEST_TIMEOUT=1500` (the diagnosis's suggestion) would give 4500 s. Finding 4.
5. D-697 table vs diff: complete. It lists all 8 peer_msgs_test lines, the waitFor deadline line, the 2 verify waits and asan.sh, and the diff has no other changed existing line. The added lines (helper and the `hk22_deadline_scale_parse` test) are additions. Two gaps: the reason given for :305/:319 ("wait for progress") hides that they are unconditional sleeps (finding 1), and the table does not say that the central change reaches all 41 waitFor/waitFor__2 call sites (finding 5).
6. Evidence:
   - The forced run (d/1000) puts the helper on the failing path: peer_msgs rc 134, as the diagnosis predicted (tx.send().unwrap() panics in an extern "C" callback), and handshake fails 15 tests.
   - After: 10/10 at 1-min load 26-139, and plain at scale 1 is 0 failed.
   - None of the 5 V66 failures reproduced naturally in the 3 before-rounds. The unit's claim is therefore only partly met: peer_msgs and handshake are proven only by the forced run, and quark by arithmetic. timer_test (diagnosed as a timing assertion, unchanged) and pkg:difftest rc=101 (cause unknown, unchanged) are not fixed and have no home.
   - The after-rounds ran 5 of about 146 groups. The other lib modules that the central waitFor change reaches, and that asan.sh now runs at scale 5 (lpd_test, session_test, torrent_magnet_test, ...), were not run under ASan with the change. The batch's full ASan gate must cover them.

## Findings
1. **Medium**, crates/libtransmission/src/tests/peer_msgs_test.rs:305 and :319: two fixed sleeps are scaled as if they were deadlines.
   - What goes wrong: every run pays the full scaled time. In the logs, peer_msgs_test went from 39.2-40.3 s (before) to a constant 193.8-194.5 s in all 10 after-rounds, about +155 s of pure sleep per ASan run.
   - It also makes the advertised 1..20 range unsafe: about 39 s of sleep x 20 is about 775 s, above the 500 s per-process ASAN_TEST_TIMEOUT. From about scale 13 up, peer_msgs_test would itself time out (rc 124).
   - The scaled sleep also stretches the observation window that the exact-output asserts measure. This does not weaken them (a longer window can only add bytes and fail), but it is a timing the tests depend on, not a maximum wait. That contradicts the fixer note ("Applied only to max-wait deadlines").
   - Fix: replace each sleep with a condition wait under a scaled deadline. For :305, poll on the session thread until the peer io has consumed the fed bytes (read buffer empty and the socket drained) or until a probe sees the expected state. For :319, poll until the io's outbuf is empty. Keep the old fixed values as the minimum settle if the exact-output tests need them. If a condition wait is not feasible, keep the sleeps unscaled and record why. In either case, cap or document the scale range so that it cannot exceed ASAN_TEST_TIMEOUT.
2. **Low**, the unit's claim is only partly met.
   - What is missing: no natural before-failure was seen. timer_test (a timing assertion) and pkg:difftest rc=101 are left open without a unit.
   - Fix: the COORD files homes for both. One option is the diagnosis's step of keeping `$out/test-pkg_difftest.txt` under load. Record HK-22 as "deadline class fixed, proven by forced run" rather than "flakes fixed".
3. **Low**, test_fixtures.rs:764-765 and :1009: the message "verify did not finish in 20 s" is wrong when the scale is not 1.
   - Fix: put the actual value in the message, e.g. `format!("verify did not finish in {} s", 20 * scale)`, or say "in 20 s x TR_TEST_DEADLINE_SCALE".
4. **Low**, scripts/asan.sh:129: the multiplier compounds with an already raised `ASAN_TEST_TIMEOUT` (1500 gives 4500 s).
   - Fix: use `tmo=$(( ASAN_TEST_TIMEOUT*3 < 1500 ? ASAN_TEST_TIMEOUT*3 : 1500 ))`, or a fixed `ASAN_QUARK_TIMEOUT` defaulting to 1500.
5. **Info**, fixer note section 3 (D-697 table): it lacks a row saying that the central waitFor change affects 41 call sites in handshake, lpd, session, torrent_magnet and the other test files. I reviewed them and found no expected value or count changed.
6. **Info** (outside the unit's scope, worth a home), peer_msgs_test.rs:67/:300/:332: the session-thread `tx.send(()).unwrap()` turns any test-side timeout into a process abort (rc 134). The forced log confirms it, and the abort hides the other test results.
   - Fix: use `let _ = tx.send(())`, so that a timeout becomes a clean EXPECT failure.
