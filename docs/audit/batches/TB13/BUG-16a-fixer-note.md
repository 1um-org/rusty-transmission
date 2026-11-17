# BUG-16a fixer note (DHT-UDP-B1, DHT-UDP-B10, SESSION-B6, A05-B7)

Changes (crates/libtransmission/src):
- timer_ev.rs: `onTimer`/`handleTimer` now work through the raw `*mut EvTimer` (`unsafe fn handleTimer(this)`), the callback is called via `*mut dyn FnMut()` (no `&mut EvTimer` across the callback) [deviation: timer_ev.002]. `event_new` null -> `handle_alloc_error`; `event_del`/`event_add` results checked and logged; `start()` returns without setting `is_running_` when the timer has no base or `event_add` fails [deviation: timer_ev.001]. `isRunning` is now `pub(crate)` (for the test; public API unchanged).
- session.rs closeImplPart2 (`save_timer_` block): timer `take()`n, `stop()`ped, drop deferred via `queue_session_thread(move || drop(t))` [deviation: session.560].
- rpc_server.rs `rpc_server_start_retry_cancel`: `stop()` the retry timer instead of dropping it (dropped with the server) [deviation: rpc_server.260].
- tests/timer_test.rs: new `TimerTest_BUG16a_failedEventAddKeepsTimerStopped`, `TimerTest_BUG16a_restartFromCallback`; removed `#[ignore]` from `DISABLED_restartWithDifferentInterval` and `DISABLED_restartWithSameInterval` (they passed 3/3 runs; `repeatingThenSingleShot`, `singleShotStop` also passed 3/3 but were left ignored, plan names only the first two).

Evidence: ci-logs/gr-TB13-BUG-16a-before.log (before: SIGSEGV in the null-base test, libevent `event_add` on a base-less event crashes the process), gr-TB13-BUG-16a-after.log (9 passed, 0 failed), mod16a.log / mod16a-2.log (timer_test 11 passed 2 ignored; session 21 passed; rpc_server filter matches 0 tests; clippy -D warnings, fmt, line-check OK).
Before: `TimerTest_BUG16a_failedEventAddKeepsTimerStopped ... signal: 11, SIGSEGV`. After: `... ok`.
`BUG16a_restartFromCallback` passes before and after (the UB is a Stacked Borrows / optimizer issue, not observable in a debug run); it is a guard for the new raw-pointer dispatch. SESSION-B6 and A05-B7 have no deterministic failing test (use-after-free of own closure is UB with no observable effect without ASan/Miri); the null-base test is the only one that fails before.
unsafe count (grep -c) port -> branch: timer_ev.rs 8 -> 9 (the `unsafe fn handleTimer` signature replacing a safe `&mut self` fn; no new unsafe block), session.rs 326 -> 326, rpc_server.rs 119 -> 119.
Upstream-inherited: y (DHT-UDP-B1, B10, SESSION-B6, A05-B7 per review rows).
Note: the review's suggested null-base injection also crashes unfixed code, so the fix guards `base_.is_null()` in `start()` (event_get_base is not bound in tr-libevent-sys).
