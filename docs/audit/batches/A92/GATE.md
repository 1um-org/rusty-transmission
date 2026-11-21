# A92 gate (COORD 92, D-9806, D-9807)

Gated head fb30d66d = A92 23a56597 + leak fix 7d4a9be5 (test-only) + gate-only cherry-pick of C87g 8be43501 (rw31e_daemon.rs). Stacked on B89 2c048030 (code fdbfd68d). Base for comparisons: B89.

| Gate | Head | Result | Log | Base |
|---|---|---|---|---|
| G0 `scripts/ci.sh` | 82fdcfb2 | rc 0, CI PASSED, 1939 passed / 0 failed / 12 ignored; 0 missing test names (+16 new tests) | ci-logs/ci-A92.log, ci-logs/test-names-A92.log | B89 1923/0/12 |
| Unsafe `scripts/count-unsafe.sh` | fb30d66d | 1803 = production 1184 + tests 619 (vs 1771 = 1187 + 584). Production -3 measured, booked -1; S2's -2 are moves (D-685) | ci-logs/count-unsafe-A92-fb30.log | B89 1771 |
| Full ASan `scripts/asan.sh test` | fb30d66d | rc 0, 192 groups | ci-logs/asan-A92-full.log, .rc | B89 191 groups |
| rw18_regress (ASan-free) `scripts/dev.sh cargo test -p libtransmission --lib -- rw18_regress` | fb30d66d | 29 passed / 0 failed | ci-logs/A92-gate-rw18.log | 14 tests in base |
| GS (52 swarm scenarios) | fb30d66d | 52/52 PASS, identical to base for all scenarios | ci-logs/gs-A92-summary.log | A88g |
| GPe `scripts/difftest-peer.sh` | 82fdcfb2 | rc 0, log identical to A86s | ci-logs/gpe-A92.log | A86s |
| GRPC `scripts/rpc-diff.sh` | 82fdcfb2 | 2944 requests, 2690 identical, 254 differing, 29 classes; seconds_active 13 vs 14 on one session-stats item (timing, same as B89) | ci-logs/grpc-A92.log | B89 |
| Hang loops rw10 + rw13a | 82fdcfb2 | 120 runs, 0 hangs, 0 failures | ci-logs/hang-A92-rw10-rw13a.log | n/a |
| Miri `MIRI_ONLY=rw19b_miri scripts/miri.sh rw18_regress` | 82fdcfb2 | rw19b 4/4 clean | ci-logs/miri-A92-rw19b.log, .rc | n/a |
| fmt, devcheck, count-unsafe | fb30d66d | rc 0 each | - | - |

Load: runs started above load 20 because of this track's own parallel runner (parallel hang loops 22.25, rw18 26.11, unsafe 21.68, GS up to 36.08). No timeouts.

## Findings
- (a) ASan rust-project leak in an S0 golden (test body, found first by track B's stacked ASan), fixed by 7d4a9be5; opus review ACCEPT.
- (b) GS first attempt invalid (release daemon missing, 2 s, stale RESULT lines); rebuilt and re-run. Only the re-run is cited.
- (c) Runs started above load 20 because of this track's own parallel runner; no timeouts.
