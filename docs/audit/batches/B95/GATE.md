# B95 gate (COORD 96, track B)

Cell B95 (COORD 96): units BUG-89, HK-31, HK-32, HK-32b, HK-33. Base B95-base 66abd5ca (= C90g c4fc9827 + rw31e_daemon.rs at C87g 2bc4c1f0, gate-only, OWNER). Gated heads: 46e2b1f6 (first), f66788dc (code 16a2ed20, after HK-33). The code diff from 46e2b1f6 to f66788dc is crates/utils/tests/rw24_remote_golden.rs only, so the loops, GRPC, GS and sigparity runs on 46e2b1f6 stay valid (OWNER ruling). Load lines: ci-logs/B95g-load.txt, ci-logs/B95g2-load.txt.

| Gate item | Result | Log | Load (1 min) start/end |
|---|---|---|---|
| Pre-checks on f66788dc | fmt rc 0, devcheck rc 0, count-unsafe 1813, clippy -D warnings clean | ci-logs/B95g2-build.log, ci-logs/count-unsafe-B95g2.log | 2.60 / 2.71 |
| G0 on 46e2b1f6 | CI passed, 2133 passed / 0 failed / 13 ignored | ci-logs/ci-B95g.log | 4.51 / 5.49 |
| G0 on f66788dc | CI passed, 2134 passed / 0 failed / 13 ignored = C90g 2132/0/13 + bug89_session_close_in_startup_gap_stops_daemon + norm_port_only_in_port_context; test-names missing 0 | ci-logs/ci-B95g2.log, ci-logs/test-names-B95g2.log | 2.71 / 5.11 |
| Unsafe | 1813 = production 1160 + tests 653 vs C90g 1812 (1164/648): production -4 (daemon.rs -1, session.rs -3, BUG-89), tests +5 (handshake_test.rs +2 HK-32, rw31c_peer_io.rs +3 HK-32b) | ci-logs/count-unsafe-B95g2.log | - |
| Full ASan on 46e2b1f6 | rc 123, FINDING: pkg:utils golden_list_json failed (see Findings); not re-run as a pass on this head | ci-logs/asan-B95g-full.log, ci-logs/asan-fail-pkg_utils-20261121T192139Z.txt | 5.04 / 7.26 |
| Full ASan on f66788dc | rc 0, 203 groups = C90g | ci-logs/asan-B95g2-full.log, ci-logs/asan-B95g2-full.log.rc | 5.11 / 4.83 |
| Loop lib on 46e2b1f6 | 90 runs, 0 fail, 0 hang | ci-logs/hang-B95g-lib.log | 10.92 / 17.03 (all loops) |
| Loop daemon on 46e2b1f6 | 520 runs (100 serial + 30 parallel x 4 binaries; the C87 390 = first three binaries), 0 fail, 0 hang | ci-logs/hang-B95g-daemon.log | as above |
| Race on 46e2b1f6 | 500 runs, rc 0 | ci-logs/race-B95g.log | as above |
| Close on 46e2b1f6 | 300 runs, rc 0, 0 lost | ci-logs/close-B95g.log | as above |
| Sigparity on 46e2b1f6 | rc 1 "DIFF present" in hup/int/term/term2, only the known 6 startup stdout lines (24 lines, D-9305) = base | ci-logs/sigparity-B95g.log, ci-logs/sigparity-B95g.rc | 17.14 / 15.69 |
| GRPC on 46e2b1f6 | rc 0, 2944 requests, 2701 identical, 243 differing, 29 classes, 0 changed rows vs grpc-C90g-results.json | ci-logs/grpc-B95g.log, ci-logs/grpc-B95g.rc, ci-logs/grpc-B95g-results.json | 16.70 / 18.70 |
| GS 52 | GS on 46e2b1f6: 52/52 PASS, per-scenario RESULT lines equal to base gs-B89-summary.log (diff empty), load 16.92 start / 4.33 end, log gs-B95g-summary.log | ci-logs/gs-B95g-summary.log | 16.92 / 4.33 |

The loop harness is hang-B95g.sh (ci-logs/hang-B95g.sh): the C87 harness, only log names, binary hashes and the added bug89_daemon binary changed. No hang-B95g-*-fail-* files exist (no failing run).

## Unsafe 1813
Production 1164 -> 1160 (-4): daemon.rs -1, session.rs -3 (BUG-89). Tests 648 -> 653 (+5): handshake_test.rs +2 (HK-32), rw31c_peer_io.rs +3 (HK-32b).

## Findings
- HK-33 (D-10250), Full ASan on 46e2b1f6: pkg:utils golden_list_json failed. Cause: the plain substring port replace in rw24_remote_golden.rs hit hashString digits (port 3456 inside "abcdef0123456789"). Fixed in HK-33 (head f66788dc, norm_port_only_in_port_context); full ASan on f66788dc is rc 0, 203 groups. The 46e2b1f6 run was not re-run as a pass.
- GS start was delayed by load above 20 from other tracks (D-19005); the load file shows 21.93 at the point GS was to start.

## Slips (for the user's list)
- The HK-32b worker typed an `until` loop in the shell once (stopped at once, no effect).
- The HK-32b review-fix worker released target/heavyB4.lock itself (COORD's slot, no harm).
- GS runner started the driver with nohup on the host (forbidden form; the run completed, nothing lost).
- The B86/B89 landing worker's first zsh step-a/cmp passed the path list unsplit (empty diffs); redone with explicit paths.

## Verdict
PASSED (with the HK-33 finding fixed).
