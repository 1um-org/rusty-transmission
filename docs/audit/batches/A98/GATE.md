# A98 gate (COORD 98, track A; RW-19b wave 3 + BUG-94)

Gated head: **c8a872f2** on branch A98-RW (= B99 5639d2ab + RW-19b wave 3). Runner 98-G1 in target/wt/A98-RW. Load lines: ci-logs/A98g-load.txt.

| Gate | Result | Log | Base | Load start/end |
|---|---|---|---|---|
| G0 `scripts/ci.sh` | steps a-d pass (fmt, build, clippy, test): 2252 passed / 0 failed / 12 ignored summed over all `test result:` lines (+33 vs C97g 2219/0/12). Step [e] line-check exits 1 with 4 errors in rpc_http.rs (libevent sections evutil.c, evutil_time.c, buffer.c, http.c: "upstream line 1 differs"); the same 4 errors are in the C97g log (ci-C97g.log lines 3255-3258), so they are inherited, not new (finding F1). ci.sh rc 1 | ci-logs/ci-A98g.log, .rc | C97g 2219/0/12 | 3.67 / 3.47 |
| test-names | base 2231, new 2264, missing 0; NOT-OK: 2 unresolved (shim::strings::write_tests, the documented b11_child class), same as base | ci-logs/test-names-A98g.log | C97g | - |
| Unsafe (count-unsafe, path split) | 1948 = production 1160 + tests 788; vs B99 5639d2ab 1150/758 (1908): production +10, tests +30 (vs C97g 1150/761) | ci-logs/count-unsafe-A98g.log | B99 | - |
| Full ASan `scripts/asan.sh test` | rc 0, 211 groups vs 210; every existing group same name/rc/class; new group tests::bug91_regress `LEAK-EXIT+LEAK(harness)` (accepted harness class); no new leak class in any other test | ci-logs/asan-A98g-full.log, .rc | asan-C97g-full.log | 4.03 / 6.25 |
| Miri S9 `MIRI_ONLY=rw19b_s9_miri scripts/miri.sh rw10_webseed_golden` | 3/3 clean, rc 0 | ci-logs/miri-A98g-s9.log | - | 5.07 / 4.44 |
| Miri RW-19b `MIRI_ONLY=rw19b_miri scripts/miri.sh rw18_regress` | 7/7 clean, rc 0 | ci-logs/miri-A98g-rw19b.log | A95 4/4 | 4.44 / 4.75 |
| Hang loops rw10 + rw13a (runner 98-G2, worktree A98-S8) | 60 serial + 30 parallel: 90/90 rc 0, 0 hangs (24 tests per run, +6 vs A95g's 18) | ci-logs/hang-A98g.log | A95g 90/90 | 6.93 / 2.76 |
| GPe `scripts/difftest-peer.sh` | rc 0, byte-identical to gpe-A95g.log | ci-logs/gpe-A98g.log | A95g | 2.70 / see A98g2-load.txt |
| GRPC `scripts/rpc-diff.sh` (BUILD=1, full) | 2944 requests, 2701 identical, 243 differing, 29 classes; classes identical, same 138 differing ids as A95g; 4 rows (malformed.0027/0028/0029/0042) differ only in seconds_active (timing) | ci-logs/grpc-A98g.log, grpc-A98g-results.json | A95g 2701/243 | 13.18 / 16.12 |
| GS (52 swarm scenarios) | 52/52 PASS, status/rounds identical to gs-A95g-summary.log | ci-logs/gs-A98g-summary.log, swarm-A98g-*.log | A95g | 13.01 / 2.46 |
| G0 re-run after rebase on port 92aa690c (head see git log) `scripts/ci.sh` | rc 0, CI PASSED; 2252 passed / 0 failed / 12 ignored summed over all `test result:` lines (same as ci-A98g.log); test-names vs ci-A98g.log base=2264 new=2264 missing=0 not_ok=2 (the same 2 shim::strings::write_tests) | ci-logs/ci-A98g-r2.log, ci-A98g-r2.rc, test-names-A98g-r2.log | A98g c8a872f2 | 7.50 / 11.25 (ci-logs/A98g-load.txt) |

## Findings
- F1: line-check (ci-inner.sh step [e]) fails on rpc_http.rs libevent sections at base C97g too; rpc_http.rs and tools/line-check unchanged since C97g. Needs a home (RW-31d tag format: sections not starting at upstream line 1).
- Runner slip: one no-op `for` shell loop in a scratch command (no effect on the tree).
- Runner 98-G2 slip: one no-op `for` loop in a scratch cp command (no effect). Load lines: ci-logs/A98g2-load.txt.
- bug91_regress LEAK(harness): the .leaks file lists 3 sites, all `shim::gtest::begin` at shim/gtest.rs:642, :640, :641 (3 obj each: 169 B, 96 B, 30 B); bug88_regress, an accepted group, lists the same 3 sites (1 obj each: 48 B, 32 B, 10 B). Every site is in the test harness; no site is in the test body (bug91_regress.rs) or in the code it calls. Class: harness, accepted (asan-A98g-bug91.leaks, asan-A98g-bug88.leaks).
