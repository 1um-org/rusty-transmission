# TT5i-2 notes (Phase 2 Wave 5, sub-wave 5i, test translator)

File: `crates/libtransmission/parts/rpc_test.cc.02.rs.part`: upstream `tests/libtransmission/rpc-test.cc` lines 332-622 (tagAsyncLegacy .. batch, closing `/***` banner). 291 `//|` lines (= range length), no `//@` line. Part .01 not edited; part .03 (623-941) is TT5i-3.

Verification: `line-check scaffold` of 623-941 appended to part .01 + this part (scratch `TT5i-2/assembled.rs`), `target/host/debug/line-check --upstream upstream` prints `OK (1 sections, 941 lines)`. No cargo run. No lib.rs, tests/mod.rs or module edits. DEVIATIONS.md not touched: no fmt/cerr/printf/`_()` sites in 332-622, so no DEV rows (rpc_test.050-099 unused in this part).

## Counts vs upstream (332-622)

| Item | Upstream | Rust part |
|---|---|---|
| TEST_F | 6 (tagAsyncLegacy, NotificationSync, NotificationAsync, tagNoHandler, tagNoHandlerLegacy, batch) | 6 `TEST_F!` |
| EXPECT_*/ASSERT_* total | 76 | 76 |
| EXPECT_EQ | 28 | 27 + 1 converted to `EXPECT_TRUE!(result.is_none())` (tagNoHandler, `EXPECT_EQ(result, nullptr)`) |
| EXPECT_NE | 4 | 2 + 2 converted to `EXPECT_TRUE!(result.is_some())` (batch) |
| EXPECT_TRUE | 3 | 3 + 3 converted = 6 |
| EXPECT_FALSE | 2 | 2 |
| ASSERT_EQ | 1 | 1 (`ASSERT_EQ!(response_vec.len(), 6)`) |
| ASSERT_NE | 17 | 0 (all converted to `ASSERT_TRUE!(x.is_some())`, RULEBOOK R4.10) |
| ASSERT_TRUE | 21 | 21 + 17 converted = 38 |
| `break;` in switch | 0 | 0 |

Gaps (`[gap:`): none. Test deviations (`[deviation: test]`): 1, tagNoHandler `EXPECT_EQ!(error_code.unwrap(), Error::METHOD_NOT_FOUND.0 as i64)` (C++ compares the unscoped `Code` enum with int64_t; trailing tag, same form as settings_test.rs:204). DEV ids: none. UB ids: none.

## Non-rule forms (no tag)

- `char const*` literals passed to `try_emplace` (`"files-filled-with-zeroes/512"`, `"512_test"`, `"sdgdhsgg"`, `"dnfsojnsdkjf"`) are `c"...".as_ptr()` (variant.rs:582 `*const c_char` Val impl), as in part .01.
- `"..."sv` values are `sv!("...")`; `JsonRpc::Version` is `Version` (rpcimpl.rs:44).
- `tr_variant::Map{ N }` is `tr_variant__Map::new__2(N)` (variant.rs:103); `request_map = tr_variant::Map{ N }` reassignments likewise.
- `emplace_back(x)` on `tr_variant::Vector` is `push(tr_variant::new__2(x))`; `reserve(8U)` is `reserve(8)`; `std::size(v)` is `v.len()`.
- `tr_variant{ std::move(vec) }` is `tr_variant::new__2(request_vec)` (variant.rs:629 `Vec<tr_variant>` Val impl).
- `std::end(*response_map)` is `end__2()` (usize position, R4.15); `find(...)` is `find__2` (usize).
- `request_map[TR_KEY_id].merge(x)` is not used in this range (it is in part .01 idSync/idWrongType/idAsync).
- Integer literals passed to `try_emplace`/`new__2` (`12345`, `1`) are unsuffixed (i32 fallback, stored as i64, variant.rs:613).
- Comment-only lines (`// cleanup` x3, the `/***` / `****` / `***/` banner) are `//|` lines with no Rust, as in the license header.

## Rule-mandated closure captures (D-040 / R4.16, not deviations)

Six `[&response]` / `[&promise]` lambdas become `move` closures over a raw pointer (`response__p`, `promise__p`) taken just before the call, with `// SAFETY:` above each `unsafe` use: response in NotificationSync, tagNoHandler, tagNoHandlerLegacy, batch; promise in tagAsyncLegacy and NotificationAsync (the promise closure note matches part .01 idAsync).

## Signatures used (Rust definition file:line)

- `tr_rpc_request_exec(session: *mut tr_session, request: &mut tr_variant, callback: Option<tr_rpc_response_func>)` (rpcimpl.rs:5294).
- `Version: &[u8]` (rpcimpl.rs:44); `Error` module (rpcimpl.rs:48) with `METHOD_NOT_FOUND: Code = Code(-32601)` (rpcimpl.rs:58); `pub struct Code(pub i16)` (rpcimpl.rs:86), so `.0 as i64`.
- `tr_quark_new(str: &[u8]) -> tr_quark` (quark.rs:3039): used as `tr_quark_new(sv!("foo"))`.
- `tr_variant::new()`, `new__2<Val>(value)` (variant.rs:471), `unmanaged_string__2(key)` (variant.rs:552), `get_if__2::<Val: tr_variant__Alt>(&self) -> Option<&Val>` (variant.rs:729), `has_value(&self) -> bool` (variant.rs:654).
- `tr_variant__Map::new__2(n_reserve: usize)` (variant.rs:103), `tr_variant__Vector = Vec<tr_variant>` (variant.rs:82), `tr_variant__Map` (variant.rs:419).
- `try_emplace<Val: tr_variant__Val>(&mut self, key: tr_quark, val: Val)` (variant.rs:319), `find__2(&self, key) -> usize` (variant.rs:192), `end__2(&self) -> usize` (variant.rs:155), `find_if__2::<Type: tr_variant__Alt>(&self, key) -> Option<&Type>` (variant.rs:380), `value_if::<Type: tr_variant__ValueIf>(&self, key) -> Option<Type>` (variant.rs:392).
- `shim::Promise::<T>` (shim/conc.rs:425), `get_future(&mut self) -> Future<T>` (conc.rs:455), `set_value(&mut self, v: T)` (conc.rs:462), `Future::get(self) -> T` (conc.rs:484).
- `this.zeroTorrentInit(state: SessionTest__ZeroTorrentState) -> *mut tr_torrent` (test_fixtures.rs:743); `SessionTest__ZeroTorrentState::Complete` (test_fixtures.rs:685-690).
- `tr_torrentRemove(tor, false, None, std::ptr::null_mut())` (re-export transmission.rs:1215), as in part .01.
- `EXPECT_*!`/`ASSERT_*!` macros: shim/gtest.rs:322-345 (`EXPECT_FALSE!` at gtest.rs:326).

## Build-fix reconcile points

- `Error::METHOD_NOT_FOUND` resolves through `use crate::rpcimpl::*;` (part .01 line 30); `grep` found no other `Error` item in the crate root or transmission re-exports.
- `Version` and `Error` come from `use crate::rpcimpl::*;`; `tr_quark_new` from `use crate::quark::*;`.
- `Some(Box::new(move |...| {...}))` closure coercion to `tr_rpc_response_func` is the same form as part .01 (build-fix checks it once for both parts).
- `unused mut` warnings only (e.g. `let mut tor`); allowed crate-wide.
