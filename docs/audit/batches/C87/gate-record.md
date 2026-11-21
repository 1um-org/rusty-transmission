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
