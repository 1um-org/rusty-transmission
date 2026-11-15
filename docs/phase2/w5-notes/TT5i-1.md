# TT5i-1 notes (Phase 2 Wave 5, sub-wave 5i, test translator)

Files:
- `crates/libtransmission/parts/rpc_test.cc.01.rs.part`: upstream `tests/libtransmission/rpc-test.cc` lines 1-331 (includes, `RpcTest = SessionTest`, anonymous-namespace helper `makeRequest`, TEST_F EmptyRequest .. idAsync). Starts with `use crate::*;`, then the `//@` line. Parts .02 (332-622) and .03 (623-941) are TT5i-2/3.

Verification: 331 `//|` lines (= range length), 1 `//@` line. Assembled with `line-check scaffold` lines 332-941 (scratch `TT5i-1/assembled.rs`): `line-check --upstream upstream` prints `OK (1 sections, 941 lines)`. No cargo run. No `lib.rs`, `tests/mod.rs` or module edits. DEVIATIONS.md not touched: no fmt/cerr sites in 1-331, so no DEV rows (ids rpc_test.001-049 unused in this part).

## Counts vs upstream (1-331)

| Item | Upstream | Rust part |
|---|---|---|
| TEST_F | 7 | 7 (`RpcTest_EmptyRequest`, `RpcTest_NotArrayOrObject`, `RpcTest_JsonRpcWrongVersion`, `RpcTest_idSync`, `RpcTest_idWrongType`, `RpcTest_tagSyncLegacy`, `RpcTest_idAsync`) |
| EXPECT_*/ASSERT_* total | 61 | 61 |
| EXPECT_EQ | 27 | 26 + 1 converted to `EXPECT_TRUE!(result.is_none())` (line 68) |
| EXPECT_NE | 3 | 1 (`EXPECT_NE!(std::ptr::null_mut(), tor)`) + 2 converted to `EXPECT_TRUE!(x.is_some())` |
| EXPECT_TRUE | 4 | 4 + 3 converted (above) = 7 |
| ASSERT_NE | 14 | 0 (all converted to `ASSERT_TRUE!(x.is_some())`, RULEBOOK R4.10) |
| ASSERT_TRUE | 13 | 13 + 14 converted = 27 |
| `break;` in switch | 10 | 10, each tagged `[no-equivalent: trailing break; ...]` |

Gaps (`[gap:`): none. Test deviations (`[deviation: test]`): 1 (line 37 of part, `makeRequest` serde). DEV ids: none. UB ids: none.

## Non-rule forms (no tag unless noted)

- `tr_variant_serde::json().inplace()` borrows a temporary: bound to `serde_tmp` first, tagged `[deviation: test]` (the only tag).
- `auto const* const p = response.get_if<T>()` is `get_if__2` (shared overload, `Option<&T>`); `response_map->f(...)` on that const pointer uses the `__2` const overloads (`find_if__2`, `find__2`, `end__2`) and `response_map.unwrap()` as the pointer deref.
- `std::end(map)` is `end__2()` (usize position, R4.15). `find(...)` returns a usize position.
- `*opt` is `.unwrap()`; `ASSERT_NE(p, nullptr)` / `EXPECT_EQ(p, nullptr)` / `EXPECT_TRUE(opt)` on Options use `is_some()` / `is_none()`.
- `char const*` literals passed to `try_emplace` (`"1.0"`, `"files-filled-with-zeroes/512"`, `"512_test"`) are `c"...".as_ptr()`: upstream `operator=(Val value)` decays the array to `char const*` (variant.rs:571-590 `*const c_char` impl).
- `"..."sv` values are `sv!("...")` (`&[u8]`, variant.rs `&'a [u8]` impl).
- `switch (request_id.index())` is `match tr_variant__Type(request_id.index() as u8)` (precedent variant.rs `visit`/`value_if`); `case X:` labels are the associated consts `tr_variant::X`; empty group `case A: case B:` is `A | B =>`.
- Integer literals passed to `tr_variant::new__2` (e.g. `12345`, `0.5`, `true`) are unsuffixed: `i32`/`f64`/`bool` fallback, stored as i64/f64 by the Val impls (same as C++ `int`).
- `nullptr` element is `tr_variant::new__2(shim::nullptr_t)` (precedent variant_test.rs:797).
- `std::promise<tr_variant>{}` is `shim::Promise::<tr_variant>::new()`; `get_future`, `set_value(&mut self, v)`, `Future::get(self)` (shim/conc.rs:425-484).
- `tr_torrentRemove(tor, false, nullptr, nullptr)` is `tr_torrentRemove(tor, false, None, std::ptr::null_mut())` (transmission.rs:1215 re-export; `tr_fileFunc = Option<fn..>`, transmission.rs:1211).

## Rule-mandated closure captures (D-040 / R4.16, not deviations)

`Box<dyn FnMut(...)>` is `'static` (`tr_rpc_response_func`, rpcimpl.rs:96), so each `[&response]` / `[&promise]` lambda becomes a `move` closure over a raw pointer taken just before the call (`response__p`, `promise__p`), with `// SAFETY:` above the `unsafe` use. Eight sites: makeRequest, EmptyRequest, NotArrayOrObject, JsonRpcWrongVersion, idSync, idWrongType, tagSyncLegacy, idAsync (promise).

## Helpers and names written in part .01 (for .02 / .03)

| Upstream | Rust (part .01) | Notes |
|---|---|---|
| `using RpcTest = SessionTest;` | `pub type RpcTest = SessionTest;` (module level) | `TEST_F!(RpcTest, name, \|this\| {...})`; `this: &mut SessionTest`; test names `RpcTest_<name>` |
| `[[nodiscard]] std::string makeRequest(tr_session* session, std::string_view const jsonreq)` (anonymous namespace, lines 33-53) | `fn makeRequest(session: *mut tr_session, jsonreq: &[u8]) -> Vec<u8>` (private, no `pub`, anonymous-namespace tag) | `[[nodiscard]]` dropped. Use in .03 as `makeRequest(this.session_, Input)` (upstream `makeRequest(session_, Input)`). |
| `static auto constexpr Request = ""sv;` (local, EmptyRequest) | `const Request: &[u8] = sv!("");` (local to the test) | not a helper |

Fixture fields used by the tests (not declared here): `this.session_` (`pub(crate) session_: *mut tr_session`, test_fixtures.rs:1101); `this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete)` (`impl SessionTest`, test_fixtures.rs:743, returns `*mut tr_torrent`); `SessionTest__ZeroTorrentState` (test_fixtures.rs:685).

## Signatures used (Rust definition file:line)

- `tr_rpc_request_exec(session: *mut tr_session, request: &mut tr_variant, callback: Option<tr_rpc_response_func>)` (rpcimpl.rs:5294); `tr_rpc_request_exec__2(session, request: &[u8], callback)` (rpcimpl.rs:5317) used for `""sv` (EmptyRequest); makeRequest and the other tests use the `tr_variant&` form.
- `tr_rpc_response_func = Box<dyn FnMut(*mut tr_session, tr_variant)>` (rpcimpl.rs:96).
- `Version: &[u8]` (rpcimpl.rs:44) for `JsonRpc::Version`.
- `tr_variant::new()` (variant.rs:443), `tr_variant::new__2<Val: tr_variant__Val>(value)` (variant.rs:471), `tr_variant::unmanaged_string__2(key: tr_quark)` (variant.rs:552), `tr_variant::index(&self) -> usize` (variant.rs:644), `merge(&mut self, that: &tr_variant)` (variant.rs:1693), `get_if__2::<Val: tr_variant__Alt>(&self) -> Option<&Val>` (variant.rs:729), `value_if__2::<Val: tr_variant__ValueIf>(&self)` (variant.rs:850), `operator_index(&mut self, key: &tr_quark) -> &mut tr_variant` (on `tr_variant__Map`, variant.rs:296).
- `tr_variant__Map::new()` (variant.rs:90), `new__2(n_reserve: usize)` (variant.rs:103), `find__2(&self, key) -> usize` (variant.rs:192), `end__2(&self) -> usize` (variant.rs:155), `find_if__2::<Type: tr_variant__Alt>(&self, key) -> Option<&Type>` (variant.rs:380), `value_if::<Type: tr_variant__ValueIf>(&self, key) -> Option<Type>` (variant.rs:392), `try_emplace<Val: tr_variant__Val>(&mut self, key, val)` (variant.rs:319).
- `tr_variant__Vector = Vec<tr_variant>` (variant.rs:82); `tr_variant__Type(pub u8)` with assoc consts `tr_variant::IntIndex` etc. (variant.rs:68-80).
- `tr_variant_serde::json() -> tr_variant_serde` (variant.rs:1191); `inplace(&mut self) -> &mut tr_variant_serde` (variant.rs:1218); `parse(&mut self, input: &[u8]) -> Option<tr_variant>` (variant.rs:2374); `to_string(&self, var: &tr_variant) -> Vec<u8>` (variant.rs:2412).
- `tr_torrentRemove(tor: *mut tr_torrent, delete_flag: bool, delete_func: tr_fileFunc, delete_user_data: *mut c_void)` (torrent.rs:4417, re-exported transmission.rs:1215).
- `shim::nullptr_t` unit struct (shim/slice.rs:101); `shim::Promise<T>` (shim/conc.rs:425-462), `Future<T>::get(self)` (shim/conc.rs:484).
- `sv!` (shim/strings.rs:9, `.as_bytes()`); EXPECT_/ASSERT_ macros (shim/gtest.rs:322-400); `TEST_F!` (shim/gtest.rs:743).
- `TR_KEY_*`: quark.rs (all 15 used keys present).

## Build-fix reconcile points

- `use crate::session::tr_session;` is placed after the `struct tr_session;` forward declaration (tag `forward declaration`): transmission.rs:20 imports it privately, so the transmission glob does not provide it.
- `Version` comes from `use crate::rpcimpl::*;`.
- The `makeRequest` helper is a private free fn in the module; .02/.03 call it unqualified.
- `unused` warnings only: none expected. `let mut` on locals that are only read is allowed crate-wide.
