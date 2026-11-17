# BUG-19: RPC and settings numeric validation (TB13, D-1903)

Fixer commit: 19a0fcb (branch TB13-BUG-19). Fixer note: docs/audit/batches/TB13/BUG-19-fixer-note.md. Review rows: A05-B1, A05-B2, A05-B3, A05-B4, A05-B14, A05-B15, SER-B10, X-DEBUG-ASSERTS.

## What changed (code, from the fixer commit)
- rpcimpl.rs: numeric RPC arguments are range-checked (`arg_in_range`, `arg_priority`, `arg_mode`, `arg_positive_i32`); an out-of-range value is INVALID_PARAMS naming the key, nothing applied (rpcimpl.503).
- Torrent ids, file indices and tracker ids use `try_from`; a torrent id outside i32 matches no torrent; tracker/file id errors as in the fixer note (A05-B1, A05-B2).
- torrentSet: all numeric keys checked before any torrent is touched; the first error per torrent is kept (rpcimpl.504, A05-B4).
- tr_rpc_request_exec, __2 and _batch: a None callback is the no-op default on every path (rpcimpl.505, A05-B15). The non-Option type change is the TAIL below.
- api_compat.rs: encryption via `u8::try_from` (api_compat.006, A05-B3).
- serializer.rs: seven settings converters use `try_from`, keep the old value on error; the preallocation transmute is removed (serializer.013, SER-B10).
- api_compat_test.rs: labels `tr5 -> tr4` to `tr4 -> tr4`, uniqueness assertion in canConvertRpc (A05-B14). No assertion changed.

## Records (this commit)
- DEVIATIONS.md: DEV rpcimpl.503, rpcimpl.504, rpcimpl.505, serializer.013, api_compat.006. The rpcimpl.503 row lists every new INVALID_PARAMS case, including torrent_set bandwidth_priority 2 and 3 (previously ignored, now rejected).
- UPSTREAM_BUGS.md: "Fixed in audit" notes for A05-B1, B2, B3, B4, B14, B15, SER-B10 (end of file).
- LEDGER.csv: BUG-19 notes appended to the rpcimpl.cc, serializer.cc and api-compat.cc source rows (same practice as BUG-37).
- DECISIONS.md: D-1903.

## Tests
- Regression, fail before and pass after: rpc_test.rs RpcTest_Bug19SessionSetNumericRangeTable, RpcTest_Bug19TorrentSetNumericRangeTable, RpcTest_Bug19TorrentIdIsNotNarrowed, RpcTest_Bug19TrackerAndFileIdsAreNotNarrowed, RpcTest_Bug19TorrentSetKeepsFirstError, RpcTest_Bug19NoneCallbackDoesNotPanic, RpcTest_Bug19TorrentAddNumericRange; serializer_tests.rs SerializerTest_Bug19IntegerConvertersRejectOutOfRange; api_compat_test.rs ApiCompatTest_canConvertRpc.
- Not tested: "second torrent still gets its labels after the first fails" (needs two torrents with different file counts); covered by the per-torrent error code only.

## Evidence
- ci-logs/gr-TB13-BUG-19-before.log: `test result: FAILED. 2 passed; 9 failed` (the 8 Bug19 tests and canConvertRpc fail on the parent code).
- ci-logs/gr-TB13-BUG-19-after.log: `test result: ok. 96 passed; 0 failed; 2 ignored` (filters rpc_test, serializer_tests, api_compat_test, phase6_regress, settings_test, session_test, Bug19).
- ci-logs/gr-TB13-BUG-19-after-all.log: `test result: ok. 83 passed; 0 failed; 2 ignored` (second run, lib filter).
- ci-logs/b19-clippy.log: `cargo clippy -p libtransmission --all-targets -- -D warnings`, finished, rc 0. ci-logs/b19-fmt.log: `cargo fmt --all -- --check`, rc 0.
- line-check ok for the three changed sources and three test files (fixer note).
- unsafe count (grep -c unsafe), port -> branch: rpcimpl.rs 116 -> 116, api_compat.rs 8 -> 8, serializer.rs 4 -> 3.
- devcheck: ci-logs/devcheck-TB13-BUG-19.log.

## Pending TAIL (not in this commit)
Applied in a later commit of this unit, after BUG-21 (rpc_server.rs and session.rs are shared with BUG-16a/21):
1. rpc_server.rs:575 `set_anti_brute_force_limit(limit: i32)` becomes `limit: usize`, no `as usize`.
2. session.rs:7725 `tr_sessionSetAntiBruteForceThreshold`: keep the `> 0` assert, then `usize::try_from` and pass the usize.
3. session.rs:7671 `tr_sessionSetQueueStalledMinutes`: same `usize::try_from` after the assert.
4. A05-B15 type change: `tr_rpc_request_exec`, `__2`, `_batch`, `_impl` take `tr_rpc_response_func` (not Option); callers in rpc_server.rs:1322, tests/rpc_test.rs and phase6_regress.rs drop `Some(..)`; the `get_or_insert_with` lines tagged rpcimpl.505 are deleted.
Until the TAIL lands, release builds are safe at the RPC boundary (rpcimpl never passes a value <= 0 or > i32::MAX to the setters), but the setters still narrow internally.

## Tail (applied in d5705fd)
The pending tail above is applied in commit d5705fd (fixer note docs/audit/batches/TB13/BUG-19tail-fixer-note.md): session.rs tr_sessionSetQueueStalledMinutes (session.561) and tr_sessionSetAntiBruteForceThreshold (session.562) reject values <= 0 with the old value kept and pass a usize; rpc_server.rs set_anti_brute_force_limit takes usize (rpc_server.267). Test: SessionTest_bug19TailRejectsNonPositiveNarrowing in crates/libtransmission/src/tests/session_test.rs (0, -1 and i32::MIN keep the old value; i32::MAX is accepted). Logs: ci-logs/gr-TB13-BUG-19tail-before.log (SIGABRT on `minutes > 0`) and ci-logs/gr-TB13-BUG-19tail-after.log (passes). Item 4 (A05-B15 callback type) is not part of this tail.
