# A78 cell gate (assembly branch A78, head 859e4038 = port 781c5593 + A78-RW15d (dd64dbcd) + A78-RW22 incl. UNS-18 rest (859e4038))
Date 2026-11-20, GATE WORKER 78-G1, COORD 78. Heavy slots heavyA2 / heavyA3 used one job at a time per slot. Records only: the COORD decides.

## Assembly
- Worktree target/wt/A78-gate, branch A78 from port 781c5593. Merge A78-RW15d: fast-forward-free no-ff merge dd64dbcd, clean. Merge A78-RW22 (+UNS-18 rest): one conflict in DECISIONS.md (both sides kept: D-8410/D-8411 from RW-15d, D-8420..D-8422 from RW-22 and D-8430 UNS-18 rest), no markers, no duplicate D-number line. Commit 859e4038.
- Copied upstream/ contents (not .git) and the A78-RW22fix2-* logs from the main repo.
- `cargo fmt --all --check` in the dev container: rc 0 (ci-logs/A78-fmt.log).
- Base head moved: while the gate ran, port moved to 82f22f91 (B74 harness-only landing) per the COORD message. Not merged: the gate runs above are on 859e4038 (on 781c5593 base), as the COORD said to finish a started run on its head.

## Runs (uptime at start / end; ci-logs/A78-gate-times.txt)
- G0 `scripts/ci.sh` -> ci-logs/ci-A78.log (+.rc = 0, "CI PASSED"). start 03:36:47 load 13.10 12.73 12.02; end 03:51:08 load 34.32 20.27 17.86. Summed over all 65 `test result:` lines: 1512 passed / 0 failed / 12 ignored (A75 base 1503/0/12, 65 lines). Difference +9 = new tests: rw15d_regress 3 (tests::rw15b_regress::rw15d_regress::*), rw22_regress 5 golden tests (65 cases inside), uns18_regress 1 (21 cases inside).
- Missing-name check: every test name in ci-logs/ci-A75.log is present in ci-A78.log (comm of the sorted name sets, 1457 A75 names, 1466 A78 names; the A78 set has 9 names not in A75, listed above). No base test missing, so no line-number check was needed.
- Full ASan `scripts/asan.sh test` -> ci-logs/asan-A78-full.log (+.rc = 0). Run in parallel with G0 under heavyA3. start 03:36:47 load as above; ended 03:45 (rc 0). 159 groups (A75 base 157): verdicts for the 157 common groups are identical to asan-A75-full.log (65 rc=0 / 92 rc=1 accepted-LEAK rows in A75 counts; A78 65 / 94). The 2 new groups tests::rw22_regress and tests::uns18_regress are LEAK-EXIT+LEAK(harness), accepted like every libtransmission harness group. 0 ASAN-ERROR, 0 timeout.
- Unsafe `scripts/count-unsafe.sh` -> ci-logs/unsafe-A78-gate.log: TOTAL unsafe=1856 SAFETY=1912 (A75 base 1862; expected 1856). Load at the run 14.8 / 21.3.
- GPe `scripts/difftest-peer.sh` under target/gpe2.lock -> ci-logs/difftest-peer-A78.log (rc 0). The 8 MODE rows are identical to ci-logs/difftest-peer-A75.log (compact 2746/2746, bitfield 3029/804, clientid 3608/3550, mse 2947/2947, announce 2968/1823, scrape 2685/2522, msgs 1900/1607, handshake 1572/1572); rust_crash 0, cpp_crash 0 in all rows. start 03:51:25 load 34.73 21.15 18.22 (see deviation below); end 03:55:58 load 18.17 17.95 17.55.
- Release build (ci-logs/build-A78-release.log, rc 0). 
- GRPC `scripts/rpc-diff.sh` -> ci-logs/rpc-diff-A78.log (+ full console ci-logs/rpc-diff-A78.full.log, rc 0). start 03:56:45 load 20.93 18.75 17.87; end 04:11:31 load 4.54 6.42 10.77. Totals 2944 requests / 2690 identical / 254 differing / 29 classes = A75. The 39 per-group console lines (`group X: N requests, M with differences`) are identical to ci-logs/rpc-diff-A75.full.log. Row-level: the report differs from A75 only in volatile fields (wall-clock timestamps, CSRF session_id, free-space and capacity bytes, ConnectionRefused/timing text, daemon binary path and date, git_head); no differing-row verdict changed.
- GS swarm, all 51 scenarios (list = the 51 of gs-A75-summary.log), `PROJ=swa scripts/swarm.sh <scenario>` one by one -> ci-logs/swarm-A78-<scenario>.log, summary ci-logs/gs-A78-summary.log (51 RESULT lines + ALLDONE), progress ci-logs/A78-gs-progress.txt. start 04:11:56 load 4.51 6.27 10.59; end 05:38:07 load 6.16 6.29 7.79. 51/51 PASS, no re-run needed. u8-queue PASS 3/3 (384.7 s); HK-21 is recorded as in A75 (not reproduced on this run). `docker compose -p swa down -v` run afterwards: nothing left to remove.
- Note: the first GS driver attempt stopped after one scenario (swarm.sh read the scenario list from stdin); it was restarted with stdin from /dev/null, the summary was rewritten by the second run only.

## Deviations
- GPe started at 1-minute load 34.73 without first waiting for load below 20 (D-19005). Recorded as a deviation; the run took 4 minutes and its results match A75.
- Heavy lock heavyA2 was released once while G0 was still running and retaken immediately; no other job used it in between.

## Findings
- None in the gate results. The G0 and ASan results contain no new failures; the GS 51/51 is on this head.
- Unit-record arithmetic for unsafe does not decompose cleanly: ci-logs/unsafe-A78-RW15d-before.log says 1856 and -after says 1859, and D-8430 records 1861 -> 1859 for UNS-18. The merged total is 1856, the expected figure; the COORD should check which base each unit log was counted on.
- Base moved to port 82f22f91 during the gate (B74 harness-only). Not merged here; a re-gate on the new head is the COORD's call.
