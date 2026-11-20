# A82 gate, rebased head (branch A82 head 5261202b = A82 rebased onto port f670ddf4, which carries C61)
Date 2026-11-20, GATE RUNNER 82-G3, COORD 82, D-642 re-run of G0 and full ASan after the rebase. Heavy slot heavyA3 (taken before the first run, released after the last job ended; heavyA2 untouched). No code change, no merge or rebase. upstream/ copied without its .git; worktree status clean; disk 77 GiB free at start.

## Load (ci-logs/A82r-load.txt)
- Waited in the foreground for 1-minute load < 20 before each run (D-19005, 30 minute limit).
- Prechecks: start 12:36 load 62.11, end 12:36 load 66.51 (started at the 30-minute limit, load not ours).
- G0: start 13:06 load 30.15, end 13:22 load 18.25 (started at the 30-minute limit).
- Full ASan: start 13:22 load 18.25, end 13:27 load 17.35.

## Prechecks (ci-logs/A82r-prechecks.log, ci-logs/A82r-linecheck.log)
- `cargo fmt --all --check` rc 0; devcheck rc 0 (1810 DEV rows, active 1521, findings 0).
- line-check: the bare `line-check` binary is not on the dev image PATH (rc 127 in the prechecks log); re-run as `cargo run -q -p line-check -- --upstream upstream crates/libtransmission/src/peer_mgr.rs` via scripts/dev.sh: OK (2 sections, 3579 lines), rc 0 (A82r-linecheck.log). G0 step [e] also runs it.

## G0 (ci-logs/ci-A82r.log, .rc 0, "CI PASSED")
- Sum over all 66 `test result:` lines: 1560 passed / 0 failed / 12 ignored. Base ci-logs/ci-C77r4.log (66 lines): 1555 / 0 / 12. Expected 1555 + 5 (rw15e) = 1560. Matches.
- New names: the 5 rw15e tests (tests::rw15b_regress::rw15e_regress::SessionTest_rw15e_bandwidth_done_signal_before_reconnect_close, ..._bandwidth_upkeep_per_torrent_in_list_order, ..._rechoke_per_torrent_interleave, ..._rechoke_seed_limit_stop_before_choke, ..._reconnect_close_before_new_connections).
- Base `... ok` names missing by string: 2, both stdout/stderr interleaving, each has its own bare `ok` line right after (checked in ci-A82r.log): remote::tests::missing_tr_auth_exits_with_failure (line 1898-1901, "TR_AUTH ... not set"), rw06_golden_custom_converter_registry (line 1188, "ERROR: No serializer registered" text). No name without a result; no direct run needed. No FAILED or panicked lines.

## Full ASan (ci-logs/asan-A82r-full.log, .rc 0)
- rc 0. 164 groups (base ci-logs/asan-C77r4-full.log: 164). Per-group name/rc/verdict identical to base for all 164 (diff empty; includes the known tests::quark_test rc=1 LEAK-EXIT+LEAK(harness) verdict, same as base). rw15e runs inside rw15b_regress.

## Unsafe (ci-logs/unsafe-A82r.log)
- TOTAL unsafe=1752, SAFETY=1805. Base (port f670ddf4, ci-logs/unsafe-C77r4.log) 1741 / 1795. Delta +11.
- Per-file diff vs base: crates/libtransmission/src/peer_mgr.rs 204 -> 202 unsafe (SAFETY 207 -> 204); new crates/libtransmission/src/tests/rw15e_regress.rs +13 unsafe (+13 SAFETY). No other file differs.

## Findings
- None. No failures, no re-runs, no timeouts.

## Denials
- None.
