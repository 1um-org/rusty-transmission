# TT5k-4: torrent-metainfo-test.cc (tag 4.1.4) -> crates/libtransmission/src/tests/torrent_metainfo_test.rs

Role TT (D-136, brief docs/phase2/w5-notes/TT5k-common.md). Whole file, one part, 271 lines. Line check: OK (271 lines).

## Counts
- TEST_F: upstream 13, Rust 13 (magnetLink, bucket, parseBencFuzzRegressions, parseBencFuzz, AndroidTorrent, ctorSaveContents, magnetInfoHash, HoffmanStyleWebseeds, GetRightStyleWebseedList, GetRightStyleWebseedString, piecesKeyTest, pathKeyTest, utf8Test).
- EXPECT_*: upstream 42, Rust 42. ASSERT_*: 0 and 0. No assertion weakened or dropped.
- unsafe: 7 blocks, each with a SAFETY line. Five are plain statements (inline unsafe, D-130 (d)3: `let set`, `let metainfo`, two `let saved`, and `(*ctor).save` in the first ctor test). Two are hoisted out of macro arguments per Item 36 (`let info_dict_offset`, `let info_dict_size`), each with its own SAFETY line.
- No DEVIATIONS.md rows: the file has no `fmt` replacement sites (`format!` is std, used with `&str` asset dir).

## Platform branch (utf8Test)
- `#if (defined(__APPLE__) && defined(__clang__))` / `GTEST_SKIP();` / `#endif` is an inactive platform branch on the Linux target (R4.27, D-124 (3)). Kept as `//|` lines, block tag `[no-equivalent-block: out-of-scope platform]` on the `#if` line, body not translated. The D-136 wording ("kept with the same condition") was read as the R4.27 form; the Linux test body runs unconditionally.

## Test deviations ([deviation: test], listed for review)
- piecesKeyTest, `static auto constexpr Path = LIBTRANSMISSION_TEST_ASSETS_DIR "/perfect-pieces.torrent"sv`: `let Path = format!(..).into_bytes();` (runtime &str concatenation, 9.6).
- utf8Test, `tr_pathbuf{ LIBTRANSMISSION_TEST_ASSETS_DIR "/bad-utf8-path.torrent"sv }`: `let src_filename = format!(..).into_bytes();` (one-part pathbuf replaced by its bytes).

## Signatures used (Rust definition)
- tr_torrent_metainfo: `new` (torrent_metainfo.rs:464), `parse_benc(&[u8], Option<&mut tr_error>)` (:1872), `parse_torrent_file(&[u8], Option<&mut Vec<u8>>, Option<&mut tr_error>)` (:1932), `file_count` (:75), `file_subpath` (:93), `info_dict_size` (:307), `info_dict_offset` (:317). `tm.base` is `tr_magnet_metainfo` (torrent_metainfo.rs:449).
- Inherited from tr_magnet_metainfo (reached through `.base`): `parseMagnet(&[u8], Option<&mut tr_error>)` (magnet_metainfo.rs:532), `announce_list()` non-const `&mut` overload (:87; OVERLOADS.tsv:84, metainfo is non-const), `magnet()` (:447), `webseed_count` (:67), `webseed(usize)` (:77).
- `tr_announce_list::size` (announce_list.rs:164).
- Ctor: `tr_ctorNew` (torrent_ctor.rs:699), `tr_ctorFree` (:707), `tr_ctorSetMetainfoFromFile(&mut tr_ctor, *const c_char, Option<&mut tr_error>)` (:719), `tr_ctorGetMetainfo` (:918), `tr_ctor::save(&self, &[u8], Option<&mut tr_error>)` (torrent_ctor.rs:643).
- `tr_file_read` (utils.rs:650); `tr_sys_path_remove__2<T: HasCStr>` (file.rs:399; OVERLOADS.tsv:60 ordinal 2, `T const&`, tr_pathbuf argument).
- `tr_rand_int<T>` (crypto_utils.rs:497, `1024u32`), `tr_rand_buffer(*mut c_void, usize)` (crypto_utils.rs:1033), `tr_base64_decode` (crypto_utils.rs:789).
- `tr_logSetLevel` (log.rs:532), `TR_LOG_OFF` (log.rs:56).
- `Sandbox::createSandbox` (test_fixtures.rs:291), `shim::gtest::TempDir` (shim/gtest.rs:79), `c_str(&[u8])` (shim/strings.rs:128, via `use crate::shim::strings::*`), `tr_strbuf::new__2` (tr_strbuf.rs:128), `sv!` (shim/strings.rs:9).
- Fixture: `this.session_` (SessionTest; `session_` is a direct member, `base` is SandboxedTest). Tests that do not use the fixture take `|_this|` (D-127 (c)).

## Things for the build-fix to reconcile (not compiled here, no cargo per brief)
- `tr_pathbuf::new__2((sv!(..), &b'/', name))` and `(&sandbox, sv!(..))` rely on the tr_strbuf__Arg impls for `&[u8]`, `&Vec<u8>`, `&u8`.
- `EXPECT_EQ!(MagnetLink, metainfo.base.magnet())` compares `&[u8]` with `Vec<u8>`; `EXPECT_EQ!(sv!(..), tm.file_subpath(0))` compares `&[u8]` with `&Vec<u8>`, as magnet_metainfo_test.rs:111 does.
- `struct LocalTest` and `const Tests` are declared inside the TEST_F closure (fn-body items); `macro_rules! BEFORE_PATH` / `AFTER_PATH` are module-level and used inside `concat!`.
- `tr_rand_int(1024u32) as usize` in `buf.resize(..., 0)`; `buf` is `Vec<u8>` (upstream `std::vector<char>`).
- Unused `this` in tests that do not use the fixture is `_this`; `c_void` imported with `use std::ffi::c_void;` (not an upstream include).
