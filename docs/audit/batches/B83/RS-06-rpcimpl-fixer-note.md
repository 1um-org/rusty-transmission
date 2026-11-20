# RS-06a rpcimpl rustification (fixer 85-1, cell B83, branch B83-R, base 25902279)

Scope: crates/libtransmission/src/rpcimpl.rs and tests/rpc_test.rs (review rpc.md rustification/simplification items for those files). No wire change: the goldens listed below are identical before and after.

## Item status (rpc.md, rpcimpl part)
- already-done (RW-22 A78 D-8420 / UNS-18 D-8430): `(Error::Code, Vec<u8>)` sentinel and `&mut ErrorInfo` out-param replaced by `Result<_, RpcError>`; tracker add/replace/remove helpers; `(key, TR_PRI_*)`/torrent-set parsing (`TorrentSetArgs`, `arg::<T>`); torrent-get key set one table (`torrent_fields!`, `TORRENT_FIELDS`); session accessor rows (`session_rows!`, download/seed rows); handler fns stored directly (`handler_table!`, no `Some`); one build-error-and-callback helper (`tr_rpc_idle_done`); getter closures without unused `src`; `tr_webGetResponseStr` no longer computed twice (different functions, one call each); manual index loops of the old file (`:873-1269`, `:1947-1953`, `:2107-2123`, `:3613-3630`, `:5242`) gone with the rewrite; blocklist file round-trip kept (`tr_blocklistSetContent` still takes a filename; home RS-06 rest / A10 dependency).
- done-now: `TrFormat(u8)` -> `enum TrFormat { Object, Table }`; `make_torrent_info*` take `&tr_torrent` (callers convert the raw pointer once with `torrent_ref`); four `queueMove*` -> one `queue_move(session, args, fn)`; `torrentStart`/`torrentStartNow` -> one `start_torrents(.., start_fn)` (one rpcNotify site instead of two); `torrentSetLocation` and `freeSpace` `is_none()`+`unwrap()` -> `let ... else`; torrent-get key loop -> `filter_map`/`filter`/`collect`, removed-id loop -> `map().collect()`; batch `while` -> `for i in 0..n`; `wrapping_add/sub` on counts that cannot wrap -> plain `+`/`-`; `i.wrapping_add(1)` -> `+= 1`; duplicate `use crate::*;` removed. rpc_test: `exec_sync` helper (13 of 14 response-capture blocks) and RAII `RemoveTorrentGuard` (6 sites).
- skipped:
  - `Error::Code(i16)` -> `#[repr(i16)] enum` (consts, `Code(..)`, `.0` and `Code::default()` are used by api_compat.rs / rpc_server.rs, files held by B83-S): home RS-06 rest.
  - `matches!(v, tr_variant::Map(..))` at `rpcimpl.rs:337-345`: gone in the rewrite (no index compare left in rpcimpl); the `index() ==` compares in api_compat.rs: RS-06 rest. In rpc_test.rs the two `switch (request_id.index())` matches mirror the C `switch` under `//|` lines (1:1 port, D-695): left.
  - `rpc_test` `assert_error(map, code, msg)`: the asserts sit one per `//|` C line (1:1 port); a helper would break the line pairing. Left (home: DC units / none).
  - `RPC_NON_EXISTENT_PATH` literal use at `rpc_test.rs:1661-1724`: the JSON is a `sv!` literal mirroring the C raw-string concatenation; the const is `&[u8]` (cannot be concatenated at compile time). Left.
  - review item 13 "unsafe blocks in response capture": already gone (Rc/RefCell and `mpsc::recv_timeout` in the current tests); the 10 remaining `unsafe` in rpc_test.rs are `tr_session*` C-API calls, not response capture (home: UNS units).
  - `is_none()`+`unwrap()` in `tr_rpc_request_exec_impl` (`map`, `params`, `callback`): the `Option` values are re-used after the checks across a long function with `// [deviation]` tags; not touched (risk/benefit; home RS-06 rest).
  - `make_labels`/`getTorrents` etc.: no raw loops left.

## Evidence
- Goldens before: ci-logs/gr-B83-R-before.log; after: ci-logs/gr-B83-R-after.log. Filters `tests::rpc_test tests::api_compat_test tests::phase6_regress tests::rw22_regress tests::uns18_regress rpcimpl::`: 51 passed / 0 failed / 2 ignored both (54 `test` lines both).
- New: tests/rs06_rpcimpl_golden.rs (`Rs06RpcimplTest_GoldenHandlers`, 41 request/response cases: queue-move x4, start/start-now/stop, torrent-get table/object/bogus format and field filtering, torrent-set-location and free-space guards, two batches). Expected strings captured on the unchanged rpcimpl.rs (base), then passed on the new code: ci-logs/gr-B83-R-rs06-after.log (1 passed).
- clippy `-D warnings` (`cargo clippy -p libtransmission --all-targets`): ci-logs/clippy-B83-R.log rc 0. `cargo fmt --all -- --check`: ci-logs/fmt-B83-R.log rc 0. devcheck on a copy root with upstream: ci-logs/devcheck-B83-R.log findings 0. `git diff 25902279 | grep '^[-+] *//[|@]'` on rpc_test.rs: empty.
- ASan (container, groups rpcimpl, tests::rpc_test, rs06_rpcimpl_golden, rw22_regress, uns18_regress, phase6_regress, api_compat_test): ci-logs/asan-B83-R-groups.log; no ASan error, all tests ok; rc 1 on six groups is the accepted LEAK(harness) class (same verdict kind as the base full ASan), rpcimpl clean.
- Unsafe (scripts/count-unsafe.sh, ci-logs/unsafe-B83-R-{before,after}.txt): rpcimpl.rs 31 -> 30 (1 removed: the two identical `rpcNotify` sites of torrentStart/StartNow merged into `start_torrents`; 0 only moved); rpc_test.rs 10 -> 10; TOTAL 1753 -> 1752.

## Changed lines of existing tests (rpc_test.rs; assertions unchanged)
- 13 blocks of `let response_rc = Rc::new(RefCell::new(tr_variant::new())); let response_cb = ..; tr_rpc_request_exec(S, R, Some(Box::new(..{ *response_cb.borrow_mut() = resp; }))); response = response_rc.take();` (tests EmptyRequest-alike makeRequest, and the Tr4/JSON-RPC request tests in the file) -> `response = exec_sync(S, R);`. Reason: review item 13/RS-06 `exec_sync`; same callback body. The one block using `tr_rpc_request_exec__2` (bytes request) is unchanged.
- 6 lines `tr_torrentRemove(torr_mut(tor), false, None, null_mut());` -> `drop(tor_guard);` plus one added line `let tor_guard = RemoveTorrentGuard(tor);` after each `zeroTorrentInit`: a failed ASSERT no longer leaks the torrent; same remove call, now in `Drop`.
- New helper fns and struct before `//| struct tr_session;`. tests/mod.rs: one line added.

## Fix round 1 (review RS-06a-review1, fixer 85-6)
- F1: tests/rs06_rpcimpl_golden.rs: with `RS06_DUMP` set the test now writes the dump and still runs the assert (no early `return`). Checked: `RS06_DUMP=... rs06_rpcimpl` passes on the current code (ci-logs/gr-B83-R6-t1-rs06-dump.log).
- F2: same test now removes the fixture torrent (`tr_torrentRemove(torr_mut(tor), false, None, null_mut())`) before the assert, so a mismatch does not leak it.
- Logs: ci-logs/gr-B83-R6-t1-after.log (rpc_test/api_compat_test/phase6/rw22/uns18/rpcimpl:: 51 passed, 0 failed, 2 ignored), ci-logs/gr-B83-R6-t1-goldens.log (rs06 + rs07b goldens, 2 passed).
- F3 homes (DC-03 = the dead-code/test-only cleanup units, the next place that touches these files):
  - `Error::Code(i16)` -> `#[repr(i16)] enum`: DC-03 (needs api_compat.rs and rpc_server.rs, held by B83-S in this cell).
  - `is_none()` + `unwrap()` in `tr_rpc_request_exec_impl` (`map`, `params`, `callback`, rpcimpl.rs ~2186-2252): DC-03.
  - rpc_test `assert_error(map, code, msg)` helper and the two `switch (request_id.index())` matches (`index()` compares): DC-03 (1:1 port, D-695: the asserts and matches sit one per `//|` C line; a helper breaks the pairing).
- F4: every changed line of existing tests in tests/rpc_test.rs (assertions unchanged; reason in brackets):
  - `exec_sync` replaces the response-capture block (Rc<RefCell> + callback + `take()`), same callback body [review item 13]: lines 102, 187, 253, 331, 422, 486, 705, 781, 841, 949, 1169, 1395, 1466 (13 blocks; the `tr_rpc_request_exec__2` block is unchanged).
  - `tr_torrentRemove(torr_mut(tor), false, None, null_mut());` replaced by `drop(tor_guard);` and `let tor_guard = RemoveTorrentGuard(tor);` added after `zeroTorrentInit` [a failed ASSERT no longer leaks the torrent; same remove call, now in `Drop`]: guard add/drop at 527/618, 629/683, 717/757, 1148/1353, 1362/1428, 1437/1499.
