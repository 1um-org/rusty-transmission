# BUG-19 fixer note (TB13)

Upstream-inherited: y for all (casts at rpcimpl.cc:515, 1085, 1110, 1258, 1374-1386; serializer.cc converters; api-compat-test.cc labels).

## Changes (crates/libtransmission/src/)
- rpcimpl.rs ~545-593: helpers `arg_out_of_range`, `arg_in_range<T: TryFrom<i64>>`, `arg_priority`, `arg_mode`, `arg_positive_i32`, `arg_or_err` [deviation: rpcimpl.503].
- rpcimpl.rs ~615 (A05-B1) getTorrents: id via `tr_torrent_id_t::try_from`; out-of-range id matches nothing.
- rpcimpl.rs ~2068 (get_file_indices): `try_from` u32; out of range -> FILE_IDX_OOR.
- rpcimpl.rs ~2221, ~2266 (A05-B2) replace_trackers / remove_trackers: tracker id `try_from` u32; failure -> INVALID_TRACKER_LIST ("tracker id is out of range"), list unchanged.
- rpcimpl.rs ~2291 `torrent_set_check_args`, called at the top of torrentSet: checks every numeric key before any torrent is touched.
- rpcimpl.rs ~2336-2600 torrentSet (A05-B4) [deviation: rpcimpl.504]: per-torrent `tor_err`; gated setters and tracker_add/remove/replace/tracker_list keep the first error; folded into the request error at the end of each torrent. Casts replaced by `try_from`.
- rpcimpl.rs ~3243 file_list_from_list, ~3254 `torrent_add_check_args`, torrentAdd: peer_limit, bandwidth_priority, sequential_download_from_piece, the five file lists checked before the ctor is built; same `tr_rpc_idle_done` call as the "no filename" error (no new unsafe).
- rpcimpl.rs session setters (15 keys, ~3848-4650): `arg_or_err(arg_in_range::<T>(..), err)`; `err` is the existing ErrorInfo channel, sessionSet stops at the first error.
- rpcimpl.rs tr_rpc_request_exec, __2, _batch (A05-B15) [deviation: rpcimpl.505]: a `None` callback is replaced by the no-op default, so the three `callback.as_mut().unwrap()` paths no longer panic. The public type stays `Option` (see TAIL).
- api_compat.rs ~1464: `u8::try_from(*encryption)`; out of range stays an integer [deviation: api_compat.006].
- serializer.rs 1299, 1312, 1368, 1442, 1634, 1662, 1736 (SER-B10) [deviation: serializer.013]: `try_from`, return false and keep the old value; the preallocation `transmute` is gone (no `-1` sentinel is used for these fields in settings).
- tests/api_compat_test.rs 2188-2216 (A05-B14): labels `tr5 -> tr4` to `tr4 -> tr4` (Rust rows only; `//|` mirror lines untouched) and a uniqueness assertion in canConvertRpc.

## New error responses (JSON-RPC -32602 INVALID_PARAMS, data names the key, nothing applied)
- session_set: alt_speed_down, alt_speed_up, alt_speed_time_begin, alt_speed_time_end, cache_size_mib, download_queue_size, seed_queue_size, reqq: value < 0. alt_speed_time_day: outside 0..=255. idle_seeding_limit, peer_limit_global, peer_limit_per_torrent, peer_port: outside 0..=65535. anti_brute_force_threshold, queue_stalled_minutes: outside 1..=i32::MAX (the setters assert > 0; -1 became usize::MAX in release).
- torrent_set (whole request fails before any torrent changes): bandwidth_priority not in -1..=1 (257 was HIGH; 2, 3 were silently ignored, now an error); peer_limit, seed_idle_limit outside u16; download_limit, upload_limit, queue_position < 0; sequential_download_from_piece outside u32; seed_idle_mode, seed_ratio_mode not in 0..=2 (debug abort, release truncation before).
- torrent_set tracker_remove / tracker_replace: id outside u32 -> INVALID_TRACKER_LIST. files_*/priority_* index outside u32 -> FILE_IDX_OOR.
- torrent_add: peer_limit, bandwidth_priority, sequential_download_from_piece, file lists: INVALID_PARAMS.
- torrent_get ids: out-of-i32 id matches no torrent (empty list, no error).
- Not changed: usize keys accept 2^16, 2^32+k, i64::MAX (only negatives are out of range for usize); torrent_set sequential_download_from_piece in u32 but above piece count still PIECE_IDX_OOR.

## Tests (src/tests/)
- rpc_test.rs: RpcTest_Bug19SessionSetNumericRangeTable, Bug19TorrentSetNumericRangeTable, Bug19TorrentIdIsNotNarrowed, Bug19TrackerAndFileIdsAreNotNarrowed, Bug19TorrentSetKeepsFirstError, Bug19NoneCallbackDoesNotPanic, Bug19TorrentAddNumericRange.
- serializer_tests.rs: SerializerTest_Bug19IntegerConvertersRejectOutOfRange.
- api_compat_test.rs: ApiCompatTest_canConvertRpc (unique-name assertion).
- Not tested: "second torrent still gets its labels after the first fails" (needs two torrents with different file counts); covered by the per-torrent `tor_err` code.

## Evidence
- ci-logs/gr-TB13-BUG-19-before.log (original rpcimpl/serializer/api_compat + old labels): `test result: FAILED. 2 passed; 9 failed` (8 Bug19 tests + canConvertRpc).
- ci-logs/gr-TB13-BUG-19-after.log (filters rpc_test serializer_tests api_compat_test phase6_regress settings_test session_test Bug19): `test result: ok. 96 passed; 0 failed; 2 ignored`.
- clippy `-D warnings` (libtransmission --all-targets) rc 0, fmt --check rc 0, line-check ok for the 3 sources and 3 test files.
- unsafe count (grep -c unsafe), port -> branch: rpcimpl.rs 116 -> 116, api_compat.rs 8 -> 8, serializer.rs 4 -> 3.

## TAIL (rpc_server.rs / session.rs are not edited here)
rpcimpl now never passes a value <= 0 or > i32::MAX to the two session setters, so release builds are safe at the RPC boundary. Remaining defence in depth:
1. rpc_server.rs:575 `set_anti_brute_force_limit(&mut self, limit: i32)` -> `limit: usize`; body `self.settings_.anti_brute_force_limit = limit;` (no `as usize`).
2. session.rs:7725 `tr_sessionSetAntiBruteForceThreshold(session, max_bad_requests: i32)`: keep `TR_ASSERT!(max_bad_requests > 0)`, then `let Ok(limit) = usize::try_from(max_bad_requests) else { return };` and pass `limit` to the setter. Caller in rpcimpl.rs (session accessor `anti_brute_force_threshold`) passes an i32: unchanged.
3. session.rs:7671 `tr_sessionSetQueueStalledMinutes(.., minutes: i32)`: after the assert, `let Ok(m) = usize::try_from(minutes) else { return };` and assign `m` instead of `minutes as usize`.
4. A05-B15 type change (rpc_server.rs:1322 and tests/rpc_test.rs, phase6_regress.rs callers): make `tr_rpc_request_exec`, `tr_rpc_request_exec__2`, `tr_rpc_request_exec_batch`, `tr_rpc_request_exec_impl` take `tr_rpc_response_func` (not `Option`) and drop the `Some(..)` at each caller; then delete the `get_or_insert_with` lines tagged rpcimpl.505.
