# C97 gate part 2 (gate worker 97-G2, worktree C97-gate2, branch C97g2)

Gated head d88ae31f. Build: `cargo test --no-run -p libtransmission -p daemon` then `cargo build --release --locked -p daemon -p utils` in the dev container (rc 0, ci-logs/build-C97g2.log); free disk before the build 73 GiB. Load is `uptime` (1/5/15 minutes). All runs without SYS_PTRACE; containers swc-c97g2-* and project swc removed after use.

| # | Check | Command | Result | Log | Load start / end |
|---|---|---|---|---|---|
| 1 | W22 50/50 | `cargo test -p libtransmission --lib rw31d_session_close_reply_is_flushed_before_the_server_is_freed` with RW31D_CLOSE_ROUNDS=50, --test-threads=1 | ok, 1 passed, 0 ignored, 46.86 s, 0 lost (50/50). Test is not ignored. | C97g2-w22-rerun.log | 4.48 3.95 5.46 / 3.16 3.66 5.28 |
| 1 | rw31d_close_flush | `cargo test -p libtransmission --lib rw31d_close_flush` | ok, 1 passed, 0.97 s | C97g2-w22-rerun.log | same |
| 2 | hang loops | docs/audit/batches/C97/hang-loop.sh, default split, HL_INCLUDE_IGNORED unset | 90 runs, 0 pass-fail, 0 failures, 0 hangs; w22 10/10 ran (not ignored); rw13a 15/15 ok, no no-result | hang-C97g2/summary.txt, runs.log, C97g2-hl.stdout | 18.12 20.10 16.06 / 2.96 8.12 12.76 (container clock 23:44Z to 00:21Z) |
| 3 | daemon loops | ci-logs/C97g2-loops.sh (C87 form): 100 serial + 30 parallel iterations x 3 binaries (daemon lib 8 tests, rw25_daemon 7, rw31e_daemon 6) | 390 runs, 0 hangs, 0 failures, rc 0 on all (00:22Z to 01:41Z) | hang-C97g2-daemon.log | 2.85 7.51 12.35 / 5.15 9.21 11.36 (whole step incl. race and close) |
| 3 | race | rw31e_session_close_racing_sigterm, RW31E_RACE_ROUNDS=500 | ok, 486.62 s, rc 0 | race-C97g2.log | container 1.44 / 0.31 |
| 3 | close regression | rw31e_session_close_always_answers_200, RW31E_CLOSE_ROUNDS=300 | ok, 336.84 s, rc 0, 0 lost | close-C97g2.log | container 0.31 / 1.36 |
| 4 | GRPC | scripts/rpc-diff.sh (PROFILE release) | rc 0; 2944 requests, 2701 identical, 243 differing, 29 classes = phase-1 figures exactly. Row-level compare against grpc-C90g-results.json (C90): the 243 differing rows are the same set; one row differs only in volatile content (hang-alt_speed_time_end-1.0004.session_stats-after: seconds_active 13 vs 14 in the Rust response). No HTTP-level row changed; no DEVIATIONS row needed. | grpc-C97g2.log, .rc, grpc-C97g2-results.json | 5.14 9.14 11.33 / 5.89 6.71 8.21 |
| 5 | GS | `PROJ=swc scripts/swarm.sh <all 52 names from "swarm.sh list">` | rc 0, 52/52 status=PASS | gs-C97g2.log, .rc, C97g2-swarm/*.json (machine results) | 4.67 6.32 8.02 / 2.75 3.55 5.44 |
| 6 | signal parity | docs/audit/batches/C87/sigparity.sh (from port), SKIP_BUILD=1 | verdict DIFF in all 4 cases (hup, int, term, term2); the only differing log lines are the same 6 port startup stdout lines per case (tracker-cert notice 3 lines, 2 whitelist lines, Serving RPC), no other line or fact differs; same as C87 | sigparity-C97g2.log, .rc | 4.92 3.97 5.54 / 4.37 3.91 5.47 |

Findings and notes:
1. The first W22 and close_flush run (ci-logs/C97g2-w22.log, load 34.93 22.22 16.32 at start, above 20) also passed (W22 45.95 s ok, close_flush 0.84 s ok). It was re-run at load 4.5 as the brief requires; both passed. No failure at any point.
2. Step 1 start load of the first run was above 20 (other tracks); every other run started below 20 (step 2 started at 18.12).
3. Step 3 script is a scratch reconstruction of the C87 launch form (the C87 hang-c87*.sh were not on port); it runs each test binary with `timeout 900`, rc 124 would be a hang.
4. scripts/swarm.sh overwrites tracked ci-logs/swarm-p4-*.log; these were restored with git checkout BEFORE I had copied the per-scenario logs (my slip), so the per-scenario text logs are not kept; evidence kept is gs-C97g2.log (52 RESULT lines, all PASS) and the per-scenario JSON results in C97g2-swarm/ (target/swarm/out). Tracked ci-logs/rpc-diff-p4.log and rpc-diff-p4-results.json restored (results copied to grpc-C97g2-results.json first).
