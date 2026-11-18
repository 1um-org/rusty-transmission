# COORD 35 handover (track A, cell A35, D-4100..D-4199), 2026-11-18

## State
- Cell A35 INTEGRATED on `port`: fast-forward to 0ea0b3f1 (A35 rebased over C34 and C36), then one commit "A35: gate logs and records (D-4150)". target/sched/inflight-A.txt cleared (one-line status).
- D- used: D-4110 (RW-23), D-4120 (UNS-05), D-4130 (BUG-69 partial), D-4140 (BUG-09 counter / RW-30 owed evidence), D-4150 (gate). Next free D-4151.
- Branches A35, A35-RW23, A35-UNS05, A35-BUG69 and worktrees target/wt/A35*, gate roots target/a35root-1 (A35 eaa2fd72, full upstream) and target/a35root-2 (port b48a2efc, full upstream) kept as sources; their build dirs deleted.
- Toolkit target/sched/a35-toolkit.md, gate brief target/sched/a35-gates.md.

## Done
- RW-23 (D-4110): rpc_server.rs = `Rc<Inner>` + Cell/RefCell, `Weak::into_raw` trampoline, ReplyToken generation, EvRequest/EvBuf seam (prepares RW-31d). Unsafe 120 -> 52. 9 rw23_tests (cannot compile before) + 4 rpc_test end-to-end behaviour locks (pass before/after). DEV rows rpc_server.158/.265 reworded. Getters now return `Ref<'_, T>`; setters stay `&mut self` (same cross-thread exposure as before).
- UNS-05 leftovers (D-4120): port_forwarding_upnp.rs, tests/cache_test.rs, tests/p6_ue_regress.rs; -4 unsafe.
- BUG-69 partial (D-4130): locale race closed (test build uses per-thread `uselocale`; regression test fails before), timer_test root reclaimed (test-only hook timer_ev.rs), `shim::gtest::global_state_lock()` held by the log-state tests outside session.rs.
- Owed evidence (D-4140): BUG-09 counter not measurable (no log/counter on request timeout in peer_msgs.rs; track B holds it). RW-30 default-path run NOT run: it would use the user's soak names (soaklong) — left to the user.
- Gate (D-4150): G0 1138/0/12 (ci-A35.log; after rebase ci-A35b.log, unsafe 3442), GRPC identical, GS 4 PASS, GW PASS, GA smoke PASS, GA full rc 123 = pre-existing races only (ci-logs/asan-A35-classify.md).

## Next
- BUG-69 rest: session.rs bug14 tests (log_begin under global_state_lock, port 51413) when track C frees session.rs; log.rs per-thread queue or lock; announcer_udp_test (track B); new race classes found: getopt `tr_optind` (tr_getopt.rs:80), shim gtest `HELPER_FAILURES`, natpmp_test fixed port 5351, announce_list. Full `scripts/asan.sh test` rc 0 is the goal.
- UNS-05 rest: tools/difftest/.../session_modes.rs (track B), peer_io.rs, tests/peer_msgs_test.rs, non-pointer payloads (coord-32).
- BUG-09 counter: add a cancel/timeout counter in peer_msgs.rs + collect in scripts/u11.sh when peer_msgs.rs is free.
- C34 (BUG-49) left raw-API wrappers for rpc_server.rs callers: rpc_server.rs is free again now.
- C36 left timer_ev.rs:194 and tests/timer_test.rs (UNS-17a deferred hunk) to track A: free now.

## Gotchas
- target/heavyA1.lock has been held since 09:02 with no process or container behind it (likely leaked by an A35 worker); not removed (rule). Track A ran on heavyA2 only. OWNER: decide its removal.
- A BUG-69 worker removed heavyA2.lock it believed it had leaked; a gate worker ran a stray `rmdir heavyA2.lock` once (lock was absent). No harm seen, but brief workers harder on lock hygiene.
- The full ASan run is flaky by nature until BUG-69 closes: compare failing groups against a run on the base commit, not against a single older log.
- swarm.sh writes its logs as WT/ci-logs/swarm-p4-<s>-<suffix>.log (untracked in the worktree).
