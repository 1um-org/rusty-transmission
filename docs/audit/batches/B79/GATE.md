# B79 cell gate (COORD 79, D-8590)

Gate head 08b61141 (cad5d57e plus a DEVIATIONS-only fix). Base: port 82f22f91 (code 984efcf4). Load figures are from ci-logs/gate-B79-load.txt.

## Checks

| Check | Log | Result | Base / note |
|---|---|---|---|
| G0 run 1 (cad5d57e) | ci-logs/ci-B79-G0.log (rc 1) | tests 1514/0/12; devcheck failed, 3 findings | WITHDRAWN of unknown id announcer.600 and announcer_udp.501 (the DEV rows had been replaced instead of kept); DEV announcer_udp.502 category "ownership" not allowed |
| Fix | commit 08b61141 | both DEV rows restored beside their WITHDRAWN lines; .502 set to p6-refactor | devcheck 0 findings |
| G0 run 2 (08b61141) | ci-logs/ci-B79-G0b.log (rc 0) | devcheck and cargo deny passed; 1514/0/12 summed | base ci-logs/ci-B74-G0m.log 1504/0/12; +9 rw20c_regress, +1 uns17a_regress; no base test missing |
| rw06 line | ci-logs/rw06-direct-B79.log (rc 0) | 1 passed | tests::serializer_tests::rw06_golden::rw06_golden_custom_converter_registry has its result line interleaved with stderr in the summed run (HK-25); the direct run proves it passes |
| G0 load | ci-logs/gate-B79-load.txt | G0b 1-min load 4.42 -> 17.24 | see the file for ASan and builds |
| Unsafe | ci-logs/unsafe-B79.log | TOTAL 1826 | base 1862; announcer.rs 82 -> 68, announcer_udp.rs 26 -> 13 (production); tests: announcer_udp_test.rs 18 -> 4, log.rs time_str_tests -2, rw20c_regress.rs +7, uns17a_regress 0 |
| fmt | ci-logs/fmt-B79.log (rc 0) | clean | |
| Full ASan | ci-logs/asan-B79-full.log (rc 0), asan-B79-full-summary.log | 160 groups | base ci-logs/asan-B74m-full.log 158; new groups rw20c_regress (LEAK(harness) class, accepted by the script) and uns17a_regress (clean); no verdict change on the 158 base groups |
| ASan load | ci-logs/gate-B79-load.txt | start 05:27:27 load 7.46; end (G0+ASan) 05:31:49 load 7.00 | |
| GRPC | ci-logs/rpc-diff-B79.log | equal to ci-logs/rpc-diff-A75.log: 2944 requests, 2690 identical, 254 differing on both | only the environment free_space value differs; load 20.82 -> 27.24 |
| GPe | ci-logs/difftest-peer-B79-GPe.log | equal to ci-logs/difftest-peer-B74-GPe.log on all 8 modes | load 15.66 -> 15.51 |
| GS | ci-logs/swarm-p4-*-B79.log (54 files), progress in gate-B79-load.txt | 52/52 final | load 15.67 -> 2.65 (06:13 -> 07:59); findings below |
| UDP announce differential | ci-logs/ut-udp-B79-*.log, ut-udp-B79base-*.log, ut-udp-B79-compare-diffs.txt | first pass differed in 10 of 11 modes; explained as noise | docs/audit/batches/B79/ut-udp-compare.md, ut-udp-investigation.md, ut-udp-noise-floor.md; held by OWNER D-19016 |

## GS findings

- u7-dht-rs-to-rs failed on the first run (ci-logs/swarm-p4-u7-dht-rs-to-rs-B79-run1.log: ref2 /swarm/addroute.py DNS race at stack start, "no result line"); it passed on the re-run (swarm-p4-u7-dht-rs-to-rs-B79.log). Home: HK-26 (OWNER D-19016).
- u7-enc-control: the first attempts were invalid (the runner ran two loops at once; swarm-p4-u7-enc-control-B79-run1.log shows name-resolution failures); the clean re-run passed (swarm-p4-u7-enc-control-B79.log).

- OWNER D-19017: gate accepted; UDP rows are launch-phase noise; HK-26, HK-27.

## UDP announce differential

tools/swarm/ut_udp.sh, 11 modes, ref and rs. Phase-aligned B79 vs base gave 0 differing rows in 7 modes; in the other 4 only noise kinds also seen base-vs-base. The tracker request sets are the same, and every rs-vs-ref difference is identical on base. No B79 change delays or reorders a UDP send (no timer tick; announcer.rs:692-761, :3713). The run logs were scratch, removed at wave end. Suggestion: future ut_udp runs start at a fixed phase of the 10-s cycle.

## Integration pending

C61 is not on port (D-19008). After C61 lands, port is merged in and G0 plus the full ASan are re-run (D-642, D-692).
