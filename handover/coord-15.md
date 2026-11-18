# COORD 15 handover (track B, cell TB15 closed)

State: cell TB15 integrated on `port` by fast-forward, tip 37311a0 (base 8e38621). Decisions D-2100..D-2105 (block D-2100..D-2199; next free D-2106). Unit docs `docs/audit/batches/TB15/*.md`. Worker toolkit `target/sched/tb15-toolkit.md`, gate brief `target/sched/tb15-gates.md`.

Done:
- Plan docs cae4e23 (D-2100): BUG-63, BUG-64 (PLAN-units-bugs.md), HK-14 (PLAN-units-hk.md), PLAN.md §7/§8 and HK count row.
- BUG-14 16d3d2c (+ records 7f210ec, D-2101): SESSION-B1, B14, B15, B16, B19, B20, B21 fixed. DEV session.563-568, stats.001-002; UPSTREAM_BUGS notes (all upstream-inherited). GR: 6 `bug14_tests` (in-module, session.rs/stats.rs), fail before / pass after (ci-logs/gr-TB15-BUG-14-*.log). B19 (event_new) untested: failure not injectable. count-unsafe session.rs 326 -> 328: two SAFETY helpers in the test-only module (exception in D-2101).
- BUG-63 5b965c0 (+ 9919f33, D-2102): cause = verify never started (fixture files written 1 byte/syscall finish in a later second than date_added; is_new_torrent_a_seed `mtime >= date_added`, same as upstream, skips the verify). Fix in tests/test_fixtures.rs: fixture mtimes 1 h ahead; 20 s limit unchanged. GR load run (8 concurrent, docker --cpus=1): before 5/8 timeouts, after 0/8. DEV test_fixtures.014, UB-test_fixtures-001 note.
- RW-30 7127b19 and HK-13 48bc403 (+ 5432847, D-2103/D-2104): soak.sh single engine by env (PROJ, SOAK_DIR, BIN_DIR, SOAK_OUT, tags, SOAK_TIMEOUT), soak-long.sh wrapper, compose by env (defaults render identical compose); HK-13 image binary + start-info + dirty/other-commit refusal, disk preflight (default need 6.08 GiB), 20 MiB log rotation, trimmed collect, clean only after collect and only its own PROJ. Tested with 300 s runs, PROJ=soakb15, never target/soak-long.
- Cell gates (D-2105): G0 ci-logs/ci-TB15.log PASS 960/0/12 (port 954/0/12), devcheck 0, unsafe 3786 (+2, above). GRPC ci-logs/rpc-diff-TB15.log identical to C14-uns-2 (2944/2692/252/28 classes). No docker-ci (OWNER).

Open / next:
- BUG-14 tail: B17 (session_test.rs blocklist loop calls tr_blocklistSetEnabled) and B18 (ASSERT tr_file_read in snapshot) wait until A11-BUG-17 (tests/session_test.rs) is on port.
- BUG-64 (torrent.rs, track A), HK-14 (vendor/, track C), BUG-24/25 (torrent.rs/peer_mgr.rs) still pending.
- BUG-63 side note: zeroTorrentInit writes 1 byte per syscall (RpcTest_idAsync ~4 s at 4 cpus, 15-17 s at 0.3 cpu); a buffered write would speed the suite (RS-17 candidate, not a bug).
- HK-13 gaps: shellcheck not installed (bash -n only); rotation tested offline only; the unit's 10-min run replaced by 300 s runs (D-2100).

Left in place: worktrees target/wt/TB15, TB15-BUG-14, TB15-BUG-63, TB15-RW-30 and their branches (merged; target/ build dirs several GB). TB15 has uncommitted modified ci-logs/rpc-diff-p4*.{log,json} and untracked build logs (gate script output). Main checkout: untracked ci-logs/rpc-build-TB15.out (failed first GRPC attempt). Scratch root for GRPC under the session scratchpad (tb15-root).

Gotchas:
- A fresh `git worktree add` leaves upstream/ empty: G0 works (mounts $MAIN/upstream), but rpc-diff (BUILD=1 and gen_corpus.py) does not. Build release in docker with the upstream mount, then run rpc-diff from a root that sees upstream (symlinks fail as bind mounts; copy tools/rpcdiff + binaries), or re-point upstream/.git as TB13 did.
- G0 and GRPC ran in parallel this time with no BUG-63 timeouts.
- target/soak-long holds the user's soak (pids from Nov 16): never touch it; test soak runs with their own PROJ and SOAK_DIR.
