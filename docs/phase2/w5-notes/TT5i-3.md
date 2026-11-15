# TT5i-3 notes (Phase 2 Wave 5, sub-wave 5i, test translator)

File: `crates/libtransmission/parts/rpc_test.cc.03.rs.part`: upstream `tests/libtransmission/rpc-test.cc` lines 623-941 (TEST_F sessionGet, torrentGet, torrentGetLegacy; `namespace free_space_test` with relativeFreeSpaceError, relativeFreeSpaceErrorLegacy, the two `DISABLED_` tests; closing `} // namespace libtransmission::test`). No `//@` line. Parts .01 and .02 are not edited.

Verification: 319 `//|` lines (= range length). Assembled `cat` of parts .01 + .02 + .03 in `TT5i-3/assembled_rpc.rs` (scratch): `line-check --upstream upstream` prints `OK (1 sections, 941 lines)`. No cargo run. No lib.rs, tests/mod.rs or module edits. DEVIATIONS.md not touched: the range has no fmt/cerr/tr_log sites, so no DEV rows (ids rpc_test.100-149 unused in this part).

## Counts vs upstream (623-941)

| Item | Upstream | Rust part |
|---|---|---|
| TEST_F | 7 | 7 (`RpcTest_sessionGet`, `RpcTest_torrentGet`, `RpcTest_torrentGetLegacy`, `RpcTest_relativeFreeSpaceError`, `RpcTest_relativeFreeSpaceErrorLegacy`, `RpcTest_DISABLED_wellFormedFreeSpace` (ignored), `RpcTest_DISABLED_wellFormedLegacyFreeSpace` (ignored)) |
| EXPECT_EQ | 10 | 10 |
| EXPECT_NE | 3 | 3 (`EXPECT_NE!(std::ptr::null_mut(), tor)`) |
| ASSERT_NE | 10 | 0 (all converted to `ASSERT_TRUE!(x.is_some())`, R4.10) |
| ASSERT_TRUE | 2 | 2 + 10 converted = 12 |
| EXPECT/ASSERT total | 25 | 25 |

Gaps (`[gap:`): none. Test deviations (`[deviation: test]`): 2 (both `std::set_difference` into `std::inserter`, see below). fmt DEV ids: none. UB ids: none.

## Non-rule forms

- `std::set<tr_quark>` is `BTreeSet<usize>` (strings-containers.md:51; `tr_quark = usize`, quark.rs:25). `std::set{begin,end}` is `ExpectedKeysUnsorted.iter().copied().collect::<BTreeSet<tr_quark>>()`.
- `std::set_difference(a, b, ..., std::inserter(v, ...))` is not in the rulebook table, so it is `[deviation: test]`: `v.extend(a.difference(&b).copied())` (BTreeSet::difference yields the same sorted difference). The `auto missing_keys = std::vector<tr_quark>{};` declaration keeps its own Rust line, so the append semantics match upstream. Two sites (missing_keys, unexpected_keys).
- `static auto constexpr ExpectedKeysUnsorted = std::array{...}` is a local `const ExpectedKeysUnsorted: [tr_quark; 62]` (62 elements, counted from the upstream lines).
- `auto* ptr = response.get_if<T>()` on a non-const object uses the mutable overloads: `get_if` (variant.rs:665, `Option<&mut Val>`), `find_if` (variant.rs:367, `Option<&mut Type>`), `value_if` on the map (variant.rs:392). Part .01 used the `__2` shared overloads because its pointers were `auto const*`.
- An `Option<&mut T>` that is used more than once is rebound after its `ASSERT_TRUE!(x.is_some())`: `let response_map = response_map.unwrap();` (the ASSERT returns first if it fails). Single-use pointers call `.unwrap()` inline.
- `for (auto const& [key, val] : *args_map)` is `for (key, _) in args_map.unwrap().iter()` (Map::iter, variant.rs:424, yields `(&tr_quark, &tr_variant)`); `val` is unused.
- `(*torrents)[0]` is `torrents[0]` on the `&mut Vec<tr_variant>`; `size(*torrents)` is `torrents.len()`.
- `EXPECT_EQ(1UL, ...)` is `EXPECT_EQ!(1, ...)` (unsuffixed literal infers usize). `EXPECT_EQ(decltype(v){}, v)` is `EXPECT_EQ!(Vec::<tr_quark>::new(), v)`.
- `EXPECT_EQ(Expected, actual)` with `string_view` vs `std::string` is `&[u8]` vs `Vec<u8>`: `__gt_cmp` compares `*l == *r` (shim/gtest.rs:300-319), and `&[u8] == Vec<u8>` exists in std.
- `tr_torrentRemove(tor, false, nullptr, nullptr)` is `tr_torrentRemove(tor, false, None, std::ptr::null_mut())` (as part .01).
- Raw JSON literals `constexpr std::string_view X = R"json(...)json";` are `const X: &[u8] = sv!(r#"..."#);` placed after the last `//|` line (api_compat_test.rs:30-37 precedent). The `R"json(` delimiters are dropped.
- Raw-string concatenation with `RPC_NON_EXISTENT_PATH` (`")json" RPC_NON_EXISTENT_PATH R"json("`): the four `WellFormed*` values are file-scope `constexpr`, which become Rust `const`, and a `const` cannot call `concat()`. The Linux path value is folded into each literal (one literal, R4.15). Consequence: `pub const RPC_NON_EXISTENT_PATH: &[u8]` (the `#define` line, R4.22) is never used, so rustc will emit a `dead_code` warning for it (build-fix may add `#[allow(dead_code)]` or accept the warning; no behaviour change).
- `namespace free_space_test { ... }` is a nested named namespace under the flattened `libtransmission::test`, so it is `pub mod free_space_test { use super::*; ... }` (names.md:55). Its `namespace` head line has no tag (structural); its closing `} // namespace free_space_test` is the Rust `}`. The `use super::*;` brings in `RpcTest` and the private `makeRequest` (names.md:57 form).
- `#ifdef _WIN32` / `#else` / `#endif` (RPC_NON_EXISTENT_PATH): the `#ifdef` line carries the block tag `[no-equivalent-block: out-of-scope platform]` (R4.27, platform-configuration rule, D-124 (3)); the inactive `#define` and comment lines are untranslated `//|` lines; the `#else` line is `[no-equivalent: preprocessor directive]`; the active `#define` is the Rust `pub const` (R4.22). `#undef RPC_NON_EXISTENT_PATH` is `[no-equivalent: preprocessor directive]`.
- `TEST_F(RpcTest, DISABLED_x)` is `TEST_F!(#[ignore] RpcTest, DISABLED_x, |this| {...})` (tests-gtest.md:24, D-038).
- `makeRequest(session_, Input)` is `makeRequest(this.session_, Input)`, the signature from part .01 (`fn makeRequest(session: *mut tr_session, jsonreq: &[u8]) -> Vec<u8>`).

## Rule-mandated closure captures (D-040 / R4.16)

Three closures (sessionGet, torrentGet, torrentGetLegacy) use the `response__p` raw-pointer form, same as part .01, with a `SAFETY` line above each `unsafe` use.

## Signatures used (Rust definition file:line)

- `tr_variant::new()` (variant.rs:443), `tr_variant::new__2(val)` (variant.rs:471), `tr_variant::unmanaged_string__2(key)` (variant.rs:552), `tr_variant::index`, `merge` (see part .01 notes).
- `tr_variant__Map::new__2(n_reserve: usize)` (variant.rs:103), `try_emplace<Val: tr_variant__Val>(&mut self, key, val)` (variant.rs:319), `find_if<Type>(&mut self, key) -> Option<&mut Type>` (variant.rs:367), `value_if<Type>(&self, key) -> Option<Type>` (variant.rs:392), `iter(&self)` (variant.rs:424).
- `tr_variant__Vector::new()` (`Vec<tr_variant>`, variant.rs:82), `tr_variant__Val` for `tr_variant__Vector` (variant.rs:629) and `&[u8]` (variant.rs:571).
- `tr_quark = usize` (quark.rs:25); `tr_quark_get_string_view(q) -> &'static [u8]` (quark.rs:3074); all 73 `TR_KEY_*` names used in the range exist in quark.rs (checked by grep).
- `this.zeroTorrentInit(state: SessionTest__ZeroTorrentState) -> *mut tr_torrent` (test_fixtures.rs:743); `SessionTest__ZeroTorrentState::NoFiles` (test_fixtures.rs:687).
- `sv!` (shim/strings.rs:9, `.as_bytes()`, const-evaluable for the `const X: &[u8]` items).
- `EXPECT_EQ!`/`EXPECT_NE!`/`EXPECT_TRUE!`/`ASSERT_TRUE!` (shim/gtest.rs:300-400); `TEST_F!` with `#[ignore]` leading attribute (tests-gtest.md:24).

## Build-fix reconcile points

- `pub mod free_space_test` declares its own `use super::*;`; the glob reaches part .01's `RpcTest` alias and the private `makeRequest`.
- `RPC_NON_EXISTENT_PATH` is unused after the fold (dead_code warning, see above).
- `const ExpectedKeysUnsorted: [tr_quark; 62]`: the length is hand-counted; a mismatch is a compile error at that line.
- Uses `std::collections::BTreeSet` by full path (no `use` line added to the part).

## Incident

While checking the TR_KEY names, one shell line wrote to `/scratch_keys.txt` in the filesystem root (a mistake on my part; the write was expected to fail for lack of permission) and then tried to remove it. The removal was refused by the safety check and I did not work around it. If `/scratch_keys.txt` exists, it is a stray empty-or-list file that the user should delete by hand. Nothing in the repo was touched by it.
