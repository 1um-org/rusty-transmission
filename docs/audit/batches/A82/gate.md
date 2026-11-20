# A82 gate, part 1 (branch A82-RW15e head a37ec209 = cell head)
Date 2026-11-20, GATE RUNNER 82-G1b, COORD 82. Heavy slots heavyA2 (G0) and heavyA3 (full ASan), each released after its .rc existed. No code changed, no merge or rebase.

## Load and disk
- D-19005 wait: 1-minute load 57.76 at 10:36, still 59.39 at 11:05 (not our jobs). Started at the 30-minute limit, 11:05, load 54.63 48.21 51.34 (ci-logs/A82-load-start.txt).
- End 11:20 load 77.69 47.19 48.27 (ci-logs/A82-load-end.txt). Disk at start: 81 GiB free on /.

## Step 1: prechecks (ci-logs/A82-prechecks.log)
- `cargo fmt --all --check` rc 0; devcheck rc 0 (1807 DEV rows, active 1518, findings 0); line-check peer_mgr.rs rc 0 (2 sections, 3579 lines).

## Step 2: runs
- G0 `scripts/ci.sh` -> ci-logs/ci-A82.log, .rc 0, "CI PASSED".
- Full ASan `scripts/asan.sh test` -> ci-logs/asan-A82-full.log, .rc 0.

## G0 test results
- Sum over all 65 `test result:` lines: 1535 passed / 0 failed / 12 ignored. Base ci-logs/ci-A78f.log: 1530 / 0 / 12. Expected 1530 + 5 (rw15e) = 1535. Matches.
- New test names (rw15e_regress module, nested in tests::rw15b_regress): SessionTest_rw15e_bandwidth_done_signal_before_reconnect_close, SessionTest_rw15e_bandwidth_upkeep_per_torrent_in_list_order, SessionTest_rw15e_rechoke_per_torrent_interleave, SessionTest_rw15e_rechoke_seed_limit_stop_before_choke, SessionTest_rw15e_reconnect_close_before_new_connections.
- Base `... ok` names missing by string: 5, all stdout/stderr interleaving, each has its own bare `ok` line right after (checked): remote::tests::ratio_filter_parses_or_rejects (stderr "TR_AUTH ... not set"), rw26_golden_replace_one_node_and_longer_value, tests::scaffold_output_passes_checker, uns19_create_unknown_option_exits_1, uns19_daemon_unknown_option_exits_1 ("Running ..." text). The reverse effect puts three other names in the by-string "new" list (sigfd_is_closed_once, missing_tr_auth_exits_with_failure, rw06_golden_custom_converter_registry); they exist in base with interleaved lines. No name without a result; no direct runs needed. No FAILED or panicked lines.

## ASan
- rc 0. Groups: 164 (base asan-A78f-full.log: 164). Per-group verdicts (name, rc, verdict) identical to base for all 164 groups (diff empty). rw15e is not a separate group; it runs inside rw15b_regress.

## Unsafe (ci-logs/unsafe-A82.log, run in the A82-RW15e worktree)
- TOTAL unsafe=1831, SAFETY=1885 (base 1820 / 1875). Delta +11.
- Split by path (tests/, *_test.rs, *_regress.rs = test): production 1322 (base 1324), test 509 (base 496).
- Per-file: peer_mgr.rs 204 -> 202 unsafe (SAFETY 207 -> 204); new file crates/libtransmission/src/tests/rw15e_regress.rs +13 unsafe (+13 SAFETY). All other files unchanged. Note: the rw15e tests are in their own file rw15e_regress.rs (module under rw15b_regress), not inside rw15b_regress.rs.

## Findings
- None. No failures, no re-runs. Load was far above 20 throughout, but no timeout occurred.

## Denials
- None (the detached nohup launches were allowed).

# A82 cell gate, Part 2 (GRPC, GPe, GS)
Date 2026-11-20, GATE RUNNER 82-G2, COORD 82. Worktree target/wt/A82-RW15e, branch A82-RW15e, head a37ec209 (cell head). Heavy slot heavyA2 (one job at a time); GPe also under gpe2.lock. Records only: the COORD decides. Times and loads: ci-logs/A82-gate2-times.txt.

## Runs
- Release build `scripts/dev.sh cargo build --release -p daemon -p utils` -> ci-logs/build-A82-release.log (+.rc = 0).
- GRPC `scripts/rpc-diff.sh` -> ci-logs/rpc-diff-A82.log (copy of the script's rpc-diff-p4.log) + console ci-logs/rpc-diff-A82.full.log (+.rc = 0). Totals 2944 requests / 2690 identical / 254 differing / 29 classes = A78 base. The 39 `group X: N requests, M with differences` lines (and the dead= fields) are identical to ci-logs/rpc-diff-A78.full.log. The OK/DIFF verdict line of every request is identical to rpc-diff-A78.log (2690 OK). The peers and peersFrom rows (main.0579 torrent_get-field-peers, main.0581 torrent_get-field-peers_from, plus peers_connected, peers_getting_from_us, peers_sending_to_us, max_connected_peers, magnet-field-peers) are all OK, identical to A78. No difference to list. start 11:54:57 load 52.04 69.87 70.96 (waited 30 min from 11:24, load 35-100 throughout, then started per D-19005); end 12:16:35 load 71.89 58.91 58.77.
- GPe `scripts/difftest-peer.sh` -> ci-logs/difftest-peer-A82.log (+.rc = 0). The 8 MODE rows are identical to ci-logs/difftest-peer-A78.log (compact 2746/2746, bitfield 3029/804, clientid 3608/3550, mse 2947/2947, announce 2968/1823, scrape 2685/2522, msgs 1900/1607, handshake 1572/1572); rust_crash 0, cpp_crash 0 in all rows. start 12:49:15 load 83.24 80.35 73.67 (after a 30 min wait from 12:16 at load 56-100); end 12:54:28 load 103.27 89.40 79.18.
- GS: all 51 scenarios of ci-logs/gs-A78-summary.log, `PROJ=swa scripts/swarm.sh <scenario> < /dev/null` one by one (driver ci-logs/A82-gs-driver.sh, list ci-logs/A82-gs-scenarios.txt, progress ci-logs/A82-gs-progress.txt) -> ci-logs/swarm-A82-<scenario>.log, summary ci-logs/gs-A82-summary.log (51 RESULT lines + ALLDONE). 51/51 PASS, scenario/status/rounds/passed fields identical to gs-A78-summary.log (51/51). No failure, no re-run, no timeout. u8-queue PASS 3/3 (411.3 s; A78 384.7 s). start 13:08:49 load 20.44 56.34 73.82 (load fell to 18.7 at 13:08 and was 20.4 at the first scenario); per-scenario 1-minute load at scenario start ranged up to 37.69 (early scenarios), end 14:34:10 load 4.02 3.60 3.60. `docker compose -p swa down -v` afterwards: nothing left to remove.

## Deviations
- GRPC and GPe started at 1-minute load far above 20 (52 and 83) after the 30 minute wait of D-19005, because the machine stayed at load 35-100 from other tracks. Results match A78 exactly, so no load effect is visible. Locks heavyA2 and gpe2 were released while waiting for load and retaken for each run.
- The tracked ci-logs the scripts overwrite (rpc-diff-p4*, difftest-peer-p4.log, asan-p4.log, swarm-p4-*) were restored with `git checkout -- <path>`; the A82 copies are the swarm-A82-* / rpc-diff-A82* / difftest-peer-A82 files.

## Findings
- None. GRPC, GPe and GS equal the A78 base on every compared row.

## Verdict (COORD 82, D-8890)
PASS on a37ec209 (all gates) and on the rebased head 5261202b (G0 1560/0/12, full ASan rc 0; gate-rebased.md, as ruled by the OWNER after C61, D-642). Trace-log comparison: trace-diff.md (equal within noise). Slip: part 1 was committed on `port` as 33b1549b (D-8891).
