# RS-06a review 1 (reviewer 85-R1, cell B83, COORD 85)

Commit ac9fc4cf on B83-R (base 25902279). Read-only review: diff, fixer note, evidence logs, spec (PLAN-units-rustify-dc.md RS-06, review/rpc.md :78-103). No tests run (code inspection plus the committed logs were enough).

## Verdict: ACCEPT (no blocking finding; F1-F4 are low, F1/F2 may be fixed in the same commit or carried)

## Checks
1. Wire: no change.
   - `queue_move` (rpcimpl.rs:401-418): same `getTorrents`, same move fn on the same `&[*mut tr_torrent]` (signatures torrent.rs:3949,3971,4010,4053), same `notifyBatchQueueChange(session, &torrents)`, same empty map.
   - `start_torrents` (rpcimpl.rs:420-441): same sort comparator, same `is_running` guard, `start_fn(torrent_mut(tor))` with `tr_torrentStart`/`tr_torrentStartNow` (`fn(&mut tr_torrent)`, torrent.rs:5924,5937), then the same `rpcNotify(session, TR_RPC_TORRENT_STARTED, tor)` per torrent, in the same order. The two call sites were identical, so one site is equivalent.
   - torrent-get keys (rpcimpl.rs:857-866): `filter_map(tr_quark_lookup(value_if__2::<&[u8]>()?))` + `filter(isSupportedTorrentGetField)` keeps order and duplicates; non-string entries skipped as before. Removed-id list keeps order. Dropped `reserve` calls are capacity-only.
   - `TrFormat` enum: only `==` compares and the two constructors at :847/:849; the default is still `Object`.
   - `let ... else` in torrentSetLocation/freeSpace: same error codes and strings, same order of checks.
   - `total - n_running` / `size() + 7` / `i += 1`: n_running counts a subset of `total`; no wrap possible.
   - batch `for i in 0..n_requests`: same body, same order.
   - `use crate::*;` was imported twice (base lines 1 and 40); removing line 40 is correct (clippy rc 0).
   - Goldens: rs06_rpcimpl_golden 41 cases (both protocols, error paths, batches) pass; existing filters 51/0/2 before and after.
2. Tests: no test removed, no assertion line changed (`git show` shows no `+/-` EXPECT/ASSERT or `//|` lines). Base had 14 capture blocks; 13 replaced by `exec_sync` (body identical: same Rc<RefCell>, same callback, `take()` after the call), the `tr_rpc_request_exec__2` one untouched. `exec_sync` is synchronous like the old block: an async reply would leave an empty variant and fail the asserts, never hang. The mpsc/`recv_timeout` sites (tagAsync etc.) are untouched. `RemoveTorrentGuard`: `drop(tor_guard)` sits exactly where `tr_torrentRemove` was, same args (`torr_mut(tor), false, None, null_mut()`), so the success path is unchanged; the guard only adds a remove on early-return (ASSERT) paths.
3. Unsafe: ci-logs/unsafe-B83-R-{before,after}.txt rpcimpl 31 -> 30 (SAFETY 33 -> 32), TOTAL 1753 -> 1752. The removed block is the duplicate `rpcNotify` of torrentStartNow; the remaining one (rpcimpl.rs:430-431) keeps its SAFETY comment. Removed, not moved: confirmed (no new `unsafe` anywhere in the diff; the test guard uses the safe `torr_mut`).
4. Skips: reasons valid. `Error::Code` enum touches api_compat.rs/rpc_server.rs (B83-S files); `assert_error` and the `switch index()` matches would break the `//|` pairing (D-695); RPC_NON_EXISTENT_PATH concat limit is real; item 13 already done. See F3 for the `tr_rpc_request_exec_impl` skip.
5. Borrows/re-entrancy: `make_torrent_info*` now take `&tr_torrent`; in the base a `tor_ref` already spanned the field loop, the only new span is `stats()` (`&self`, takes the session lock, no RPC re-entry). In add_torrent_impl (:1352,:1361) the `torrent_ref` temporary lives only inside `make_torrent_info`, after `rpcNotify` returns, as before. In start_torrents `&mut tr_torrent` lives only for `start_fn`, before `rpcNotify` (unchanged). No new borrow crosses a call that can re-enter.

## Findings
- F1 low, `tests/rs06_rpcimpl_golden.rs:209-219`: with `RS06_DUMP` set the test writes the dump and `return`s before the assert, so it passes whatever the responses are. Fix: assert after writing the dump (capture mode can still be used on base, where the strings match), or document that RS06_DUMP must never be set in gates.
- F2 low, `tests/rs06_rpcimpl_golden.rs:196`: the fixture torrent is never removed (no `RemoveTorrentGuard`/`tr_torrentRemove`), unlike rpc_test. Covered by the LEAK(harness) class in the ASan log, but cheap to fix: remove it at the end.
- F3 low, fixer note "skipped": the `is_none()`+`unwrap()` in `tr_rpc_request_exec_impl` (rpcimpl.rs:2186-2252) is a named spec item (rpc.md:83, `:5071-5149`); "risk/benefit" is acceptable but the home "RS-06 rest" must be a concrete unit/cell id in the record (same for `Error::Code` enum and api_compat `index()` compares: B83-S or a named follow-up), otherwise RS-06 closes with unhomed items.
- F4 low (paperwork), record: the OWNER rule wants every changed existing-test line with its reason in the unit's record; the note groups them by pattern. The paperwork rows should list them: rpc_test.rs exec_sync at :102,187,253,331,422,486,705,781,841,949,1169,1395,1466; guard add/drop at :527/618, :629/683, :717/757, :1148/1353, :1362/1428, :1437/1499.
- Info: the goldens check response bytes only, not notify order; inspection (check 1) shows the rpcNotify calls are unchanged. A guard `Drop` during a panic unwind calls `tr_torrentRemove` (previously a leak); only on an already-failing test, acceptable.
