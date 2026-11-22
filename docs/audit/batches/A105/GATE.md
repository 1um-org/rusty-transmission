# A105 gate (COORD 105, track A; RS-01 pass 1 + RS-04 getters + RS-05 items 2/5)

Gated head: **3a2f1ce3** on branch A105 (base A91 tip e6f81dcc, code 3d05d338). Runners: 105-GA in target/wt/A105-gateA, 105-GB in target/wt/A105-gateB. Load lines: ci-logs/A105g-load.txt (GA), ci-logs/A105g2-load.txt (GB).

| Gate | Result | Log | Base | Load start/end |
|---|---|---|---|---|
| G0 `scripts/ci.sh` | rc 0 (read from .rc), `grep -c "CI PASSED"` = 1, steps [a]-[h]; 2271 passed / 0 failed / 12 ignored summed over all `test result:` lines (+2 vs A91g 2269/0/12: the two new tests) | ci-logs/ci-A105g.log, .rc | A91g 2269/0/12 | 21.59 (slip: started above 20 without the 30-minute wait) / 6.34 |
| test-names | base 2281, new 2283, missing 0; NOT-OK 3 = the same pairing artefacts as A91: 2 shim::strings::write_tests (full_device_write_is_an_error, writes_to_a_regular_file_succeed) and tests::session_test::SessionTest_honorsSettings | ci-logs/test-names-A105g.log | base 2281 | - |
| Unsafe (count-unsafe, path split by `tests/` in path) | 2075 = production 1243 + tests 832 (vs A91g 1142 + 827: production +101, tests +5); the +106 is lint blocks inside unsafe fn only (peer_msgs 44, tr_utp 28, port_forwarding 15, peer_mgr 14, rw18_regress 5), everything else 0 (OWNER accepted); TOTAL unsafe=2075 SAFETY=2132 | ci-logs/count-unsafe-A105g.log | A91g | - |
| Full ASan `scripts/asan.sh test` | rc 0, 215 groups vs 213; all 213 existing groups same name/rc/class as asan-A91g-full; new tests::a105_user_agent_test and tests::rs05_direction_enum rc=0 clean | ci-logs/asan-A105g-full.log, .rc | asan-A91g-full.log | 15.37 / 7.81 |
| Lint-on scratch build (scratch build with the A105-scan/lintflip.patch flips and needless_return allow) | check and clippy rc 0, 0 errors; 0 warnings in every file A105 changed except session.rs, whose 45 unsafe_op_in_unsafe_fn hits are all outside the A105 lines (3978-3980) and are pass 2; remaining hits only in pass-2 files (peer_io, session, session_thread, timer_ev, tr_dht, dht_test, daemon.rs, utils/daemon lib.rs cfg_attr) | ci-logs/lint-A105g-check.log, lint-A105g-clippy.log, lint-A105g-counts.txt, lint-A105g-files.txt | - | 20.50 / 19.58 (slip) |
| GRPC (runner 105-GB) | rc 0 (grpc-A105g.rc), TOTAL 2944/2701/243, same 243 ids and 29 classes as grpc-A91g | ci-logs/grpc-A105g.log, grpc-A105g-results.json, .console.log, .rc | grpc-A91g | 3.88 / 4.95 (two 8:09 samples, ci-logs/A105g2-load.txt) |
| GS (runner 105-GB) | rc 0 (gs-A105g.rc), 52/52 PASS, same as gs-A91g | ci-logs/gs-A105g-summary.log, gs-A105g.console.log, .rc, swarm-p4-*-A105g.log | gs-A91g | 2.69 (start; no end sample in ci-logs/A105g2-load.txt) |
| GPe (runner 105-GB) | rc 0 (gpe-A105g.rc), byte-identical to gpe-A91g.log (cmp) | ci-logs/gpe-A105g.log, gpe-A105g.console.log, .rc | gpe-A91g | 3.50 / 3.43 (9:45 samples) |
| Hang loops (A91's script docs/audit/batches/A91/hang-loop.sh, HL_MODE serial/parallel) | serial rc 0, 60 runs / 60 pass / 0 fail / 0 hang (rw10, rw13a, a91_r3, bug72_regress 15 each); parallel rc 0, 30 runs / 30 pass / 0 fail / 0 hang (8/8/7/7) | ci-logs/hang-A105g-serial/, hang-A105g-parallel/, .console.log, .rc, hang-A105g-build.log, .rc | - | serial 3.68 / 3.54 (10:06-10:07); parallel 4.79 (start, 10:13) |

## Findings
None in results.

## Slips
- G0 and the lint build started at load above 20 (21.59 and 20.50) without the 30-minute wait.
- Runner GA: one no-op `until` loop and two scratch files in the session scratchpad.
- Runner GB: two no-op `for` loops, one failed write to /tmp/x, and one failed GS invocation (zsh word splitting), re-run.
- Earlier workers: 105-G6a ran `docker wait` on another worker's container; 105-I2 ran one `until` loop (about 5 s) and a `tail -F | head`.
- Restored tracked logs: ci-logs/asan-p4.log (GA); difftest-peer-p4.log, rpc-diff-p4.log, rpc-diff-p4-results.json (GB).
