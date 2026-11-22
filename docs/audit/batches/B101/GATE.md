# B101 gate (COORD 101, track B; RS-05 + RW-19c S0-S3 + BUG-96)

Gated head: **ea48bceb** on branch B101 (base port fc1681f2). Runner 101-GA in target/wt/B101-gate (branch B101g). Load lines: ci-logs/B101g-load.txt.

| Gate | Result | Log | Base | Load start/end |
|---|---|---|---|---|
| fmt (ci.sh step [a]) | FAIL: 22 diff hunks, all in crates/libtransmission/src/tests/rw19c_regress.rs (no other file) | ci-logs/ci-B101g.log | A98g (fmt clean) | 6.11 / 6.11 |
| G0 `scripts/ci.sh` | rc 1 at step [a]; "CI PASSED" not present (0 matches). Steps b-h did not run (ci-inner.sh stops at the first failing step). No G0 counts, no test-names | ci-logs/ci-B101g.log, ci-B101g.rc | A98g-r2 2252/0/12 | 6.11 / 6.11 |
| count-unsafe | 1970 = production 1145 + tests 825 (path split: `/tests/` = tests); matches expectation; vs A98g 1160/788 (1948): production -15, tests +37. Script rc 0 (no missing SAFETY); SAFETY=2029 | ci-logs/count-unsafe-B101g.log | A98g | - |
| devcheck (host python, same script as step [g]) | rc 1, 9 findings, all `c-anchor`; step [g] itself did not run in the container, so not confirmed there | ci-logs/devcheck-B101g.log | - | - |
| Full ASan | NOT RUN (stopped on the fmt failure; head will change with the fmt fix) | - | asan-A98g-full.log | - |

## Findings
- F1: rustfmt fails on rw19c_regress.rs (22 hunks, e.g. line 41, 590). Fix is `cargo fmt` on that one file (formatting only); then re-gate on the new head. G0 and ASan were not run on ea48bceb.
- F2: devcheck on the host reports 9 c-anchor findings (see log); needs a look by the COORD, may be a host-vs-container difference or real.
- Runner slip: one shell `for` loop typed to compute the unsafe split (read-only awk over two logs, no effect on the tree).
