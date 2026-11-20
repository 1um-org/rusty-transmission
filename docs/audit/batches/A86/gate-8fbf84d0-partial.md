# A86 gate, partial (branch A86 head 8fbf84d0 = A86 rebased on port 46957d4b)
Date 2026-11-20, GATE RUNNER 86-G1, COORD 86. Stopped after G0 per D-19035 (gate moves to a new head stacked on C84f). No code change. upstream/ copied with rsync --exclude=.git; disk 71 GiB free at start (>= 20). Heavy slot heavyA2 taken, released at the end.

## Load (ci-logs/A86-load.txt)
- Prechecks 19:37 load 16.4. G0 start 19:37 load 16.59 (below 20), end 19:53 load 16.54.

## Prechecks (ci-logs/A86-prechecks.log)
- cargo fmt --all --check rc 0. devcheck (python3 -I tools/devcheck/devcheck.py .) rc 0.

## G0 (ci-logs/ci-A86.log, .rc 0, "CI PASSED")
- 66 `test result:` lines, all well-formed (no split line this time). Sum 1665 passed / 0 failed / 12 ignored. Base ci-logs/ci-A85.log 1661/0/12; delta +4.
- New names (4): tests::rw15b_regress::rw15f_regress::SessionTest_rw15f_* (incl. reconnect_bad_peers_closed_before_swarm_limit, swarm_stats_active_by_direction), all ok. rw15e golden tests (5 names) pass.
- Base names missing: 0. test-names.py --base reports 1 "MISSING" (tr-crcany-sys crc32c_check_value) and 2 NOT-OK (shim::strings::write_tests::*): all artefacts of stderr interleaving; crc32c_check_value is `ok` in both logs (A85 log has the "Running" header split, so the binary key differs), the two write_tests names are the known interleaved set. No FAILED or panicked lines. test-names.py per-binary check shows libtransmission 1447 by tool vs 1449 by result line (same interleaving).
- rw15e_regress.rs diff fc926ba8..HEAD: 2 lines changed, `tr_peerMgrAddPex(tor, ...)` -> `tr_peerMgrAddPex(&*tor, ...)` (the `added` and `readded` lines): the D-697-listed lines only.

## Not run (per D-19035)
- Unsafe count, full ASan: not started.

## Findings
- None. Tracked ci-logs untouched by the gate (git status showed only new A86 files).

## Denials
- None. Foreground calls over 180 s are moved to the background by the harness; polled in < 170 s calls.
