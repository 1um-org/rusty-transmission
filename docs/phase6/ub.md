# Phase 6 U-B: RPC and JSON output bug fixes (UB-rpc-400, -401, -402)

Branch `p6-ub` (worktree `target/wt/p6-ub`). Files: `session_alt_speeds.rs`, `rpcimpl.rs`, `variant_json.rs`, new test file `tests/phase6_regress.rs` (registered in `tests/mod.rs`; not translated from upstream, no line format). Every added or changed line carries `// [p6-fix: UB-rpc-...]`. Line mapping untouched: each fix keeps the `//|` upstream lines and only adds or edits Rust lines between them. `rpcimpl.rs` change is 2 added lines inside `tr_rpc_request_exec_batch`, far from the announce-list hunks (Rust ~2086-2175) on the upstream work list.

## Fixes

| Bug | Fix |
|---|---|
| UB-rpc-400 | `tr_session_alt_speeds::update_minutes`: begin and end are clamped to `[0, MinutesPerDay]` (1440) before the loop (`minute_begin_c`, `minute_end_c`). Only the schedule uses the clamped values; `settings_` keeps the raw value, so `end_minute()` / `settings.json` round-trip as before. Fixes RPC (`alt-speed-time-end` -1 becomes size_t 2^64-1) and settings.json together. Every value in `[0, 1440]` behaves exactly as upstream (1440 = "24:00" keeps minute 1439 in the window); only values above 1440, which is the bug, change. |
| UB-rpc-401 | `tr_rpc_request_exec_batch`: when `n_requests == 0`, call the callback once with `build_response(Error::INVALID_REQUEST, null id, data "batch must not be empty")` and return. Same builder and shape as the existing "request must be an Object" error in `tr_rpc_request_exec_impl`. |
| UB-rpc-402 | `JsonWriter::operator()(double)` in `variant_json.rs`: `Null()` instead of `Double()` when the value is not finite. Valid JSON (`"seed_ratio_limit": null`); finite doubles unchanged. One `unsafe` block as before (count unchanged). |

Triage premise check: all three premises held (each test below fails before the fix for the stated reason). Clamp ceiling is 1440 (R2 review UB-1: a 1439 ceiling changed the schedule for a stored 1440; the loop is bounded by 2880 iterations either way).

## Regression tests (`tests/phase6_regress.rs`)

Each run with `cargo test -p libtransmission --lib phase6` in the worktree container.

| Test | Before fix (src files reverted to `port`) | After fix |
|---|---|---|
| `p6_alt_speed_time_end_out_of_range_does_not_hang` (thread with 10 s deadline; (540, usize::MAX), (MAX, 1020), (MAX, MAX), (540, 1440)) | FAILED: `update_minutes did not return for begin=540 end=18446744073709551615` | ok |
| `P6RpcRegress_empty_batch_calls_back_once_with_invalid_request` (`[]` through `tr_rpc_request_exec`, callback count 1, `error.code == -32600`) | FAILED: `Expected 1, actual 0` | ok |
| `p6_alt_speed_time_end_1440_keeps_last_minute_of_day` (scheduler on, all days, begin 540 / end 1440, time Sunday 23:59, `is_active()` must be true; added for R2 UB-1) | passes on the pre-fix code (1440 never hung); FAILED with the interim 1439 clamp (`is_active` false), which is what it guards | ok |
| `p6_json_non_finite_double_is_valid_json` (inf, -inf, NaN in a map, serialise, re-parse, expect `null`) | FAILED: invalid JSON `"seed_ratio_limit": ` (nothing written) | ok |

Before run (pre-fix src): 3 of the first 3 tests failed. After run: 4 passed. R2 UB-2: of the four `(begin, end)` cases in the hang test only `(540, usize::MAX)` hangs on the pre-fix code; the other three are bounded there and are kept as non-regression cases, while the content check is the new 1440 test. (The failing-before hang test leaves a spinning thread until the test process exits, about 11 s.)

## Gates

- Full gate: `ci-logs/ci-p6-ub.log` ends `CI PASSED`, rc 0. Tests 766 passed (baseline 762, +4), 0 failed, 14 ignored (unchanged), 57 binaries. line-check ok, count-unsafe 0 MISSING, TOTAL unsafe=4274 SAFETY=4258 (unchanged).
- unsafe per module, before -> after: `rpcimpl.rs` 117 -> 117, `session_alt_speeds.rs` 9 -> 9, `variant_json.rs` 30 -> 30 (SAFETY 118 / 9 / 30 each, unchanged).
- Not run here (integrator, G3): `scripts/rpc-diff.sh` and `scripts/smoke-webui.sh`.

## rpc-diff requests expected to differ from the C++ reference after the fix (by analysis from `tools/rpcdiff/requests/` and `ci-logs/rpc-diff-p4.log`; not measured)

The reference still has all three bugs, so these become intended "bug-fix differences":
1. `protocol.0086.batch-empty` and `protocol.0092.batch-empty-again` (`[]`): reference never answers (timeout), Rust returns the -32600 Invalid Request error.
2. Groups `hang-alt_speed_time_end-1` and `hang-alt_speed_time_end-60`: reference hangs on the `session_set` (and everything after); Rust answers and stays alive (the 4 requests per group, no timeout, no `stopped-by-harness:137`).
3. Every `torrent_get` that returns a non-finite `seed_ratio_limit`: groups `d163-torrent-{1e57,1e100,1e308}-{stop,close}` and `d163-session-{1e57,1e100,1e308}-{stop,close}` (any request whose `fields` include `seed_ratio_limit` after the huge value is set; `float` narrowing makes 1e57 and 1e308 infinite too, not only 1e100). Reference prints `"seed_ratio_limit":,`, Rust prints `"seed_ratio_limit":null`. Other requests in those groups are unchanged. Any request whose body or response contains NaN/inf elsewhere in a JSON response behaves the same way.
Everything else (the other 2940-odd requests) must stay identical. The integrator should add these ids to the rpc-diff expected-difference list and update `docs/phase4/U3-rpc.md` 6.4 (the three bullets now describe fixed behaviour).

## Rows for the integrator

DEVIATIONS.md (append):

```
DEV session_alt_speeds.005 | crates/libtransmission/src/session_alt_speeds.rs | 578 | p6-fix | libtransmission/session-alt-speeds.cc:40 | P6 U-B, UB-rpc-400: update_minutes clamps minute_begin and minute_end to [0, MinutesPerDay] (1440) before building the minute set, so an out-of-range value (alt_speed_time_end = -1 arrives as size_t 2^64-1) no longer makes the loop run for ~2^64 iterations; upstream hangs the event loop.
DEV rpcimpl.502 | crates/libtransmission/src/rpcimpl.rs | 5232 | p6-fix | libtransmission/rpcimpl.cc:2927 | P6 U-B, UB-rpc-401: tr_rpc_request_exec_batch answers an empty batch with one JSON-RPC Invalid Request (-32600) response instead of never calling the callback; upstream leaves the HTTP request hanging.
DEV variant_json.011 | crates/libtransmission/src/variant_json.rs | 699 | p6-fix | libtransmission/variant-json.cc:334 | P6 U-B, UB-rpc-402: the double visitor writes null for NaN/inf instead of calling writer.Double (the rapidjson writer writes nothing, giving `"key":,`); upstream emits invalid JSON.
```

UPSTREAM_BUGS.md: in each of the three entries replace `- status: open` with the line below, and leave `translated-as` as it is (history).

```
UB-rpc-400:  - status: fixed in P6 (U-B): update_minutes clamps begin/end into [0, 1440] (DEV session_alt_speeds.005; test p6_alt_speed_time_end_out_of_range_does_not_hang); rpc-diff groups hang-alt_speed_time_end-1/-60 now differ from the reference
UB-rpc-401:  - status: fixed in P6 (U-B): empty batch answered with -32600 Invalid Request (DEV rpcimpl.502; test P6RpcRegress_empty_batch_calls_back_once_with_invalid_request); rpc-diff protocol batch-empty / batch-empty-again now differ from the reference
UB-rpc-402:  - status: fixed in P6 (U-B): non-finite double written as null (DEV variant_json.011; test p6_json_non_finite_double_is_valid_json); rpc-diff torrent_get of seed_ratio_limit after 1e57/1e100/1e308 now differs from the reference
```

LEDGER.csv: no new rows (no new translated unit); `tests/phase6_regress.rs` has no upstream counterpart, like `phase4_regress.rs` / `phase5_regress.rs`.
