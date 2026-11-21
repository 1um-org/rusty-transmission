# B89 gate (COORD 91, D-9790)

Gated head: fdbfd68d (branch B89, over B86 code f3c2ce21 with UNS-06b D-9710 and RW-29 S1..S8). fmt rc 0, devcheck 0 findings (1852 DEV rows, 293 withdrawn) before the gate. Gate worktree target/wt/B89-gate, one heavy job at a time, PROJ=swb.

| Gate item | Head | Result | Log | Load (1 min) start/end |
|---|---|---|---|---|
| fmt, devcheck | fdbfd68d | rc 0, 0 findings | - | 6.61 / 6.56 |
| Unsafe | fdbfd68d | 1771 (production 1187, tests 584) vs B86 1809 (1194/615): -38 (-7 production = UNS-06b, -31 tests = RW-29); split by path (tests/, *_test.rs, *_regress.rs = test), same method reproduces B86 1194/615 | ci-logs/unsafe-B89.log | - |
| G0 | fdbfd68d | rc 0, CI PASSED, 1923/0/12 summed over all `test result:` lines (base B86 1903/0/12, +20 = uns06b_regress 4 + rw29_regress 16, exact); test-names --base B86 --new B89: base=1915 new=1935 missing=0, 3 NOT-OK unresolved identical to the B86 log against itself (shim strings write_tests x2, SessionTest_honorsSettings: stderr interleave) | ci-logs/ci-B89.log, ci-logs/ci-B89.log.rc, ci-logs/test-names-B89.log | 6.57 / 3.25 |
| Full ASan | fdbfd68d | rc 0, 191 groups vs 189 in asan-B86-full.log (new: tests::uns06b_regress rc 0 clean 4 passed; tests::rw29_regress LEAK(harness) 16 passed, allowed class); class counts otherwise equal to B86 (harness 99 vs 98 = the new rw29 group); no other group differs | ci-logs/asan-B89-full.log, ci-logs/asan-B89-full.log.rc | 3.05 / 8.43 |
| GRPC | fdbfd68d | rc 0; equal to grpc-B86: 2944 requests, 2690 identical, 254 differing, 29 classes, all `group` lines identical; differing_requests equal after normalising session ids, except one `session-stats` response whose `seconds_active` is 13 vs 14 (timing); port-test, blocklist-update and torrent-add by URL rows unchanged (same group counts and differences) | ci-logs/grpc-B89.log, ci-logs/grpc-B89.rc, ci-logs/grpc-B89-results.json | 7.99 / 2.59 |
| GS | fdbfd68d | driver rc 0, 52 scenarios, all rc=0 status=PASS; scenario, status, rounds, passed identical to base A88g (83063808:ci-logs/gs-A88g-summary.log) for every scenario, incl. tracker-smoke, tracker-smoke-utp, u7-ws-control/ref/rs | ci-logs/gs-B89-summary.log, ci-logs/B89-gs-base-A88g-summary.log, ci-logs/B89-gs-driver.sh, ci-logs/B89-gs-scenarios.txt, ci-logs/B89-gs-progress.txt | 2.20 / 2.28 |

Per-item load lines: ci-logs/B89-load.txt.

## Findings
- None: no failure, no re-run, no load timeout.
- Tracked logs overwritten by the runs (ci-logs/rpc-diff-p4*.log/json, asan-p4.log, swarm-p4-*.log) were restored with git checkout; the GRPC results were copied to grpc-B89-results.json first.
- GRPC and GS ran in the same worktree as G0 and ASan, sequentially (never two builds at once).
