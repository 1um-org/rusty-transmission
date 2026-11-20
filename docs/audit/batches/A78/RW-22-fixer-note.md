# A78 RW-22 fixer note (rpcimpl handler layer)

Worker 78-2, branch A78-RW22, base port 781c5593. Files touched: `rpcimpl.rs`, `tests/rw22_regress.rs` (new), `tests/mod.rs` (one line), records. Not touched: api_compat.rs, rpc_test.rs, api_compat_test.rs, phase6_regress.rs, session.rs, rpc_server.rs (no forced line).

Commits: 67793309 golden tests (pass on base), f6262655 code change, then the records commit.

## Done
- `//@ upstream:` sections replaced by `//@ rewritten-from: libtransmission/rpcimpl.{h,cc}`; all `//|` and `// [no-equivalent` lines dropped (5529 -> 2389 lines). Every `[deviation: ...]` and `[p6-fix]` marker kept (same set before and after, checked with a sorted diff). LEDGER rows note `last-1to1 781c5593`.
- `RpcError { code, message, data }` and `RpcResult = Result<Map, RpcError>` replace `ErrorInfo = (Code, Vec<u8>)`/`error_none`. `data` is the one deviation from the design sketch: free-space sends the result it built inside the error (`error.data.result`, golden SESSION id 3/4), so the error has to carry it. torrent-get with ids `recently-active` and no usable fields does the same: it returns `data: args_out`, so the Tr4 reply keeps `arguments.removed` (opus review fix round 1, golden RECENTLY_ACTIVE, D-8421). On JSON-RPC the same data reaches `error.data.result` (`{"error_string":"no fields specified","result":{"removed":[1]}}`), as on base (base rpcimpl.rs:263 and :490 put `args_out` into `error.data.result` for JSON-RPC too); the JSON-RPC key is the snake id `recently_active`, the kebab id matches nothing there (golden cases for both).
- Sync handlers: `enum SyncFn { Session(fn(&mut tr_session, &Map) -> RpcResult), Notify(fn(*mut tr_session, &Map) -> RpcResult) }`. Session kind: free_space, group_get, group_set, session_get, session_stats. Notify kind (raw pointer, reference per call): the rest (see Not done). Async handlers take an owned `Box<Pending>` (`tr_rpc_idle_data` renamed `Pending`, alias kept for the BUG-20 GR test) and answer through `tr_rpc_idle_done` or `Pending::reply(RpcResult)`.
- Both handler tables are `LazyLock<BTreeMap>` built by `handler_table!` rows `key => handler, has_side_effects;`; the table shape `(Option<_>, bool)` is kept so `uns01_tests` runs unmodified.
- Session accessors: `session_rows!` rows `key => |src| getter [, set |tgt, src| { setter }];` (58 rows plus the 2 script rows in the loop). Setters return `Result<(), RpcError>`; `arg_or_err(.., err)` became `arg::<T>(..)?`, `*err = (..)` became `return Err(RpcError::new(..))` (converted mechanically, bodies otherwise unchanged). First row of a key wins, as `entry().or_insert`.
- `arg::<T: TryFrom<i64>>` is the one numeric path; `arg_if` adds a range rule (priority, mode, positive i32). Range-check sites with their own error codes stay explicit: torrent id lookup (no match), file index (FILE_IDX_OOR), tracker id (INVALID_TRACKER_LIST).
- torrent-set: `TorrentSetArgs::parse` reads and range-checks every number first (same key order as `torrent_set_check_args`, first bad key reported); `apply(tor)` runs the setters in upstream order with the per-torrent first-error gate (`gated` closure: gated setters skip after an error, `emit_pending_signals` after each queued setter), tracker setters always run and report only when nothing failed; torrentSet keeps the first torrent error. The list arguments stay lists: their errors depend on the torrent, and a request with no matching torrent must still succeed.
- Helpers return `Result`: make_labels, set_labels, get_file_indices, set_file_priorities, set_file_dls, set_sequential_download_from_piece, add/replace/remove trackers (one `set_announce_list_if_changed`, one `tracker_id`).
- torrent-get: one table `TORRENT_FIELDS` (`torrent_fields!` rows `TR_KEY_x => expr,`, 80 keys) answers both "is the key supported" and the value; the separate 80-key `match` in isSupportedTorrentGetField is gone.

## Re-entrancy: new long-lived `&mut tr_session`
One new place derives a `&mut tr_session` for a whole handler call: `tr_rpc_request_exec_impl` `SyncFn::Session(f) => f(session_mut(session), ..)` (rpcimpl.rs:2275). Before, these handlers took one reference per expression.

| borrow | callees | can they re-enter rpcimpl or the session through a raw pointer? | why not aliased |
|---|---|---|---|
| freeSpace `&mut tr_session` (unused) | tr_sys_path_get_capacity, tr_strerror | no: file system only | session not touched |
| groupGet | bandwidthGroups(), get_limits, are_parent_limits_honored | no: reads of the group map | all reads go through the borrow |
| groupSet | getBandwidthGroup (may insert a group whose parent pointer is derived from this borrow), set_limits/set_desired_speed/set_limited, honor_parent_limits (bandwidth.rs:362, 1170; mutex-guarded fields) | no: no callback, no rpcNotify, no torrent call | the group is session memory reached through the borrow; children are not visited |
| sessionStats | torrents() (session field), torrent_ref(tor).is_running() (torrent allocation, not session memory), stats().cumulative()/current(), piece_speed (top bandwidth) | no: no callback | torrent reads touch only torrent memory; session reads go through the borrow |
| sessionGet | the `session_rows!` getters with `&tr_session` reborrowed from it (field reads, sess_get! getters, blocklist rule count, units, free space of the download dir) | no: getters do not notify or call torrents | shared reborrow; getters read through it |

The exec function keeps the raw `session` and does not use it while the `&mut` lives; the callback (`tr_rpc_idle_done`) runs after the handler returns.

Notify kind keeps the raw pointer: queue_move_*, torrent_start/start_now/stop/remove/reannounce/verify, torrent_set, torrent_set_location, session_set, session_close (rpcNotify; its callback may re-enter the session and this module through `this` or a stored pointer) and torrent_get (tr_torrentStat and the torrent C-API reach the session through `tor.session`). They take references per call as before (session_ref/session_mut/torrent_ref/torrent_mut).

## Not done (with file:line and home)
- Notify handlers as `&mut tr_session` (rpcimpl.rs:394 notifyBatchQueueChange, 860 torrentGet, 1178 torrentSet, 1192 torrentSetLocation, 2091 sessionSet, 2140 sessionClose, queue/start/stop handlers 400-500): needs rpcNotify to queue notifications instead of calling back while the session is borrowed, and torrents to stop reaching the session through `tor.session`. Home: RW-19 (raw-receiver members become `&mut self` once notifications are queued).
- sessionSet passes `session_mut(session)` to each setter (rpcimpl.rs:2091); a few setters re-enter through raw pointers derived from it (`setDefaultTrackers__raw` at rpcimpl.rs:1812, the session setters behind `sess_set!`). Pre-existing (was `&mut *session`), same aliasing class. Home: UNS-18 rest (sess_set!/sess_get!, session_ref/session_mut sites at rpcimpl.rs:303-353) with RW-17/RW-19 for the session.rs signatures.
- getTorrents returns raw pointers (rpcimpl.rs:355), `tr_torrentStat` deref (829, 840), `owned_done` AssertSend (2192), rename `Box::from_raw` (1209): unchanged; home UNS-18 rest.
- torrent-add keeps `torrent_add_check_args` + validated `try_from(..).unwrap_or_default()` (rpcimpl.rs:1459, ~1510-1548) instead of a `TorrentAddArgs`; behaviour is the same; home: UNS-18 rest (same file, small).
- Finding (pre-existing, pinned by the golden, not fixed because bytes must not change): group_set does not range-check `speed_limit_up`/`speed_limit_down`; -1 reads back as 18446744073709552 (rw22_regress SESSION ids 13 and 15). Home: COORD decision (BUG-19 follow-up row).

## Tests (before -> after)
- Group: `cargo test -p libtransmission --lib -- tests::rpc_test tests::api_compat_test tests::phase6_regress tests::rw22_regress rpcimpl::` (test-threads 4).
- Before (base + new goldens): 49 passed, 0 failed, 2 ignored: ci-logs/A78-RW22-before.log (also 3 x rw22 at 8 threads, all ok).
- After: 49 passed, 0 failed, 2 ignored: ci-logs/A78-RW22-after.log.
- New tests (tests::rw22_regress, 4 tests, 65 pinned responses): GoldenDispatch (request validation, notifications, method lookup, empty ids), GoldenSession (free-space incl. error with result data, session-set range errors, Tr4 session-set/get conversion incl. int->bool and int->real, group-set/get, torrent-add errors, set-location errors), GoldenTorrent (torrent-set arg checks and per-setter errors, Tr4 torrent-set, torrent-get object/table/Tr4, rename-path error), GoldenTorrentGetKeySet (the 80 supported keys, unknown keys dropped). Tracker ids come from a process-wide counter, so `"id":N,"scrape"` is masked in the comparison.
- Changed lines of existing tests: none (rpc_test, api_compat_test, phase6_regress, uns01_tests unmodified).
- clippy -p libtransmission --all-targets -D warnings: rc 0 (ci-logs/clippy-A78-RW22.log). devcheck: 0 findings (after the header comment fix, comment-only commit). `cargo fmt --all --check`: rc 0. utils and daemon build.
- ASan `scripts/asan.sh test tests::rpc_test tests::api_compat_test tests::phase6_regress tests::rw22_regress rpcimpl`: rc 0; rpcimpl clean, the four test groups LEAK(harness) only (accepted class): ci-logs/asan-A78-RW22.log, .rc.

## Unsafe (scripts/count-unsafe.sh)
- Before: TOTAL 1862 (production 1359, test 503); rpcimpl.rs 34, rpc_test.rs 10.
- After: TOTAL 1861 (production 1358, test 503); rpcimpl.rs 33, rpc_test.rs 10.
- The one fewer is sessionSet's `unsafe { &mut *session }`, now `session_mut(session)`: moved into the existing bridge, so 0 removed, 1 concentrated (D-685). No unsafe added.
