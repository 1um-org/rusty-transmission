# A91 gate (COORD 102, track A; R3 bandwidth share + RS-02/RS-04)

Gated head: **3d05d338** on branch A91. Runner 102-G1 in target/wt/A91. Load lines: ci-logs/A91g-load.txt. Rows for runner 102-G2 (worktree A91-g2) are added below.

| Gate | Result | Log | Base | Load start/end |
|---|---|---|---|---|
| G0 `scripts/ci.sh` | rc 0 (read from .rc), `grep -c "CI PASSED"` = 1; 2269 passed / 0 failed / 12 ignored summed over all `test result:` lines (+17 vs A98g-r2 2252/0/12) | ci-logs/ci-A91g.log, .rc | ci-A98g-r2 2252/0/12 | 16.00 / 9.76 |
| test-names | base 2264, new 2281, missing 0; NOT-OK 3 unresolved: the 2 shim::strings::write_tests (documented b11_child class, as base) + tests::session_test::SessionTest_honorsSettings (its status line is separated from the name by the rpc_server.rs:932 stderr message; the same interleaved line is in ci-A98g-r2.log:1848, so a pairing artefact of the same log text, passed in the test result counts) | ci-logs/test-names-A91g.log | ci-A98g-r2.log | - |
| Unsafe (count-unsafe, path split by `tests/` in path) | 1969 = production 1142 + tests 827 (vs A98g 1160/788: production -18, tests +39); script rc 0 (every unsafe has SAFETY) | ci-logs/count-unsafe-A91g.log | A98g | - |
| Full ASan `scripts/asan.sh test` | rc 0, 213 groups vs 211; all 211 existing groups same name/rc/class; new groups: tests::a91_r3_bandwidth_share (3 passed) `LEAK-EXIT+LEAK(harness)`, tests::rw19c_regress (12 passed) `LEAK-EXIT+LEAK(harness)`; no new leak class | ci-logs/asan-A91g-full.log, .rc, asan-A91g-a91r3.leaks, asan-A91g-rw19c.leaks | asan-A98g-full.log | 14.79 / 24.58 |
| Miri R3 Stacked Borrows `MIRI_ONLY=a91_r3_miri scripts/miri.sh a91_r3_bandwidth_share` | rc 0, 2 clean, failing rows 0 | ci-logs/miri-A91g-sb.log, .rc | - | 25.15 / 19.44 |
| Miri R3 Tree Borrows (`MIRI_TREE=1`, same command) | rc 0, 2 clean, failing rows 0 | ci-logs/miri-A91g-tb.log, .rc | - | 20.28 / 20.28 |
| GRPC (runner 102-G2b) | rc 0 (grpc-A91g.rc), TOTAL 2944/2701/243, same classes and ids as A98g | ci-logs/grpc-A91g.log, grpc-A91g-results.json, .rc | A98g | 18.24 / 19.04 |
| GS | rc 0 (gs-A91g.rc), 52/52 PASS, equal to A98g | ci-logs/gs-A91g-summary.log, gs-A91g.console.log, .rc, swarm-A91g-*.log | A98g | 18.41 / 3.04 |
| GPe | rc 0 (gpe-A91g.rc), byte-identical to A98g | ci-logs/gpe-A91g.log, gpe-A91g.console.log, .rc | A98g | 3.75 / 6.38 |
| Hang loops (runner 102-G3, gate worktree at 28bd12a1, script docs/audit/batches/A91/hang-loop.sh) | serial rc 0, 60 runs / 60 pass / 0 fail / 0 hang (rw10 15, rw13a 15, a91_r3 15, bug72_regress 15); parallel rc 0, 30 runs / 30 pass / 0 fail / 0 hang (8/8/7/7); no rw31d_* test involved | ci-logs/hang-A91g-serial/, hang-A91g-parallel/, .rc, hang-A91g-load.txt | A98g | host 6.43 (pre-build), 4.44 serial start / 4.44 end, 3.11 parallel end |

## Findings
- New ASan groups: both leaks are the accepted harness class. The a91_r3 .leaks file lists 3 sites, all `shim::gtest::begin` at shim/gtest.rs:642 (52 B), :640 (32 B), :641 (10 B), 1 obj each, the same 3 sites as bug88_regress; none in the test body or code it calls. rw19c_regress (arrived with the port base, not an A91 change) shows the same harness-only class (4-line .leaks file).
- Step [e] line-check passed in this run (no F1 errors).
- Runner slip: one no-op `for` loop in a scratch command (no effect on the tree).
- Load: Miri TB started at 20.28 (just over 20); the run passed, no re-run needed.
- Load slips: both Miri runs started above load 20 (25.15 and 20.28) without the 30-minute wait; runner 1 also slipped into one no-op `for` loop. Loads of runner 2b: ci-logs/A91g2-load.txt.
