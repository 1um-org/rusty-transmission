# C77 rebase round 2 review (C61 onto port 781c5593)

Reviewer: opus rebase reviewer, round 2. Read-only. Old head f562b498 (base 35e0e9e1); rebased head f0d27499, code head 8d83d8d0.

**Verdict: ACCEPT.** No required fixes.

## (1) range-diff `35e0e9e1..f562b498` vs `781c5593..f0d27499`: PASS
- 47 of 47 old commits matched 1:1, same order. 45 are `=` (patch identical).
- 2 are `!`: 59e7426d -> 8178004c (RW-31a/b records) and 0557d19a -> eb8dabc8 (RW-25 records). In both, the only change is a context line in DECISIONS.md: port's new D-19008 row now sits above C61's appended D-6710/D-6720/D-6730. The added lines are unchanged.
- One new commit, f0d27499: the round-2 record and logs only.

## (2) rpc_server.rs / session.rs on 8d83d8d0 = port 781c5593 + C61 hunks: PASS
- Textual check, both directions:
  - C61's +/- lines for `35e0e9e1..f562b498` equal those for `781c5593..8d83d8d0`.
  - A75's +/- lines for `35e0e9e1..781c5593` equal those for `f562b498..8d83d8d0`.
  - This holds for rpc_server.rs, session.rs, peer_mgr.rs, tests/mod.rs, rw15b/bug80b/rw15c/rw18_regress.rs and PLAN-units-rewrites.md.
  - Repeated for every file C61 touched: the same file set, and no file's hunks differ.
- Semantic check of the interactions:
  - RW-18 helpers (`udp_core_rebuild_port`, `dht_create_args`, `apply_verify_and_bandwidth`, `rebind_listener`, ...):
    - They only read `udp_core_.is_none()`, `udpPort()` and `socket4()/socket6()`. None of these changed in C61.
    - The udp core rebuild still calls `tr_session__tr_udp_core::new(this, port)` and the lpd site still calls `<dyn tr_lpd>::create(..., ev_base)`. The signatures are unchanged; C61 changed only their internals (FdWatch).
    - Assigning `udp_core_ = Some(new)` drops the old core's FdWatch on the session thread. `Bridge::remove_source` -> `wait_not_running` waits only when the running callback is on another thread (`t != me`), so there is no self-deadlock. setSettings is never reached from inside a udp or lpd FdWatch callback.
    - The order (build the new core, then drop the old one) is the same as before the rebase and the same as upstream's `make_unique` assignment.
  - BUG-80b `debug_assert_session_thread`:
    - It guards `SessionWeak`, `Inner::weak()`, `ReplyToken::server()`, the gencb trampoline and the retry-timer closure.
    - Under C61, timer closures fire from `Bridge::on_timeout` -> `fire` -> `EvTimer::handleTimer`. FdWatch closures fire from `Bridge::on_poll` -> `dispatch_ready`. Both are libevent callbacks of the session's event_base, so they run on the session thread. The bridge spawns no thread (no `thread::spawn` in timer_ev.rs), so the assert holds.
    - The udp and lpd callbacks never reach the rpc server's Weak.
  - C61's rpc_server change (`isIPAddressWithOptionalPort` -> `crate::net::parse_sockaddr_port`, now `pub(crate)`) does not overlap A75's GencbArg/SessionWeak code.
- Supporting evidence (worker's, committed in f0d27499):
  - Container build, clippy `-D warnings` and fmt: rc 0.
  - Module tests (rpc_server, session, timer_test, bug80b, rw15b/c, rw18): 83 passed, 0 failed, 2 ignored (the upstream DISABLED tests).

## (3) DECISIONS.md: PASS
- 0 conflict markers on 8d83d8d0 and f0d27499. Also 0 in PLAN-units-rewrites.md.
- D/PD ids:
  - Counts: port 739, f562b498 738, new 746.
  - The union of the old two sets is 746 and equals the new set: no id lost, none added beyond the union.
  - 0 duplicate ids.
- Every line of both parents' DECISIONS.md is present in the new file (`comm` against the union is empty).

## (4) No test lost: PASS (independent method)
- Method: my own scanner, not the worker's.
  - Reads every non-vendor `crates/` and `tools/` `.rs` blob through `git cat-file --batch`.
  - Drops `//` comment lines, then matches with multi-line regexes: `#[test]`/`#[tokio::test]` with stacked attributes and qualifiers up to `fn name`, and `TEST!/TEST_F!/TEST_P!(Suite, name`.
  - Compares multisets keyed by bare name and by (path, name).
- Counts: port 781c5593 = 1416; f562b498 = 1433; 35e0e9e1 = 1408; 8d83d8d0 = 1441, which is exactly 1416 + 25.
- The worker's counts are each +9 because its pattern is wider. The deltas agree with its 1425/1442/1450.
- Bare names missing on 8d83d8d0: 0 vs port, 0 vs f562b498.
- Path move: `sigfd_is_closed_once` moved from daemon.rs to daemon_posix.rs. This is RW-25's own move, already present on f562b498, and the test is still there.
- Script: /private/tmp/claude-501/-Users-amartins-Desktop-1um-rusty-transmission/cf59c969-0bc0-433a-bddc-4fd43cb99450/scratchpad/tn.py

## Notes (non-blocking)
- `ci-logs/C77-*` gate logs at 5eb69c78/8d83d8d0 are replays of runs made before the rebase. The round-2 evidence on the rebased head is only the build/clippy/fmt run and the module-test subset. The step-3 full gate must run on the rebased head, as D-8300 plans.
