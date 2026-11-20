# C77: rebase of C61 onto port, round 3

- Base: `port` 85de65ce (D-19014: BUG-85 records only; HK-25), from `git rev-parse port` = 85de65cec66010e577d7653406644385e25d55f3. Previous base 781c5593; port moved by track B's B74 code (tests/test_fixtures.rs HK-22 deadline helper and TR_TEST_DEADLINE_SCALE, tests/peer_msgs_test.rs deadline lines, tests/bug15a_regress.rs test body, scripts/asan.sh, scripts/asan-leaks.py and its selftest fixtures, scripts/difftest-peer.sh, tools/difftest/run_driver.py, tools/swarm/scen_u8.py) plus records and OWNER rows.
- Check first: `target/wt/C61/upstream/.git` does not exist (D-19009).
- Prep: `ci-logs/asan-p4.log` restored; `ci-logs/unsafe-C77r2.log.u` committed (c4dbded8 "C77: unsafe r2 raw").
- Old head: C61 c4dbded8 (57 commits on 781c5593). Rebased code-and-record head: 784267a4 (57 commits, same order, none dropped or squashed). Goal-2 commit on top: 8eb6f6d2 (code head, 58 commits). Done in `target/wt/C61` only (`git rebase port`); `port` not touched.

## Conflicts (1 file, D-683: both sides' intent kept)

| File | Commit | Resolution |
|---|---|---|
| DECISIONS.md | 8178004c RW-31a, RW-31b: records | append conflict after D-8300/D-19008: port's D-19009, D-8200, D-8201, D-19010..D-19014 kept, C61's D-6710 and D-6720 appended after them; 3 marker lines removed, nothing else changed; `git diff port 784267a4 -- DECISIONS.md` removes 0 lines. |

## Silent merges (changed on both sides, no conflict)

None. The only file changed both by port since 781c5593 and by C61 is DECISIONS.md (above). C61 does not touch bug15a_regress.rs, test_fixtures.rs or peer_msgs_test.rs since 781c5593 (its bug15a call lines predate that base); all three equal `port` on the rebased head, so B74's changes survive. B74 did not change timer_test.rs; timer_test.rs on 784267a4 equals the old head c4dbded8.

Tree check: every file that differs between c4dbded8 and 784267a4 was changed by port since 781c5593; every file that differs between port and 784267a4 was changed by C61. Record files (DECISIONS, DEVIATIONS, UPSTREAM_BUGS, LEDGER, PLAN-units-rewrites): 0 conflict markers; duplicate non-blank lines equal port's (0, 1, 17, 0, 1, pre-existing); no duplicate D-number. devcheck `python3 -I tools/devcheck/devcheck.py .`: findings 0 (on 784267a4 and on 8eb6f6d2).

## Goal 2: RW31 timer tests scale with TR_TEST_DEADLINE_SCALE (8eb6f6d2, D-8306)

k = `i64::from(test_deadline_scale())` (HK-22 helper, test_fixtures.rs; 1 by default, scripts/asan.sh exports 5). Every timing value of the two tests is multiplied by the same k, so the ratios, the order and the tolerated lateness keep their relation; the order assertions (EXPECT_EQ lines) are byte-identical; k = 1 gives the old values.

| Test | Value | Old | New |
|---|---|---|---|
| RW31_repeatingAndSingleShotInterleave | repeat interval r | 300 ms | 300*k |
| | single shot s | 750 ms | 750*k (ratio 2.5 kept) |
| | wait for 4 repeats | 5000 ms | 5000*k (needed: 4*300*k = 1200*k would pass 5000 at k = 5) |
| | quiet sleep after stop | 120 ms | 120*k |
| RW31_timerSetFromInsideCallback | b's delay | 200 ms | 200*k |
| | a's repeat interval | 500 ms | 500*k (ratio 500/200 kept) |
| | wait for 3 entries | 5000 ms | 5000*k |
| | quiet sleep | 150 ms | 150*k |

The HK-22 helper note says deadlines only (not intervals); this is the deliberate exception D-19007 asked for, recorded in D-8306. Plain `k` multiplication is used, not `test_deadline_ms`, so the helper keeps its deadline-only meaning.

`RW31_timerArmedInCallbackUsesCurrentTime` is not scaled: its margin is structural, not a tolerance. a2 is due at T0 + 200 ms (or, if a1 ran more than 100 ms late, at fire's now + 100 ms); b is armed after the 80 ms sleep for 40 ms, so it is due at >= fire's now + 120 ms. b is always >= 20 ms after a2, and more lateness only moves b later; when both are overdue the bridge fires them in deadline order. Load cannot break the order, so scaling would buy nothing.

Rows: docs/audit/batches/P02/c61-test-changes.md row 11 (each changed line with its reason); DECISIONS.md D-8306.

## Test names

`ci-logs/C77-rebase3-testnames.txt` (source scan of `git show` of crates/ and tools/ `*.rs`, vendor excluded: `#[test]`/`#[tokio::test]` fn names, TEST!/TEST_F!/TEST_P! suite.name including multi-line macro calls):
`port=1420 old_c61=1444 rebased=1445 missing=0`. 1445 = port 1420 + C61's 25 additions (old_c61 1444 - old base 781c5593 1419); port's one addition since 781c5593 is `hk22_deadline_scale_parse` (test_fixtures.rs). 0 bare names missing vs port or vs old_c61; none on the rebased head that is on neither side. One path move, test present: `sigfd_is_closed_once` (daemon.rs -> daemon_posix.rs, RW-25). The scanner is a new one (round 2's script was not kept): on 781c5593/f562b498/8d83d8d0 it counts 1419/1436/1444 vs round 2's 1425/1442/1450; the 6 extra names of round 2 are doc-comment and macro-demo matches in shim/gtest.rs (5) and tests/shim_demo.rs (1), not tests.

## Cargo.lock and vendor

`git diff c4dbded8 8eb6f6d2 -- Cargo.lock vendor Cargo.toml '*/Cargo.toml'` is empty (Cargo.lock blob a9b366d7, vendor tree aa00e604 on both); port changed no Cargo or vendor file since 781c5593.

## Build, clippy, fmt, module tests (on 8eb6f6d2's tree)

- `scripts/dev.sh` (Linux container): `cargo build --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings` (ci-inner.sh line), `cargo fmt --all --check`: rc 0 (`ci-logs/C77-rebase3-build.log`, `.rc`).
- Module tests (`ci-logs/C77-rebase3-modtests.log`, rc 0):
  - `cargo test -p libtransmission --lib -- tests::timer_test tests::bug15a_regress tests::peer_msgs_test`: 66 passed, 0 failed, 2 ignored (TimerTest_DISABLED_*, ignored upstream); timer_test 27 + 2 ignored, bug15a_regress 4, peer_msgs_test 35.
  - `TR_TEST_DEADLINE_SCALE=2 cargo test -p libtransmission --lib -- tests::timer_test`: 27 passed, 0 failed, 2 ignored (both scaled RW31 tests ok).
  - `cargo test -p daemon`: 16 passed, 0 failed (5 + 2 + 7 + 2 over its binaries).
  - ci.sh not run (batch gate is the COORD's).
- `git log port..C61 -i --grep='co-authored-by' --format=%h`: empty.
- Build directory `target/wt/C61/target` kept for the COORD's gate on this worktree.
