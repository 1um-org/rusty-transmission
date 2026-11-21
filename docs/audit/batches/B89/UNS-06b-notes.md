# UNS-06b notes (B89, D-19027)

Base f3c2ce21, branch B89-U6.

## Items
- (a) `tr_web::create` returns `Box<tr_web>` already (UNS-06); no Option handling is left at any caller. Nothing to change.
- (b) `tr_web__FetchResponse` has no `user_data` and `new()` takes no arguments (4 fields: status, body, primary_ip, did_connect, did_timeout via Default) already. Nothing to change.
- (c) done. `tr_webGetResponseStr(code: i64)` returns `&'static CStr` (safe `c"..."` literals) instead of `*const c_char`. A `CStr` and not a `&[u8]` because `rpc_server::reply` takes `&CStr` (no new unsafe, no allocation); callers read `.to_bytes()`.
- (d) NOT done, deferred. The webseed task state (`TaskSlab`, `is_banned_`, `base_url`) is reached from the fetch callbacks through `Core::with_peer` (one `unsafe { &mut *p }`), and `Core::publish` / `on_idle` pass the same address to the swarm callback and `tr_peerMgrGetNextRequests_raw` as the peer identity. Moving the tasks into `Core` would not remove that address: rejection and request bookkeeping write `tr_peer::active_requests`, which belongs to the peer object the swarm owns, and the events carry the peer pointer. A real removal needs the peer identity handed out as a handle (RW-15 family), not a change local to webseed.rs. webseed.rs unchanged (11 unsafe before and after).

## Unsafe (keyword count, grep `\bunsafe\b`, base -> now)
| file | before | after |
| announcer_http.rs | 6 | 5 |
| rpc_server.rs | 52 | 51 |
| rpcimpl.rs | 28 | 24 |
| utils/src/show.rs | 3 | 2 |
| web_utils.rs, web.rs, webseed.rs | 0, 9, 11 | 0, 9, 11 |
Production -7 (all real removals: the `response_str_to_sv` helper, `response_text`, 4 blocks in rpcimpl (the 4th emptied by review), 1 in show.rs); tests 0 change.

## Caller lines changed
- announcer_http.rs ~:249, ~:1038 (`response_str.to_bytes()`), helper `response_str_to_sv` deleted.
- rpc_server.rs ~:1207 `response_text` returns `tr_webGetResponseStr(code as i64)`.
- rpcimpl.rs ~:1294, :1347, :1440, :1462 (`.to_bytes()`), import `cstr_to_sv` dropped.
- utils/src/show.rs :709 (`.to_bytes()`).

## Existing tests: no line of an existing test changed. New: tests/uns06b_regress.rs (4 tests), one line in tests/mod.rs.
