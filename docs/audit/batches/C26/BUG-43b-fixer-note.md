# BUG-43b utils_ev part, fixer note (C26-PEER, D-3221)

Done. `EvOwned::new` and `EvOwned::reset` (the `evbase_/event_/evhttp_unique_ptr` handles in `utils_ev.rs`) are now `unsafe fn` with a `# Safety` contract (pointer is null or a live libevent object nothing else owns).

## Changed
- `utils_ev.rs`: `unsafe fn new/reset`, new safe `clear()` (= C++ `reset()` with no argument; the handle owns what it frees, so no contract), docs with a compile_fail doctest (safe call must not compile) and a passing doctest (`unsafe` call).
- Callers: every `new(ptr)` / `reset(ptr)` with a real pointer sits in an `unsafe` block under a `// SAFETY:` line: peer_io.rs (two reset), tr_udp.rs (two reset), tr_lpd.rs (new), session_thread.rs (two new), session.rs and timer_ev.rs and rpc_server.rs (already in unsafe blocks, SAFETY kept), tests/timer_test.rs, tests/announcer_udp_test.rs. The null cases (`new(null)` initialisers, `reset(null)`) use `Default::default()` / `clear()` instead of an unsafe call with a null (peer_io.rs two, tr_udp.rs several, session.rs, tr_lpd.rs, rpc_server.rs, timer_test.rs). Deviation from the plan text "each call in an unsafe block": the null forms need no unsafe, so they stay safe.
- tr_dht.rs does not call new/reset (no change, nothing to report).

## Evidence
- Regression test (type-level, compile_fail doctest): `utils_ev::evhelpers::EvOwned (line 95) - compile fail`.
  Before (`ci-logs/gr-C26-BUG-43b-before.log`, new/reset temporarily safe): `... compile fail ... FAILED` (it compiled), the paired positive doctest ok.
  After (`ci-logs/gr-C26-BUG-43b-after.log`): both ok, `2 passed`.
- `cargo check --workspace --all-targets` clean. Module tests pass: timer (14), tr_udp (8), tr_lpd (10), lpd (11), announcer_udp (13), peer_io (3).

## Unsafe counts (count-unsafe.sh, SAFETY lines match): utils_ev.rs 5 -> 7 (the two `unsafe fn` declarations; grep -c unsafe 5 -> 9 includes doc text), every other touched module unchanged (peer_io 61, session_thread 23, tr_lpd 25, tr_udp 25, timer_test 16, announcer_udp_test 34). TOTAL 3619 -> 3620 before BUG-38 hunks.

## Suggested rows
- DEV (utils_ev): EvOwned new/reset are unsafe fn, `clear()` added (BUG-43b, DHT-UDP-B-series utils_ev guard item). No upstream bug row.
