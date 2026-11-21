# B94 gate (COORD 94, D-10040)

Gated code head acc52bfc (branch B94-gate), stacked on track A's gated head fb30d66d (A92 wave 1 plus the test-only rw18 fix) over B89 2c048030. First gated on 3fd224c9 (stacked on 82fdcfb2). OWNER ruling: runs on 3fd224c9 stay valid because the code difference 3fd224c9 -> acc52bfc is only crates/libtransmission/src/tests/rw18_regress.rs (+4/-2, track A's test-body leak fix). On acc52bfc the re-run set is fmt, devcheck, count-unsafe, rw18_regress and full ASan. Units: RW-31c (W1 watchdir, W2 BoundSocket, W3 peer_io events; D-10020..D-10032) and RS-12 (D-10010..D-10017).

| Gate item | Head | Result | Log | Load (1 min) start/end |
|---|---|---|---|---|
| fmt, devcheck, count-unsafe | 3fd224c9 and acc52bfc | rc 0, 0 findings, TOTAL 1807 | - | 16.26 / 16.26 |
| G0 | 3fd224c9 | rc 0, CI PASSED 1971/0/12 summed over 67 `test result:` lines; base ci-B89.log 1923/0/12 (no A92 G0 log exists); +48 = this cell 32 (rs12_regress 5, rw31c_watchdir 5, rw31c_listener 5, rw31c_bridge_io 5, rw31c_peer_io 12) + A92 16 (15 rw19b in rw18_regress, 1 uns07b); test-names base=1935 new=1983 missing=0, 3 NOT-OK same as B89 | ci-logs/ci-B94.log, ci-logs/test-names-B94.log | 17.49 / 8.56 |
| Unsafe | 3fd224c9 (= acc52bfc count) | 1807 (production 1164, tests 643) vs B89 1771 (1187/584): production -23, tests +59; same path split as B89 (tests/, *_test.rs, *_regress.rs = test); 82fdcfb2 figure unknown (no A92 record) | ci-logs/unsafe-B94.log | - |
| Full ASan | acc52bfc | rc 0, 197 groups vs 191 in B89 (new: rs12_regress clean, rw31c_bridge_io clean, rw31c_listener clean, rw31c_watchdir LEAK(harness), rw31c_peer_io LEAK(harness; harness-test: the 10 goldens' deliberate Rec leak, D-10032), uns07b_regress LEAK(harness)); all non-clean groups in the allowed class | ci-logs/asan-B94-full.log | 9.36 / 18.62 |
| rw18_regress | acc52bfc | 29 passed 0 failed | ci-logs/rw18-B94-test.log | - |
| watchdir_test | 3fd224c9 | 11 passed 0 failed 2 ignored | ci-logs/B94-watchdir.log | 7.11 / 6.48 |
| GL (whole difftest-lib, dht included) | 3fd224c9 | rc 0, identical to gl-B92.log (dht 82 cases, 51 agree, 31 differ) | ci-logs/gl-B94-dht.log | 6.48 / 7.93 |
| GS all 52 (u8-watch, u7 included) | 3fd224c9 | 52 PASS; scenario, status, rounds, passed identical to gs-B89-summary.log | ci-logs/gs-B94-summary.log, ci-logs/gs-B94-progress.txt, ci-logs/gs-B94-driver.sh, ci-logs/swarm-B94-u8-watch.log | 18.48 / 4.08 |
| GPe | 3fd224c9 | rc 0, 8 MODE lines identical to gpe-A88g.log, 0 crashes | ci-logs/gpe-B94.log | 3.83 / 4.95 |
| Hang loops rw10/rw13a (C84r form) | acc52bfc (84258eeb) | 60 serial + 30 parallel, 0 hangs, 0 failures, no rw13a no-result | ci-logs/hang-B94-rw10-rw13a.log, ci-logs/hang-B94-serial.out, ci-logs/hang-B94-parallel.out, ci-logs/hang-B94.sh | 11.26 / 3.50 |

Per-item load lines: ci-logs/B94-load.txt.

## Findings
- (1) The first full ASan on 3fd224c9 returned rc 123. Cause: a stale allow row at ip_cache.rs:499 (RS-12 moved the site to :495). The row line number changed only; same leak and reason (OWNER ruling, commit 21fd0f45). Track A's rw18_regress leak (variant.rs:261, :1764/:1766 from rw19b_session_set_alt_schedule_order) was fixed by track A in fb30d66d (test body), and the stack was re-gated.
- (2) UB-peer_io-002 is a pre-existing data race, fixed for TCP by construction in W3. Residual: HK-32.
- (3) Process slips, for the user's list: one runner's shell `until ... docker wait` loop was refused and not retried; the GS runner waited once with `perl -e sleep` and once with `docker events --until`, against the no-sleep rule.
- (4) Tracked logs overwritten by runs were restored with git checkout.
