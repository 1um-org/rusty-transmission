# BUG-16a: EvTimer soundness (DHT-UDP-B1, DHT-UDP-B10, SESSION-B6, A05-B7)

Fixer commit 7cbc365 (sonnet fixer note: docs/audit/batches/TB13/BUG-16a-fixer-note.md). Records: D-1901, D-1906.

## Changes
- timer_ev.rs: `handleTimer` is `unsafe fn` on the raw `*mut EvTimer`; the callback is called through `*mut dyn FnMut()` (no `&mut EvTimer` across the callback) [timer_ev.002]. A null `event_new` aborts through `handle_alloc_error`; `event_del`/`event_add` results are checked and logged; an event without a base is not passed to `event_add`; `is_running_` is set only on success [timer_ev.001]. `isRunning` is `pub(crate)` for the test.
- session.rs `closeImplPart2`: the save timer is taken and stopped; its drop is queued on the session thread [session.560].
- rpc_server.rs `rpc_server_start_retry_cancel` path: the retry timer is stopped, not dropped [rpc_server.260].
- tests/timer_test.rs: new `TimerTest_BUG16a_failedEventAddKeepsTimerStopped` and `TimerTest_BUG16a_restartFromCallback`; `#[ignore]` removed from `DISABLED_restartWithDifferentInterval` and `DISABLED_restartWithSameInterval`.

## Rows
- DEVIATIONS: timer_ev.001, timer_ev.002, session.560, rpc_server.260 (all p6-fix).
- UPSTREAM_BUGS: DHT-UDP-B10, A05-B7 (upstream-inherited per review rows). DHT-UDP-B1 and SESSION-B6 are "n" in the review rows (Rust-only), so no upstream note.
- DECISIONS: D-1901, D-1906.

## Tests
- `TimerTest_BUG16a_failedEventAddKeepsTimerStopped`: fails on the parent (SIGSEGV, libevent `event_add` on a base-less event), passes after.
- `TimerTest_BUG16a_restartFromCallback`: passes before and after; a guard for the new raw-pointer dispatch.
- Re-enabled: `DISABLED_restartWithDifferentInterval`, `DISABLED_restartWithSameInterval` (3/3 passes each). `DISABLED_repeatingThenSingleShot` and `DISABLED_singleShotStop` also passed 3/3 but stay ignored (not named by the plan).

## Evidence
- ci-logs/gr-TB13-BUG-16a-before.log: `TimerTest_BUG16a_failedEventAddKeepsTimerStopped ... signal: 11, SIGSEGV`.
- ci-logs/gr-TB13-BUG-16a-after.log: `test result: ok. 9 passed; 0 failed; 4 ignored`.
- ci-logs/mod16a.log, ci-logs/mod16a-2.log: timer_test `11 passed; 0 failed; 2 ignored`; session filter 21 passed; clippy -D warnings, fmt, line-check OK.
- unsafe count (grep -c unsafe), port -> branch: timer_ev.rs 8 -> 9 (the `unsafe fn` signature replaces a safe fn; no new unsafe block), session.rs 326 -> 326, rpc_server.rs 119 -> 119.

## No failing-before test, and why
- DHT-UDP-B1 and SESSION-B6: use-after-free of the own closure and aliasing UB have no observable effect in a debug run; they need ASan or Miri. The restart-from-callback test is the guard only.
- A05-B7: the same class (drop of the running closure); the stop-not-drop change is covered by the review of the path, not a deterministic test.
- The null-base injection the review suggests also crashes unfixed code, which is why the fix guards `base_.is_null()` in `start()`; `event_get_base` is not bound in tr-libevent-sys.
