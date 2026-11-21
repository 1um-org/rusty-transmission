# A88 gate record (cell A88, track A; D-9490)
Head gated: bec3d33d (A88 stacked on C87g 8f34bfb3, OWNER ruling D-19044). Landing head 0a65912d = bec3d33d + one added SAFETY comment line (uns07r_regress.rs:261); OWNER ruled the bec3d33d runs valid for 0a65912d, and unsafe count, fmt, devcheck and deny were re-run on 0a65912d (below). Base: C87g 8f34bfb3 (baseline logs ci-C87g.log, count-unsafe-C87g.log, test-names-C87g.log; B92 baseline ci-B92.log). Date 2026-11-21. Part 1 (G0, unsafe, ASan, hang loops) ran in worktree A88-RW19, part 2 (GPe, GRPC, GS, GK) in A88-gate2 (runner 88-GB); heavy slots heavyA2 and heavyA3. Records only in this commit: code equals 0a65912d.

## Gates (loads: 1-minute / 5-minute / 15-minute averages)
| Gate | Result | Evidence | Load start | Load end |
|---|---|---|---|---|
| G0 `scripts/ci.sh` on bec3d33d | tests 1889 passed / 0 failed / 12 ignored; rc 1 by the count-unsafe step [f] only (fixed by 0a65912d); steps [g], [h] not run | ci-logs/ci-A88g.log (.rc 1), test-names, ci-logs/unsafe-A88g.log | 19.46 20.04 17.04 (01:42:55) | 29.80 22.10 18.82 (02:00:05) |
| count-unsafe (bec3d33d) | rc 1, 1834 total, one `unsafe` without SAFETY (uns07r_regress.rs:261) | ci-logs/unsafe-A88g.log | 21.03 22.06 19.15 (02:01:26) | 21.83 22.21 19.22 (02:01:27) |
| Full ASan `scripts/asan.sh test` | rc 0, 185 groups (+uns07r) | ci-logs/asan-A88g-full.log (.rc 0) | 16.85 21.04 18.87 (02:01:48) | 19.69 20.62 19.24 (02:07:27) |
| 90 hang loops rw10+rw13a (C84 form: 60 serial, 30 parallel pairs) | 90 runs, 0 hangs, 0 failures | ci-logs/hang-A88g-rw10-rw13a.log; script docs/audit/batches/A88/hang-loop.sh | 17.48 19.99 19.05 (02:07:51) | 8.29 9.66 12.72 (02:57:39) |
| Release build (daemon, utils) for part 2 | rc 0 | ci-logs/build-A88g2-release.log | 20.99 20.35 17.20 (01:43:07) | n/a |
| GPe `scripts/difftest-peer.sh` | rc 0; log byte-identical to ci-logs/difftest-peer-A86s.log, the 8 MODE rows equal | ci-logs/gpe-A88g.log | 19.50 20.34 17.66 (01:45:20) | 16.03 18.15 17.33 (01:49:35) |
| GRPC | rc 0; 2944 verdicts / 2690 / 254 / 29 (same as C84r); the 39 group lines are identical to ci-logs/grpc-C84r.full.log and all 2944 verdict lines identical to ci-logs/grpc-C84r.log; only date, git_head and rust_daemon header lines and wall-clock / free-space values differ | ci-logs/grpc-A88g.log, grpc-A88g.full.log, grpc-A88g-results.json | 13.85 17.51 17.12 (01:49:52) | 17.20 18.82 18.34 (02:05:02) |
| GS (swarm scenarios) | 52/52 PASS (A86s: 51/51; the 52nd is u8-queue-verify-race, added by B74) | ci-logs/gs-A88g-summary.log, scenario list ci-logs/A88g-gs-scenarios.txt, per-scenario logs concatenated in ci-logs/swarm-A88g-all.log (52 scenarios, header line each; no scenario failed) | 18.43 20.35 19.15 (02:07:28) | 4.36 4.37 6.77 (03:35:53) |
| GK disk-compat | rc 0 against ci-logs/disk-compat-C77r2.log; only clock-dependent deltas (cold2 alt-speed-enabled, stats.json, .progress.mtimes, timestamps) | ci-logs/gk-A88g.log, gk-A88g.console.log | 4.67 4.45 6.74 (03:36:16) | 7.16 6.25 7.08 (03:39:28) |
| Post-fix on 0a65912d: count-unsafe | rc 0, 1834 (production 1218 / tests 616) | ci-logs/unsafe-A88g2.log | 4.91 8.51 12.12 (02:58) | 4.84 8.43 12.07 (02:58) |
| Post-fix on 0a65912d: fmt, devcheck, deny | rc 0 each | ci-logs/fmt-A88g2.log, devcheck-A88g2.log, deny-A88g2.log | (same window) | (same window) |
All loads from ci-logs/A88g-load.txt (part 1) and ci-logs/A88g2-load.txt (part 2). Part-1 load file also holds the post-fix lines.

## G0 comparison (explained)
- Summed test count 1889. The C87g log (ci-C87g.log, 1725) is stale: it lacks B92's shim libtests (139 tests; B92 landed on `port` before C87g's log was taken). B92 baseline ci-B92.log is 1864 (1725 + 139). 1889 = 1864 + 25.
- The +25: 12 new rw19 goldens (rw18_regress.rs, S0) + 4 new uns07r goldens (tests/uns07r_regress.rs) = 16 new tests of A88. The other 9 are C87's tests, which the B92 log predates (daemon::rw31e_tests x3 and the rw31e_* tests in the daemon integration binary x6); by the COORD's count against the C87g log two of the remaining differences are +1 rw31e_daemon and +1 utils, both explained by staleness of the base log (a test run counted in a different binary split between the logs). A name-by-name diff of `ok` lines, ci-B92.log against ci-A88g.log, shows exactly 25 new names: the 16 above and those 9 rw31e names, and no name of A88 missing.
- test-names (against the base): 0 real missing. Reported "missing" names are artefacts: the rw25 header split by stderr interleaving and the shim `write_tests` lines; all are `ok` in the A88g log.

## Unsafe count (count-unsafe, ci-logs/unsafe-A88g2.log on 0a65912d)
- Total 1834: production 1218, tests 616. C87g base 1809 total: production 1240, tests 569. Production -22, tests +47.
- RW-19 S0-S7: booked production -4 by D-685 (1238 -> 1234 on the pre-B83 base); measured -6 (two merges booked 0, review r3 L3). Per stage (production/tests): base 1238/563, S0 1238/591, S1 1237/591, S2 1231/590, then on the B83 base S3 1229/596, S4 1230/603, S5 1230/603, S6 1229/607, S7 1229/607 (code note docs/audit/batches/A88/RW-19-code-note.md).
- UNS-07 rest (D-9471): torrent.rs -18 booked as moved into the funnel `session_ref()` (counted 0 by D-685; the count falls by 18); rpcimpl.rs -1 real (`Box::from_raw` gone). Tests +9 (uns07r_regress.rs, 4 goldens).
- The shim/ crate holds 98 further unsafe sites (81 production, 17 library tests) that the count-unsafe total of 1834 does not include (D-19044); to be given next to the count.

## Other gate points
- Full ASan rc 0, 185 groups (184 on the B92 baseline, +1 uns07r). The ip_cache group (allow row `asan-allow.txt` keyed :498) passes after row fix 16ead702.
- Hang loops: 90 of 90 runs rc 0, 0 hangs. Setup note: the first attempts of the serial loop (ci-logs/hang-A88g-fail-serial-1.txt, -2.txt) died with `timeout: failed to run command ''` because the test-binary path in the script was empty; the script was corrected and all 90 runs of the log are the corrected ones.
- Post-fix runs on 0a65912d: unsafe, fmt, devcheck, deny (table above).

## Findings
1. G0 rc 1 on bec3d33d came from the count-unsafe step [f] alone: one `unsafe` in tests/uns07r_regress.rs:261 without a SAFETY comment. Found by B86 (stacked above), fixed by 0a65912d (one comment line); no test failed. Steps [g] and [h] of ci.sh were therefore not run on bec3d33d; the OWNER accepted the bec3d33d runs for 0a65912d (diff = one added comment line).
2. Intermediate check i3, try 1 (ci-logs/ci-A88i3-try1.log): build failure, transient rlib `rcgu.o` "No such file" in the utils build script; retry clean. Inferred cause: a concurrent build in the same target directory. Home HK-29; D-19044 closed HK-29 as "not shown"; this stays an unexplained finding. A second, earlier build failure of the same kind in the gate chain is likewise unexplained (D-19044).
3. asan-allow row `ip_cache` (asan-allow.txt:9) was keyed to line 498; S5 moved the allocation to :499 and the ip_cache group failed with an UNALLOWED leak. Fixed by 16ead702 (row follows the line); the allow-row line key is fragile (every move of a keyed line breaks the row).
4. Load slips (D-19005): the light count-unsafe run started at 1-minute load 21.03 and the release build for part 2 at 20.99, both without waiting; GPe then waited about 2 minutes. No timeout occurred in any run; no load timeout is claimed.

## Denied commands
- Runner 88-G1 (intermediate check 1): `cd /Users/amartins/Desktop/1um/rusty-transmission/target/wt/A88-gate && uptime > ci-logs/ci-A88i1.load && nohup sh -c 'COMPOSE_PROJECT_NAME=swa scripts/ci.sh; echo $? > ci-logs/ci-A88i1.log.rc' > ci-logs/ci-A88i1.log 2>&1 &` (not retried).
