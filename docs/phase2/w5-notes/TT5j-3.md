# TT5j-3 notes (Phase 2 Wave 5, sub-wave 5j, test translator TT)

Files:
- `crates/libtransmission/parts/rename_test.cc.01.rs.part`: upstream `tests/libtransmission/rename-test.cc` lines 1-228 (holds the `//@` line and the `use crate::*;` line before it). Part .02 (229-497: `multifileTorrent`, `partialFile`) is TT5j-4.
- Upstream range ends with a blank line (228), so the part has 228 `//|` lines, one per upstream line.

Verification: 228 `//|` lines, 1 `//@` line. Assembled as the part plus `line-check scaffold` lines 229-497 (scratch `TT5j-3/assembled_rename.rs`): `line-check --upstream upstream` prints OK (1 section, 497 lines). No cargo run. No `lib.rs`, `tests/mod.rs` or module edits. DEVIATIONS.md untouched (no DEV rows needed in this range).

## Counts vs upstream (1-228)

| File | TEST_F upstream / Rust | EXPECT upstream / Rust | ASSERT upstream / Rust | `unsafe` / SAFETY lines |
|---|---|---|---|---|
| rename-test.cc 1-228 | 1 / 1 | 47 / 47 | 0 / 0 | 16 / 16 |

EXPECT split (upstream / Rust): EXPECT_EQ 23/23, EXPECT_FALSE 3/3, EXPECT_LT 1/1, EXPECT_NE 2/2, EXPECT_STREQ 8/8, EXPECT_TRUE 10/10.

Gaps (`[gap:`): none.
Test deviations (`[deviation: test]`): none.
DEV ids (fmt sites, D-127 (a)): none. No `fmt`/`bformat!`/`beprint!` site in lines 1-228; the DEV range `rename_test.001-049` is unused here (part .02 may use it).
UB ids: none.

## Structure

- Includes: `<cerrno>` is the first C header whose names are used, so `use libc;` follows it (`libc::EINVAL`), then `use std::ffi::{c_char, c_void};`. Added `use crate::shim::strings::*;` after `<string_view>` (for `sv_find`, `SV_NPOS`) and `use crate::torrent_ctor::*;` after `<libtransmission/torrent.h>` (for `tr_ctor*`, which the torrent header does not bring in by itself).
- `class RenameTest : public SessionTest` is the struct `pub struct RenameTest { pub base: SessionTest }` at the class `};` (line 129), with the usual `impl Fixture` (same shape as `FileTest`).
- `static auto constexpr MaxWaitMsec = 3000;` is `impl RenameTest { pub const MaxWaitMsec: i32 = 3000; }` (WebTest precedent). Used as `Self::MaxWaitMsec`.
- The local `static auto constexpr TotalSize = size_t{ 14 };` in the TEST_F body is `const TotalSize: usize = 14;`; it is passed as `TotalSize as u64` to `expectHaveNone` (`u64` parameter) and compared as `TotalSize as u64` against the `u64` stat fields.
- Upstream `tr_resume::` (namespace flattened in `resume.rs:29-30`) is written `resume::save`, `resume::load`, `resume::All`, `resume::Name`.
- `tr_torrent::ResumeHelper{ *tor }` is `tr_torrent__ResumeHelper::new(unsafe { &mut *tor })` (`torrent.rs:175`).
- `std::string::npos` is `SV_NPOS`; `torrent_filename.find("foobar")` is `sv_find(&torrent_filename, sv!("foobar"))` (`shim/strings.rs:223`, `SvNeedle for [u8]` at `shim/strings.rs:171`).
- Overloads: `waitFor(test, MaxWaitMsec)` with `int` resolves to the `int` overload (`test-fixtures.h:93`), which is `waitFor__2` (`test_fixtures.rs:175`). `createFileWithContents(path, "literal")` resolves to the `void const*` overload (`test-fixtures.h:297`), which is `SandboxedTest::createFileWithContents__3` (`test_fixtures.rs:571`), the same choice as file_test. `tr_sys_path_exists(tr_pathbuf)` is the template overload, `tr_sys_path_exists__2` (`file.rs:278`).
- Multi-line base64 argument: the four literal pieces (lines 139-142) are `[sv!(..), sv!(..), sv!(..), sv!(..)].concat()`, placed after the last `//|` line of the statement (rule 5).
- Cross-thread callback (`torrentRenameAndWait`): upstream lambda writes `int error` through `user_data` on the rename thread, and the test thread reads `error` in the wait closure. The Rust keeps the same shape (`user_data as *mut i32` write, direct read) with a SAFETY note on the write. This is a data race upstream as well; no tag, flagged here for the reviewer.

## Helper and fixture names written in part .01 (for part .02)

All are in `impl RenameTest` (`pub(crate)`). Static members have no receiver. Call them as `RenameTest::name(...)`; the non-static ones as `this.name(...)` in a TEST_F body.

| Upstream | Rust signature (part .01) | Call form in test body |
|---|---|---|
| `class RenameTest : public SessionTest` | `pub struct RenameTest { pub base: SessionTest }` + `impl Fixture for RenameTest` | `TEST_F!(RenameTest, name, \|this\| { ... })` |
| `static MaxWaitMsec` | `pub const MaxWaitMsec: i32 = 3000` | `Self::MaxWaitMsec` inside `impl RenameTest` |
| `void torrentRemoveAndWait(tr_torrent* tor, size_t expected_torrent_count)` (non-static) | `pub(crate) fn torrentRemoveAndWait(&mut self, tor: *mut tr_torrent, expected_torrent_count: usize)` | `this.torrentRemoveAndWait(tor, 0);` |
| `static void createSingleFileTorrentContents(std::string_view top)` | `pub(crate) fn createSingleFileTorrentContents(top: &[u8])` | `RenameTest::createSingleFileTorrentContents(dir.sv());` |
| `static void createMultifileTorrentContents(std::string_view top)` | `pub(crate) fn createMultifileTorrentContents(top: &[u8])` | `RenameTest::createMultifileTorrentContents(dir.sv());` |
| `tr_torrent* createTorrentFromBase64Metainfo(tr_ctor* ctor, char const* benc_base64)` (non-static) | `pub(crate) fn createTorrentFromBase64Metainfo(&mut self, ctor: *mut tr_ctor, benc_base64: &[u8]) -> *mut tr_torrent` | `this.createTorrentFromBase64Metainfo(ctor, &[sv!("..."), ...].concat())` |
| `static bool testFileExistsAndConsistsOfThisString(tr_torrent const* tor, tr_file_index_t file_index, std::string_view str)` | `pub(crate) fn testFileExistsAndConsistsOfThisString(tor: *const tr_torrent, file_index: tr_file_index_t, str: &[u8]) -> bool` | `RenameTest::testFileExistsAndConsistsOfThisString(tor, 0, sv!("..."))` |
| `static void expectHaveNone(tr_torrent* tor, uint64_t total_size)` | `pub(crate) fn expectHaveNone(tor: *mut tr_torrent, total_size: u64)` | `RenameTest::expectHaveNone(tor, TotalSize as u64);` |
| `static int torrentRenameAndWait(tr_torrent* tor, char const* oldpath, char const* newname)` | `pub(crate) fn torrentRenameAndWait(tor: *mut tr_torrent, oldpath: *const c_char, newname: *const c_char) -> i32` | `RenameTest::torrentRenameAndWait(tor, c"x".as_ptr(), std::ptr::null())` |

Note for part .02: the `TotalSize`-style locals are per TEST_F body, not shared. `tr_torrentRemove(tor, false, None, std::ptr::null_mut())` is used inside `torrentRemoveAndWait`.

## Library items used, with Rust definition (file:line)

- Fixtures: `SandboxedTest::createFileWithContents__3` `test_fixtures.rs:571`; `SandboxedTest::sync` `test_fixtures.rs:585`; `SessionTest::blockingTorrentVerify` `test_fixtures.rs:939`; `SessionTest::createTorrentAndWaitForVerifyDone` `test_fixtures.rs:695`; `SessionTest.session_` field `test_fixtures.rs:1101`; `waitFor__2` `test_fixtures.rs:175`.
- Torrent: `tr_torrent::find_file` `torrent.rs:5155` (returns `Option<tr_torrent_files__FoundFile>`, `torrent_files.rs:289`; `filename()` `torrent_files.rs:248`); `file_count` `torrent.rs:987`; `total_size` `torrent.rs:656`; `current_dir` `torrent.rs:933` (returns `tr_interned_string`, `.sv()` at `interned_string.rs:123`); `tr_isTorrent` `torrent.rs:2849`; `tr_torrentName` `torrent.rs:3124`; `tr_torrentRemove` `torrent.rs:4417`; `tr_torrentStat` `torrent.rs:5530`; `tr_torrentFile` `torrent.rs:5548` (`tr_file_view.name`, `transmission.rs:2026`); `tr_torrentFilename` `torrent.rs:5692`; `tr_torrentRenamePath` `torrent.rs:7600`.
- Callback types: `tr_torrent_rename_done_func = Option<Box<dyn FnMut(*mut tr_torrent, *const c_char, *const c_char, i32, *mut c_void)>>` `transmission.rs:1228`; `tr_fileFunc` `transmission.rs:1211`.
- Ctor: `tr_ctorNew` `torrent_ctor.rs:699`; `tr_ctorFree` `torrent_ctor.rs:707`; `tr_ctorSetMetainfo` `torrent_ctor.rs:728`; `tr_ctorSetPaused` `torrent_ctor.rs:811`; `TR_FORCE` `transmission.rs:1105`; `tr_base64_decode` `crypto_utils.rs:789`.
- Resume: `resume::save` `resume.rs:1907`; `resume::load` `resume.rs:1882`; `resume::All` `resume.rs:90`; `resume::Name` `resume.rs:79`; `tr_torrent__ResumeHelper::new` `torrent.rs:175`.
- Session: `torrents()` (non-const, `&mut tr_torrents`) `session.rs:1944`; `tr_torrents::size` `torrents.rs:163`.
- Files and strings: `tr_sys_path_exists__2` `file.rs:278`; `tr_file_read` `utils.rs:650`; `tr_pathbuf::new__2` `tr_strbuf.rs:128`, `assign` `tr_strbuf.rs:497`, `sv` `tr_strbuf.rs:290`; `sv!` `shim/strings.rs:9`; `sv_find` `shim/strings.rs:223`; `SV_NPOS` `shim/strings.rs:235`.
- Errors and stats: `tr_error::operator_bool` `error.rs:81`; `tr_stat` `transmission.rs:2506` (`activity`, `error`, `sizeWhenDone`, `leftUntilDone`, `haveValid`); `TR_STATUS_STOPPED` `transmission.rs:2221`; `TR_STAT_OK` `transmission.rs:2295`; `tr_file_index_t = usize` `transmission.rs:47`.

## For the build-fix to reconcile

1. `Some(Box::new(on_rename_done))` (line 121 of the part) depends on the closure parameter types matching `tr_torrent_rename_done_func` (`transmission.rs:1228`).
2. `sv_find(&torrent_filename, sv!("foobar"))` needs `SvNeedle` for `[u8]` (`shim/strings.rs:171`), as `tr_lpd.rs:363` uses it.
3. `resume::` is used for upstream `tr_resume::`; confirm the module path resolves from the test module (`resume.rs` is `pub mod resume` in `lib.rs:294`).
4. `use crate::torrent_ctor::*;` is needed for `tr_ctor*`; if the glob import already covers it, the line can go.
5. `this.base.blockingTorrentVerify` and `self.base.createTorrentAndWaitForVerifyDone` use the `SessionTest` inherent methods through `base`.
6. The closure in `torrentRemoveAndWait` captures `self` by reference and is passed as `&mut test` to `waitFor__2`.
