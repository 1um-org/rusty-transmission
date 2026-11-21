# B86 gate (COORD 90, D-9690)

Gated head: code b43017a7 (branch B86, 19 commits over A88 landing code 0a65912d = bec3d33d + one comment line; stacked gate, D-19044). fmt rc 0, devcheck 0 findings (1850 DEV rows) before the gate.

| Gate item | Head | Result | Log | Load start/end |
|---|---|---|---|---|
| fmt, devcheck | b43017a7 | rc 0, 0 findings | - | - |
| G0 | b43017a7 | rc 0, CI PASSED, 1903/0/12 summed over all `test result:` lines (base A88 bec3d33d 1889/0/12, +14: port01b 2, port01c 2, uns03 golden 10); test-names: 1 "missing" (tr-openssl-sys error_string_known_codes, ok at ci-B86.log:2212, its Running header printed after it), 3 unresolved (stderr interleave), no real base test missing | ci-logs/ci-B86.log, ci-logs/ci-B86.log.rc | 19.40 / 3.60 |
| Unsafe | b43017a7 | 1809 (production 1194, tests 615) vs base 0a65912d 1834 (1218/616): -25 (-24 production, -1 tests), real removals only (D-685); shim/ not counted (HK-30): shim/iter.rs 21 -> 0 | ci-logs/unsafe-B86.log | - |
| Full ASan | b43017a7 | rc 0, 189 groups vs asan-A88g-full.log 185 on bec3d33d (new groups announcer, web_utils, tests::port01b_regress, tests::port01c_regress); leaks all in allowed classes | ci-logs/asan-B86-full.log, ci-logs/asan-B86-full.log.rc | 18.96 / 25.44 (parallel G0) |
| GP | b43017a7 | rc 0; tables equal to difftest-parsers-B72.log (differences only in cargo build progress lines and the log path line) | ci-logs/gp-B86.log | 3.27 / 22.11 |
| GL | b43017a7 | rc 0; not byte-identical to gl-B92.log: same verdicts (57 unclassified driver differences), gl-B92 carries an extra summary row `class ? UNCLASSIFIED runs=3` (remote) that gl-B86 does not, and gl-B86 holds the build section and the `log:` path line | ci-logs/gl-B86.log, ci-logs/gl-B92.log | 3.32 / 26.26 |
| GRPC | b43017a7 | rc 0; equal to grpc-A88g: 2944 requests, 2690 identical, 254 differing, 29 classes, same per group; first attempt not started at load 19.14 (deferred), run at 14.50 | ci-logs/grpc-B86.log, ci-logs/grpc-B86.rc, ci-logs/grpc-B86-results.json | 14.50 / 3.11 |

PORT-01 64-bit tests (ok in ci-B86.log): port01b_strftime_in_range_unchanged, port01b_strftime_out_of_range_is_none, port01c_bin_size_conversion_is_checked, port01c_normal_blocklist_loads_unchanged.

## Units
| Unit | Decision | Commits | Review |
|---|---|---|---|
| UNS-03 (S0..S4) | D-9620..D-9626 | in B86 branch | S3 review fix r1 (D-9624), S4 review fix (D-9626) |
| PORT-01 | D-9610, D-9611 | in B86 branch | - |
| HK-20c | D-9600 | in B86 branch | - |
| HK-29 | closed, not shown in this table | D-9650, D-9651 | - |
| HK-30 | closed, deliberate (shim/ not counted in unsafe) | D-9660 | - |

## Findings and slips
- Two commits carried a Co-Authored-By line (paperwork commit a8b9cf69 and the S4 review-fix commit); both were stripped on the cell branch before integration (filter-branch --msg-filter / amend).
- Commit 71812d47 (B86: GL gate record) still carries a `Co-Authored-By` line in its message: the earlier strip did not reach it. Not rewritten here (no history rewrite on a shared cell branch); the gate commit itself has none.
- Tracked p4 logs overwritten by the runs were restored with git checkout.
- GL and GP logs were recorded as equal to the baselines by the cell worker; the byte comparison shows only the noted differences above.
- GRPC first attempt not started at load 19-22 (deferred), second run at load 14.50.
