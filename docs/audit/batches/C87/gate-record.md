# C87 gate record (COORD 87, cell C87, final gate part 1)

Head C87g 8f34bfb3 on port 18dc8d67. Code frozen. Evidence in ci-logs/. Load is `uptime` (1/5/15-minute averages).

| Gate | Result | Evidence | Load start / end |
|---|---|---|---|
| fmt | rc 0 | C87h-check.log | 16.71 17.97 15.74 / 16.71 17.97 15.74 |
| devcheck | 0 findings (1836 DEV rows, 290 withdrawn, 1546 active) | C87h-check.log | same |
| G0 | rc 0; 1873 pass / 0 fail / 12 ignored vs 1864/0/12 on base (ci-B92.log): +9 new tests (rw31e_daemon integration and in-crate rw31e_tests). Names: base 1876 keys, new 1885, missing 0. | ci-C87h.log, test-names-C87h.log | 16.42 17.88 15.72 / 14.14 15.48 16.26 |
| unsafe | 1812 vs 1804 on base (count-unsafe-B92.log): +8. crates/daemon: daemon.rs 19 -> 24 (+5), daemon_posix.rs 11 -> 14 (+3). Honest split: rw31e_tests in daemon.rs holds 6 test unsafe (counted as production by the script, found by hand at lines 1051..1123); production 1237 (1235 + 2), tests 575 (569 + 6), assuming the base test count of 569 is unchanged. | count-unsafe-C87h.log | see C87h-load-unsafe.txt |

Notes:
- test-names prints 2 NOT-OK "unresolved" lines (shim::strings::write_tests::full_device_write_is_an_error, writes_to_a_regular_file_succeed). Known b11_child design (the parent's ok lands on the child's line); the same lines are in ci-B92.log. Not a missing name.

| full ASan | scripts/asan.sh test rc 0; 184 groups vs 184 on base (asan-B92-full.log); group classification (83 clean, 101 known leak-exit classes) identical to base; pkg:daemon 25 passed | asan-C87h-full.log, .rc | 16.79 16.02 16.43 / 21.03 22.06 19.15 |

| GRPC | scripts/rpc-diff.sh rc 0; 2944 requests / 2690 identical / 254 differing / 29 classes, identical to base B92/B83; session_close row 17 / 0 | grpc-C87h.log, grpc-C87h.full.log, .rc | 15.71 20.23 18.69 / 17.00 19.49 19.58 |
| GS | scripts/swarm.sh with all 52 scenarios (PROJ=swc), rc 0; 52/52 PASS first run; u8-watch PASS (3/3, 131.2 s); no re-run needed. (A first `swarm.sh all` run, the 5 U5 scenarios only, also passed: gs-C87h-driver.out.) | gs-C87h52-driver.out, gs-C87h-summary.log, gs-C87h52.rc | 19.22 19.55 19.48 / 12.16 11.25 8.79 |
| signal parity | sigparity.sh (8186d6c9) on 8f34bfb3: verdict DIFF in all 4 cases (hup, int, term, term2), the same 6 known startup stdout lines per case as on fixA (tracker-cert notice 3 lines, 2 whitelist lines, Serving RPC line); the log differs from C87-sigparity-fixA.log only in timestamps and the trailing rc line. All facts (exit code, pid file, settings saved, reload line) equal. Script rc 1 is the known DIFF. | C87-sigparity-C87h.log, .rc | 14.08 11.75 9.03 / 13.42 11.79 9.15 |
| docker-ci (cached, both platforms) | scripts/docker-ci.sh rc 0, DOCKER-CI PASS: linux/arm64 build ok 26 s, smoke PASS 147 s; linux/amd64 build ok 59 s, smoke PASS 145 s | gdc-C87h.log, gdc-C87h.log.rc | 10.70 11.42 9.18 / 4.22 6.81 7.75 |
| amd64-tests | scripts/amd64-tests.sh rc 0, AMD64-TESTS PASS passed=1871 failed=0 ignored=12 binaries=67; vs last recorded lane amd64-tests-B83cp.log 1643/0/12, 66 binaries (+228 passed, +1 binary, 0 failed, same 12 ignored; G0 here 1873 vs the lane's 1871: the 2-test difference is the usual G0 vs amd64 skip set); no new failure | amd64-C87h.log, amd64-C87h.log.rc, amd64-C87h.out | 4.04 6.73 7.71 / 6.80 5.37 7.38 |
