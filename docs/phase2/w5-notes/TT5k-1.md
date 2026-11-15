# TT5k-1 notes (blocklist-test, platform-test, torrent-magnet-test)

Brief: docs/phase2/w5-notes/TT5k-common.md. Upstream tag 4.1.4. Line-check: all three OK (blocklist_test.rs 124 lines, platform_test.rs 128, torrent_magnet_test.rs 92). No cargo run.

## Counts (upstream vs Rust)

| File | TEST_F | EXPECT upstream | EXPECT Rust macro uses | DEV rows |
|---|---|---|---|---|
| blocklist_test.rs | 2 (parsing, updating) | 31 | 31 | none (no fmt) |
| platform_test.rs | 8 | 10 | 10 | platform_test.001-004 (fmt::format sites, lines 60, 86, 132, 161) |
| torrent_magnet_test.rs | 2 (getMetadataPiece, setMetadataPiece) | 11 | 11 | none |

ASSERT_* count 0 in all three. No DISABLED_, no TEST_P, no GTEST_SKIP.

## Platform configuration (D-124 (3), config-macros.md)

- `#ifdef _WIN32` (upstream 24-28): inactive on the reference build; block tag `out-of-scope platform` on the opening directive, lines kept as `//|`, no DEV row.
- Active on the Linux reference build (`_WIN32`, `__APPLE__`, `__HAIKU__`, `BUILD_MAC_CLIENT` all undefined): `#if !defined(_WIN32) && !defined(__HAIKU__)` (43), `#if !defined(__APPLE__) && ...` (67), `#if !defined(BUILD_MAC_CLIENT) && !defined(_WIN32)` (114). Their tests are translated; directives carry `[no-equivalent: preprocessor directive]`.

## Test deviations and forms

- `setenv`/`unsetenv` (POSIX) are `libc::setenv`/`libc::unsetenv` with `c"..."` names and `shim::c_str(..)` values (subprocess_test precedent). Inline `unsafe` on plain statements, SAFETY notes state that setenv copies its arguments.
- `fmt::format` sites: `bformat!` with `shim::B`, `[deviation: platform_test.00N]` above each Rust line.
- blocklist-test `Contents1`/`Contents2`: C++ resolves `createFileWithContents(path, char const*)` to the `void const*` overload (test_fixtures `createFileWithContents__3`, strlen-based), so the Rust constants are `concat!(...,"\0").as_bytes()` (NUL-terminated, as the C string literal is). No tag.
- `EXPECT_FALSE(error) << error.message()` is `EXPECT_FALSE!(error.operator_bool(); error)` (announce_list_test precedent, Display of tr_error).
- Hoisted `unsafe` inside macro arguments (R4.x / Item 36): magnet getMetadataPiece `tor_hash`, `size`; setMetadataPiece `has_metainfo`, `size`, `percent`, and the `waitFor` closure is defined on its own line (`tor_has_metainfo`) with its SAFETY line.

## Signatures used (Rust definition checked)

- `tr_address::from_string(&[u8]) -> Option<tr_address>` (net.rs:2188); `Blocklists::contains(&tr_address)` (blocklist.rs, contains methods at :67 and :1105); `tr_session::blocklist(&mut self)` (session.rs:2226) reached as `(*session).blocklist()` inside `unsafe`.
- `tr_sessionReloadBlocklists`, `tr_blocklistGetRuleCount`, `tr_blocklistExists`, `tr_blocklistIsEnabled`, `tr_blocklistSetEnabled` take `*mut`/`*const tr_session` (session.rs:7192-7239).
- `tr_pathbuf::new__2((&Vec<u8>, &[u8]))`, `.sv()`; `SandboxedTest::createFileWithContents__3(&[u8], *const c_void)` (static path call as in file_test).
- `tr_getDefaultDownloadDir()`, `tr_getDefaultConfigDir(&[u8])` (platform.rs:294, :359), `tr_getWebClientDir(*const tr_session)` (platform.rs:403).
- `tr_sys_dir_create__2(&T, i32, i32, Option<&mut tr_error>)` (file.rs:626), `TR_SYS_DIR_CREATE_PARENTS.0 as i32`; `tr_file_save(&[u8], &[u8], Option<&mut tr_error>)` (utils.rs:746).
- `tr_base64_decode(&[u8]) -> Vec<u8>` (crypto_utils.rs:789); `MetadataPieceSize: i32` (torrent_magnet.rs:43), `as usize` at the LE check.
- `tr_torrent::get_metadata_piece(&self, i64) -> Option<Vec<u8>>` (torrent_magnet.rs:328), `maybe_start_metadata_transfer(&mut self, i64)` (:300), `set_metadata_piece(&mut self, i64, *const c_void, usize)` (:704), `info_dict_size() -> u64` (torrent.rs:1274), `has_metainfo` (torrent.rs:690), `piece_hash(&self, u32) -> &tr_sha1_digest_t` (torrent.rs:1079), `get_metadata_percent` (torrent_magnet.rs:801).
- `tr_torrent_metainfo::new()`, `parse_benc(&mut self, &[u8], Option<&mut tr_error>) -> bool` (torrent_metainfo.rs:1872); `tr_error::new()`, `operator_bool()` (error.rs:27-81).
- `tr_session::run_in_session_thread(this, func, args)` (session.rs:1923, unsafe assoc fn); `()` args impl (session_thread.rs:99).
- `waitFor(&mut dyn FnMut() -> bool, milliseconds)` (test_fixtures.rs:143) with `milliseconds::from(seconds(5))` (dht_test precedent; `crate::shim::{milliseconds, seconds}`).
- `zeroTorrentInit(&mut self, SessionTest__ZeroTorrentState)` and `zeroTorrentMagnetInit(&mut self)` (test_fixtures.rs:743, :886).

## For the build-fix

1. torrent_magnet_test.rs `setMetadataPiece`: the `run_in_session_thread` closure is `move` and captures `*mut tr_torrent` and a `Vec<u8>`; `session_thread::run` takes `Box<dyn FnOnce()>` (session_thread.rs:554). If the raw-pointer capture blocks a `Send` bound on the session thread, the fix is in the session side, not this test. Check compile.
2. platform_test.rs `use libc;` placed after `<cstdlib>`; `use crate::*;` placed after the fmt include (so `bformat!`, `shim::` resolve).
3. blocklist_test.rs: `use std::ffi::c_void;` placed after `<cstddef>`; `addressIsBlocked` is `&mut self` (non-const upstream member, rule 6).
4. torrent_magnet_test.rs `zeroTorrentInit` / `zeroTorrentMagnetInit` are called as `this.` (TorrentMagnetTest is SessionTest).
5. `tr_strbuf` vs `Vec<u8>` compare in platform_test webClientDirXdgDataHome is written as `expected.sv()` vs `.as_slice()`; if `EXPECT_EQ!` accepts tr_pathbuf vs Vec<u8> directly the form can be simplified.
