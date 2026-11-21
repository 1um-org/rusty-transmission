# A92 gate part 1 (runner 92-G1)

Gated head 82fdcfb2 (branch A92-gate), worktree target/wt/A92-gate, heavy slot heavyA2, project swa. Baseline: B89 gate (ci-logs/ci-B89.log 1923/0/12, unsafe 1771 = 1187 production + 584 tests). Loads are 1-minute averages from `uptime` (ci-logs/A92-load.txt).

| Gate | Result | Log | Load start | Load end |
|---|---|---|---|---|
| G0 `scripts/ci.sh` | rc 0, CI PASSED; summed over all `test result:` lines 1939 passed / 0 failed / 12 ignored (B89 1923/0/12: +16); test-names base B89 vs A92: base=1935 new=1951 missing=0, 3 NOT-OK unresolved identical to the B89 gate (shim strings write_tests x2, SessionTest_honorsSettings: stderr interleave) | ci-logs/ci-A92.log, .rc, ci-logs/test-names-A92.log | 5.41 (11:41) | 5.24 (12:00) |
| Unsafe `scripts/count-unsafe.sh` | rc 0, total 1803 (production 1184, tests 619) vs B89 1771 (1187/584): production -3, tests +35. Split by path as in B89 (tests/, *_test.rs, *_regress.rs = test); the same awk reproduces B89's 1187/584 from ci-logs/unsafe-B89.log | ci-logs/count-unsafe-A92.log | n/a | n/a |
| 120 hang-loop runs rw10+rw13a (60 serial, 30 parallel pairs) | 120 of 120 runs rc 0, 0 hangs, 0 failures (about 39 s each; 18 tests per run) | ci-logs/hang-A92-rw10-rw13a.log; script docs/audit/batches/A92/hang-loop.sh (A88 script, paths adapted) | serial 14.92 (12:00); parallel 22.25 (12:40) | 5.61 (12:59) |
| Miri `MIRI_ONLY=rw19b_miri scripts/miri.sh rw18_regress` | rc 0, 4 clean, failing rows 0 known 0 | ci-logs/miri-A92-rw19b.log, .rc | 3.76 (13:01) | n/a (run about 2 min) |

## Findings
- None: no failure, no re-run, no timeout.
- The "about 90" hang loops of the task are 60 + 30 pairs = 120 test-binary runs, all passed.
- Parallel loop started at load 22.25 (other runner's job in A92-gate2); no timeout occurred, so no load timeout is claimed.
- G0 +16 tests vs B89 (the rw19b goldens, uns07b, init_loads_blocklist, own_flush_error tests; the task expected about 20; no name missing).
- ci-logs/miri-p4.log, overwritten by the Miri run, restored with git checkout.
