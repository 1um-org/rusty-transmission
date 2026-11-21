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

## Re-run on fb30d66d (OWNER)

Gated code head fb30d66d (worktree branch A92-gate, head d590d285, same code), runner 92-G3, heavy slot heavyA2. `git diff --stat 82fdcfb2 fb30d66d`:

```
 crates/libtransmission/src/tests/rw18_regress.rs |  6 ++--
 docs/audit/batches/A92/RW-19b-asan-leak-note.md  | 35 ++++++++++++++++++++++++
 2 files changed, 39 insertions(+), 2 deletions(-)
```

| Gate | Result | Log | Load start | Load end |
|---|---|---|---|---|
| Full ASan `scripts/asan.sh test` | rc 0, 192 groups (B89 191; new group tests::uns07b_regress, LEAK(harness) allowed class). tests::rw18_regress: rc=1 LEAK-EXIT, leak class harness-test only (allowed), 29 passed 0 failed; no rust-project leak in it (82fdcfb2 had one). Class counts vs B89: harness 101 vs 99 (uns07b_regress new; tests::rename_test now harness only, B89 had harness+harness-test:23), harness-test 2 vs 2, harness+harness-test 2 vs 3, rust-project 1 (ip_cache, allowed BUG-75-unrun, same as B89), clean 86 vs 86. | ci-logs/asan-A92-full.log, .rc | 4.18 (13:05) | 30.41 (13:12; other runner's swarm load) |
| rw18_regress, non-ASan `scripts/dev.sh cargo test -p libtransmission --lib -- rw18_regress` | rc 0, `test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 1694 filtered out; finished in 21.18s` | ci-logs/A92-gate-rw18.log | 26.11 (13:12) | 21.30 (13:14) |
| Unsafe `scripts/count-unsafe.sh` | rc 0, total 1803 (production 1184, tests 619), same split as part 1 on 82fdcfb2 | ci-logs/count-unsafe-A92-fb30.log | 21.68 (13:14) | 22.42 (13:14) |

Loads in ci-logs/A92-g3-load.txt, A92-g3-load2.txt, A92-g3-load3.txt. The rw18 and unsafe runs started above load 20 (the other runner's job); no timeout or failure occurred.

G0, hang loops and Miri on 82fdcfb2 stand (code change confined to tests/rw18_regress.rs).
