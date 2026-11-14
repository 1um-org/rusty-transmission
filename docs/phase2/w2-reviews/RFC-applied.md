# RFC applied: review-fix pass for R10, R11, R12 and RULEBOOK 1.3 items 7, 9, 18

Scope: `announce_list_test.rs`, `clients_test.rs` (R10); `json_test.rs`, `magnet_metainfo_test.rs`, `web_utils_test.rs` (R11); `remove_test.rs`, `torrent_files_test.rs` (R12); `torrent_metainfo.rs` (item 18). Several R10-R12 findings were already fixed in the tree by earlier passes (RFA, LB/BFB); each such line says so and was checked against the current code. Byte-exact literal check: the char stream of every string literal in json, magnet, web and clients (after C escape decoding) and in announce_list matches its upstream file, apart from the `#include` paths, the `{:s}` to `{}` format and the asset path.

## R10 (announce_list_test.rs, clients_test.rs)
- A-1 (`auto constexpr` locals written `let`, R4.20) -> not applied: R4.20 maps a local `constexpr` to "const item or `let`", so both forms conform; the choice is open as RB-1 for COORD.
- A-2 (`EXPECT_TRUE!(announce_list.iter().eq(...))` not the listed form) -> not applied: it is already the 1.3 item 7 form (`a.iter().eq(b.iter())`).
- A-3 (DEV `announce_list_test.001` points at line 445) -> applied: `CORRECTION announce_list_test.001` appended to DEVIATIONS.md (upstream line 444).
- C-1 (`tr_clientForId` `char*` buffer cast vs callee signature) -> applied (already in tree): `clients.rs` takes `*mut c_char` (RFA item 8), and the call site matches it.
- C-2 (`#include <cstddef>` tagged as C++ standard library) -> applied: tag changed to `[no-equivalent: #include of C/C++ standard library]`.
- C-3 (`b"..."` for `\xNN` >= 0x80 literals, cosmetic) -> not applied: already conforms with 1.3 item 9 (`b"..."` with the same escapes); nothing to change.

## R11 (json_test.rs, magnet_metainfo_test.rs, web_utils_test.rs)
- J-1 (`serde.parse(&json)` on a `std::string` picks ordinal 2, `parse(CharSpan const&)`) -> applied: three sites now call `parse__2(&json)` (OVERLOADS.tsv variant ordinal 2; variant.h:528).
- J-2 (free-text tag for `::testing::TestWithParam<char const*>::SetUp/TearDown`) -> not applied: no RULEBOOK rule covers a gtest base call in a parameterised fixture (RB-1 for COORD); dropping the call is behaviour-preserving and the tag is kept.
- J-3 (`Option<std_locale>` vs R4.15 `shim::locale`) -> not applied: the shim exports `std_locale` (shim/mod.rs:40); renaming needs a shim or rule decision (RB-2 for COORD).
- J-4 (`&b"\xf0..."[..]` where `sv!` is named) -> not applied: already conforms with 1.3 item 9 (`b"..."` with the same escapes, typed `&[u8]`).
- J-5 (`resize(n, 0)` vs `resize(n, Default::default())`) -> applied (R4.15 row, strings-containers.md:43).
- M-1 (`sv!(concat!(...))` without a gap tag, magnet_metainfo_test.rs:48, 58, 71, 80) -> applied: one literal on the statement's line (1.3 item 9); 4 sites.
- W-1, W-2, W-3 (`http://` dropped from three literals, web_utils_test.rs:289, 309, 329) -> applied (already in tree): the three literals now carry `http://` and match web-utils-test.cc:144, 153, 162 in the literal stream check.
- W-4 (`unsafe { &*keyvals[it].N }` where `query_entries` returns `Vec<(&[u8], &[u8])>`, no raw pointer) -> applied: `unsafe` and the 14 SAFETY lines removed; `&*keyvals[it].N` is safe Rust. (The unsafe in `query_entries` itself, web_utils.rs:976, is outside this pass.)
- W-5 (`sv!(concat!(...))` at web_utils_test.rs:194, 219) -> applied: one literal per site (1.3 item 9); 2 sites.
- W-6 (`b"\xff"` table entries) -> not applied: already conforms with 1.3 item 9.

## R12 (remove_test.rs, torrent_files_test.rs)
- remove_test.rs:361 (wrong note on which `tr_sys_path_is_same` overload C++ picks) -> applied (already in tree): the note now states the non-template is chosen because the `decltype(&T::c_str)` template is removed for `char const*`; no gap tag exists.
- remove_test.rs:622 (same, `tr_sys_path_rename`) -> applied (already in tree), as 361.
- remove_test.rs:397 (`depthFirstWalk` private, cross-module call fails) -> applied (already in tree): `test_fixtures.rs:88` is `pub fn`.
- remove_test.rs:353 (C string cast `parent as *const u8` for the `tr_strbuf` tuple) -> not applied: the form belongs in the `tr_strbuf` glue (`tr_strbuf.rs`, outside this pass's file list); the pointer cast is allowed by R4.13.
- torrent_files_test.rs:181, 194, 211, 224 (`EXPECT_EQ` rewritten to `.sv()` with a wrong gap tag) -> applied (already in tree): the current code is the direct `EXPECT_EQ!(filename, *found.as_ref().unwrap().filename())` with no gap tag and no rewrite, so no DEV entry is needed.
- torrent_files_test.rs:2 (unused `c_char` import) -> applied: `use std::ffi::c_void;`.

## RULEBOOK 1.3 items
- Item 7 (free `std::begin/end/size/empty/data`, `std::equal`): no change needed; no free std calls remain in the seven test files outside `//|` lines.
- Item 9 (adjacent string literals collapsed; `[gap: adjacent string literal concatenation]` tags removed): applied to json_test.rs (4 sites, 4 tags removed), magnet_metainfo_test.rs (4 sites), web_utils_test.rs (2 sites). `"..."sv` with `\xNN` >= 0x80 already uses `b"..."` (clients_test.rs, json_test.rs, web_utils_test.rs).
- Item 18 (enumerator consts after their own `//|` line, each in its own `impl E { ... }`): applied to torrent_metainfo.rs for `tr_torrent_metainfo__BasenameFormat` (`Hash`, `NameAndPartialHash`) and `MetainfoHandler__State` (`UsePath`, `FileTree`, `Files`, `FilesIgnored`, `PieceLayers`); the newtype stays after `//| };`. Same form as api_compat.rs `Style`.

## Verification
- `target/host/debug/line-check --upstream upstream` on the eight files: OK.
- `scripts/ci.sh` (`ci-logs/ci-run-p2w2-RFC.log`): CI PASSED, exit 0.
- `cargo test --workspace` (`ci-logs/cargo-test-p2w2-RFC.log`): exit 0, no failures.
- `tools/pass-compare/pass_compare.py` over the 24 test files of the RFB run (`ci-logs/pass-compare-p2w2-RFC.txt`): 225/225 passed, 0 failed, 0 missing (4 extra on timer-test, as in RFB).
