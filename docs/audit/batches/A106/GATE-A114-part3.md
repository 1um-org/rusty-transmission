# A106 gate part 3 (A114, gate worker 114-G4): loops and signal parity

Gated head 0ba2ba9a9, branch A106-G4 (created from 0ba2ba9a9 on the COORD's instruction: A106-E2 c2162c1dd is not an ancestor), worktree target/wt/A106-E2, slot heavyA3. Build: `cargo test -p libtransmission -p daemon --no-run` in the dev container (rc 0, ci-logs/build-A114g2.log). Containers swa-a114-g4-build/-hl/-loops, removed. Load = host `uptime` 1-min figure (files ci-logs/load-hl-A114g2.txt, load-loops-A114g2.txt; the "end" loads are the container-view figures printed by the scripts). Disk free 121 GiB before, 113 GiB after.

Scripts: docs/audit/batches/C100/hang-loop.sh and loops.sh (from fbf921276, 16e0f9d4 form, committed here) and the new docs/audit/batches/A106/hang-loop-a106.sh (the C100 standard set split 60 serial + 30 parallel, plus the A106 modules, each 6 serial + 3 parallel; a run with rc 0 but no passing test is flagged zerotests).

| # | Run | Command | Result vs C100 | Log | Load start/end | Disk |
|---|---|---|---|---|---|---|
| 1a | hang loops, standard set | hang-loop-a106.sh, HL_OUT=ci-logs/hang-A114g2 | 90/90 rc 0 (C100 90/90), 0 hang | hang-A114g2/summary.txt, runs.log, .rc | 3.80 / 1.16 (container view) | 121 GiB |
| 1b | A106 close-path and timer tests (bug99 (incl. web_fetch), bug100, bug102, bug102b, bug109, bug112, bug95, bug98 (incl. panic_regress), bug103, timer_test (whole module), hk46_regress) | same script, 9 runs each | 99/99 rc 0, 0 hang | same | same | |
| 1c | the nine tr_torrentNew-off-session-thread modules (J1-run-plan.md section 3): bug54_regress, c30_tor_regress, resume_test, rw15c_regress, phase6_regress, rw22_regress, uns18_regress, rs07b_sitename_golden + rs07b_trackerstats_golden, bug85_regress | same, 9 runs each | 8 modules 72/72 rc 0; rw15c_regress: first 9 runs used a wrong filter (tests::rw15c_regress, 0 tests; "wrong filter, not used"; logs ci-logs/hang-A114g2/ rows s4_rw15c). CORRECTION: the module is compiled nested in rw15b_regress.rs:528-529 (#[path]), test path tests::rw15b_regress::rw15c_regress::. Re-run with that filter (script filter fixed): 9/9 rc 0, 3 tests passed per run, ~36 s each, no hang; log ci-logs/hang-A114g2-rw15c/runs.log, .stdout, .rc, load 3.00 at start. So 9/9 modules pass | same | same | |
| 2a | daemon loops 390 | loops.sh TAG=A114g2 (100 serial + 30 parallel x 3 binaries) | 389/390 rc 0 (C100 390/390). FAILURE: serial run=72, rw31e_daemon, rc 101, 2 failed (rw31e_rpc_session_close_exits_zero: `d.wait(30)` returned None, daemon did not exit within 30 s after session-close (left None, right Some(0)), rw31e_daemon.rs:181; rw31e_sighup_reopens_log_file: timeout waiting for reload message, :108). 4 passed in 31.57 s. Not re-run | hang-A114g2-daemon.log, hang-A114g2-daemon-fail-serial-72-rw31e_daemon-c.log, .rc | 3.27 / container 0.28 | |
| 2b | race 500 | rw31e_session_close_racing_sigterm, RW31E_RACE_ROUNDS=500 | ok, 495.45 s, rc 0 (C100: 463 s) | race-A114g2.log | container 0.28 / 0.15 | |
| 2c | close 300 | rw31e_session_close_always_answers_200, RW31E_CLOSE_ROUNDS=300 | ok, 344.71 s, rc 0 (C100: 337 s) | close-A114g2.log | 0.15 / 0.41 | |
| 2d | W22 50/50 | rw31d_session_close_reply_is_flushed_before_the_server_is_freed, RW31D_CLOSE_ROUNDS=50 | ok, 1 passed, 47.42 s, rc 0 | w22-A114g2.log, .rc | 0.41 / 0.26 | 113 GiB |
| 3 | signal parity | docs/audit/batches/C87/sigparity.sh | NOT RUN (see below) | - | - | |

Signal parity not run: C87/sigparity.sh runs `for`/`seq` loops and `sleep` on the host and names its containers swc-c87sig-*, both outside this task's rules (no host shell loops of any kind; Docker names swa-a114 only). Not worked around; the COORD decides (a container-side copy with swa-a114 names, or a rule exception).

Findings:
1. rw31e_daemon failed once in 130 runs of that binary (serial 72, load low, container load 1.0): the daemon did not exit within 30 s after RPC session-close (second failing test of the same run: SIGHUP log reopen timeout, likely the same stall of the daemon process). No such failure in C100 (130/130). Candidate cause: the A106 close path (a daemon close or session-close hang under this cell's change). Needs the COORD's decision; no re-run done.
2. (Withdrawn: rw15c_regress.rs is compiled, nested in rw15b_regress.rs; see run 1c.)
3. The harness backgrounded my `docker wait` after 180 s several times; each was re-issued, no job ran twice.
