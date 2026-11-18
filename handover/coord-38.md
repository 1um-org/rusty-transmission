# COORD 38 handover (track A, cell A38, D-4400..D-4499), 2026-11-18

## State
- Cell A38 INTEGRATED on `port`: fast-forward 28be2fb8 -> 94028bad (port had not moved). target/sched/inflight-A.txt cleared (one-line status).
- D- used: D-4400 (checkpoint docker-ci), D-4410 (BUG-69 rest), D-4420 (UNS-17a timer hunk), D-4450 (gate). Next free D-4451.
- Branches A38, A38-LOG, A38-GT, A38-TIMER and worktrees target/wt/A38*, target/wt/A38-dci, gate roots target/a38root-base and target/a38root-head (full upstream) kept as sources; all their build dirs deleted.
- Toolkit target/sched/a38-toolkit.md, docker-ci brief target/sched/a38-dci-brief.md.

## Done
- Checkpoint docker-ci on port 28be2fb8 (covers C34, C36, A35): DOCKER-CI PASS arm64 + amd64 (ci-logs/docker-ci-checkpoint-28be2fb8.log; commit 9d6a3a3a).
- BUG-69 (45ee52ed LOG, 244372ed GT): global_state_lock in torrents_test invalidArgsAreLogged and rpc_server set_password test; guard test log_state_lock_guard_tests (scans test sources for unlocked log-state tests); natpmp gateway bind retry (10 s); getopt tests serialised (tr_optind); gtest helper failures owned per test; announce_list leaf lock around quark interning. log.rs needed no change.
- UNS-17a timer hunk (d1a464e9): tests/timer_test.rs unsafe 16 -> 2; timer_ev.rs:194 was already a struct literal (timer_ev.003).
- Gate: G0 ci-logs/ci-A38.log 1142/0/12, unsafe 3442 -> 3428, devcheck 0; GA full failing tests 8 (base) -> 2 (head), ci-logs/asan-A38-compare.md.

## Next
- BUG-69 rest: session.rs bug14 tests under global_state_lock (both remaining GA failures: torrents_test invalidArgsAreLogged is a victim of them; corrupt_settings_json_is_logged_and_kept_as_bad) and port 51413 (track C file); tests/announcer_udp_test.rs and tests/test_fixtures.rs:1084 TearDown frees the log queue without the lock (track B); natpmp 5351 AddrInUse root cause unknown (retry only).
- NEW production race: quark.rs `tr_quark_new` reads the length and pushes later, not under one lock: concurrent interners can get each other's quark (seen as wrong announce URLs). announce_list.rs has a leaf lock as mitigation; the real fix (one `my_runtime` lock over lookup + len + push) belongs to whoever holds quark.rs (track B V group). Worth its own BUG unit.
- UNS-17a rest: lpd info_hash_str (session.rs), announcer_udp Mediator sendto (BUG-43b rest).
- Older owed items from coord-35.md (BUG-09 counter, RW-30 default-path) unchanged.

## Gotchas
- Disk is the bottleneck: 12 GiB free mid-cell; only deleting all fixer build dirs reached 22 GiB. Delete fixer build dirs as soon as their commit is accepted.
- Host devcheck in a fresh worktree reports e-locator findings because upstream/ is empty: run it in docker with upstream mounted (G0 does).
- target/heavyA1.lock still stale (left alone).
- The A38 base GA run reported 77 groups in its header, the head run 129; failing-test counts are still comparable per test name (asan-A38-compare.md).
