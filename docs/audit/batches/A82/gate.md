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
