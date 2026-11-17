# BUG-19 tail (rpc_server.rs / session.rs narrowing), fixer note

Branch TB13-BUG-19tail (from TB13-BUG-16a21).

## Changes
- session.rs:7677 tr_sessionSetQueueStalledMinutes [deviation: session.561]: the `TR_ASSERT!(minutes > 0)` (abort in debug) is replaced by `usize::try_from(minutes).ok().filter(|m| *m > 0)`, else return (old value kept); `minutes as usize` is gone.
- session.rs:7731 tr_sessionSetAntiBruteForceThreshold [deviation: session.562]: same guard, then passes a usize.
- rpc_server.rs:573 set_anti_brute_force_limit [deviation: rpc_server.267]: parameter `i32` -> `usize`, `limit as usize` removed.
- Callers (rpcimpl.rs, settings load via serializer) are not edited; the validation lives in the two setters, so RPC, C API and any caller are covered. The B15 callback type change is skipped.

## Test
- tests/session_test.rs SessionTest_bug19TailRejectsNonPositiveNarrowing: 0, -1, i32::MIN keep the old value (7 / 9); i32::MAX is accepted.

## Evidence
- before (ci-logs/gr-TB13-BUG-19tail-before.log): `assertion failed: minutes > 0 (session.rs:7679)`, SIGABRT.
- after (ci-logs/gr-TB13-BUG-19tail-after.log): session_test 14 passed, rpc_test 22 passed 2 ignored, clippy -D warnings, fmt --check, line-check (rpc_server.rs, session.rs, session_test.rs) all rc 0.
- unsafe count, TB13-BUG-16a21 -> branch: rpc_server.rs 126 -> 126, session.rs 326 -> 326.
