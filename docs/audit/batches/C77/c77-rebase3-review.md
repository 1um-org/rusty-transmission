# C77 rebase round 3 review (opus REVIEWER, read-only)

Scope: C61 c4dbded8 (on port 781c5593) rebased onto port 85de65ce -> 784267a4; test change 8eb6f6d2 (D-8306); record 7acf84e0 (docs/audit/batches/C77/rebase3.md, ci-logs/C77-rebase3-testnames.txt).

**Verdict: ACCEPT.** No required fixes. Two optional nits at the end.

## 1. Range-diff and DECISIONS.md: PASS
- `git range-diff 781c5593..c4dbded8 85de65ce..784267a4`: 57 -> 57, same order, 55 `=` (patch identical). 2 `!`: 10 (RW-31a/b records) and 15 (RW-25 records). Only the DECISIONS.md context lines changed, because port's new rows (D-19012..D-19014) now sit next to them. The rows C61 adds (D-6710, D-6720, D-6730) are unchanged.
- DECISIONS.md: 0 conflict markers on 784267a4, 8eb6f6d2 and 7acf84e0. D-numbers: port 754, c4dbded8 746, their union 761, rebased 761. Unique = total, so there is no duplicate. The union matches the rebased set exactly. Every line of port's file and of c4dbded8's file is present verbatim on 784267a4 and on 7acf84e0 (Python set check). 784267a4..7acf84e0 only adds D-8306.

## 2. Files changed on both sides: PASS
- Checked myself: `git diff --name-only 781c5593 85de65ce` (549 files) vs `781c5593 c4dbded8` (903 files). The only file in both lists is DECISIONS.md.
- Tree check: every file port changed equals port on 784267a4 (empty diff). Every file C61 changed equals c4dbded8 on 784267a4 (empty diff). No other file differs from port.
- bug15a_regress.rs and test_fixtures.rs (also peer_msgs_test.rs) are changed only by B74 and equal port, so B74's lines are present (ready channel, HK-22 helper). C61's bug15a lines predate 781c5593, so they are in the base. timer_test.rs and session_modes.rs are changed only by C61 and equal c4dbded8. Cargo.lock and vendor: changed only by C61 and equal c4dbded8.

## 3. No test lost: PASS (my own scanners, not the record's)
- Scanner A: `#[..test]` attribute followed by `fn` in every tracked `.rs` file (vendor, target and the asan fixture copy excluded), path::name. Counts: port 1801, c4dbded8 1808, 8eb6f6d2 1809. The union of port and c4dbded8 minus 8eb6f6d2 leaves one path: `daemon.rs::sigfd_is_closed_once`. It exists as `daemon_posix.rs::sigfd_is_closed_once` on both c4dbded8 and 8eb6f6d2 (RW-25 move, already accepted). By bare name: 0 missing.
- Scanner B: `TEST!/TEST_F!/TEST_P!(suite, name` across lines, comments stripped. Counts: port 796, c4dbded8 813, 8eb6f6d2 813. The union minus rebased is empty.
- Both agree with the record (missing=0; sigfd path move).

## 4. Commit 8eb6f6d2: PASS
- It touches only timer_test.rs (+14/-8), c61-test-changes.md row 11 and D-8306.
- Order assertions: no EXPECT_EQ line is in the diff. All of them are byte-identical context lines.
- Interleave: 300k/750k (ratio 2.5); wait 5000k; quiet sleep 120k. The wait has to scale: at k=5 the 4 repeats need 6000 ms, which is more than an unscaled 5000.
- SetFromInsideCallback: 200k/500k (500/200 = 2.5); wait 5000k; sleep 150k. `k` is an i64 copied into the move closure.
- Tolerated lateness becomes 300k ms. The meaning is unchanged; the test only becomes more tolerant at k>1.
- Scale 1: `test_deadline_scale()` returns 1 when the variable is unset, empty, garbage or 0 (clamp 1..20, OnceLock). At k=1 every value is the old literal, so there is no added risk.
- The log on 7acf84e0 shows the runs passing at the default scale (66/0/2) and at TR_TEST_DEADLINE_SCALE=2 (27/0/2).
- ArmedInCallbackUsesCurrentTime is left unscaled, and the reason holds. I checked it against `fire()` and `arm()` in timer_ev.rs:
  - The repeat re-arm is `deadline+every`, or `now+every` if the timer fell behind. b is armed from `Instant::now()` after a sleep of at least 80 ms, so b >= now_f + 120.
  - So b's deadline is always later than a2's. Both are armed inside the round (seq > batch_end), so in the next round they fire in deadline order.
  - Lateness only pushes b further out. Its 5000 ms wait and 150 ms quiet sleep are not timing tolerances: nothing is armed after a stops.
- Row 11 lists every changed line: the 2 `let k` lines, 2 two-line comments and the 8 `* k` value lines. Line ranges 773-798 and 827-858 match the test bodies on 8eb6f6d2. It also states the reason and the unscaled test.

## Nits (optional, no fix required)
- The margin comment in rebase3.md, D-8306 and the timer_test.rs comment says "b >= 20 ms after a2". `fire()` treats a deadline within 1 ms as due, so a1 can run up to 1 ms early, and the worst case is 19 ms. The margin is still positive and structural.
- Rows 8 and 9 still say "the 5000 ms deadline ... unchanged". Row 11 supersedes them (append-only), which is acceptable. A forward pointer "(scaled by row 11)" would help readers.
