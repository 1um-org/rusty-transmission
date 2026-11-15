# TT5j-4 notes (Phase 2 Wave 5, sub-wave 5j, test translator TT)

Files:
- `crates/libtransmission/parts/rename_test.cc.02.rs.part`: upstream `tests/libtransmission/rename-test.cc` lines 229-497 (`TEST_F(RenameTest, multifileTorrent)`, `TEST_F(RenameTest, partialFile)`, closing namespace). 269 `//|` lines, no `//@` line. Part .01 (1-228, TT5j-3) is not edited.

Verification: 269 `//|` lines (= range length). `cat` of part .01 and part .02 gives the full file; `line-check --upstream upstream` on that assembly prints OK (1 section, 497 lines). No cargo run. No `lib.rs`, `tests/mod.rs` or module edits. DEVIATIONS.md untouched (no fmt sites, no test deviations in this range).

## Counts vs upstream (229-497)

| File | TEST_F upstream / Rust | EXPECT upstream / Rust | ASSERT upstream / Rust | `unsafe` / SAFETY lines |
|---|---|---|---|---|
| rename-test.cc 229-497 | 2 / 2 | 71 / 71 | 0 / 0 | 25 / 25 |

EXPECT split (upstream / Rust): EXPECT_EQ 47/47, EXPECT_NE 4/4, EXPECT_TRUE 6/6, EXPECT_STREQ 14/14. (EXPECT_FALSE and EXPECT_LT do not occur in this range.)

Combined with TT5j-3 (1-228: TEST_F 1, EXPECT 47): the whole file is TEST_F 3, EXPECT 118, ASSERT 0.

Gaps (`[gap:`): none. Test deviations (`[deviation: test]`): none. DEV ids (fmt sites, D-127 (a)): none; no `fmt`/`format`/`_()` use in lines 229-497, so `rename_test.050-099` is unused. No DEVIATIONS.md rows appended.

## Translation choices (rule forms)

- `for (tr_file_index_t i = a; i < b; ++i)` is `let mut i: tr_file_index_t = a; while i < b { … i += 1; }`, with the init and `while` after the body's `//| {` and the increment and `}` after `//| }` (§1.2 rule 2, R4.10). There is no `continue`, so no label.
- `std::string_view` compared with `char const*` (`EXPECT_EQ(ExpectedFiles[i], tr_torrentFile(tor, i).name)`) is `EXPECT_EQ!(ExpectedFiles[i], unsafe { CStr::from_ptr(name) }.to_bytes())`, the form of file_test.rs:2309 and torrent.rs:7615. Each has a SAFETY note (the name is NUL-terminated and owned by the live torrent).
- `tr_torrentFindFile` returns `Vec<u8>` (torrent.rs:7106), so `EXPECT_NE(""sv, str)` is `EXPECT_NE!(sv!(""), str)`. The `&[u8] == Vec<u8>` and `&[u8] == &Vec<u8>` comparisons used here exist in std.
- `EXPECT_EQ(expected, actual)` (tr_pathbuf vs std::string) is `EXPECT_EQ!(expected.sv(), actual)`: upstream compares the two byte views, so the `.sv()` form is the same comparison. No tag.
- `std::string{ tr_sys_path_dirname(str) }` is `tr_sys_path_dirname(&str).to_vec()`. `tr_sys_path_remove(std::string)` resolves to the template overload (OVERLOADS.tsv file ordinal 2), `tr_sys_path_remove__2(&str, None)`, with `HasCStr for Vec<u8>` (shim/strings.rs:146).
- `std::array<char const*, 4>{}` is `[std::ptr::null(); 4]`. `std::array<std::string_view, 3>{}` is `[sv!(""); 3]` (empty view, equal by content to the default view).
- The `TotalSize` of the multifile test is `usize` and passed as `TotalSize as u64` to the `u64` parameter of `expectHaveNone` and to the `u64` stat fields. The partial-file `Length`/`TotalSize` are `[u32; 3]` and `u64` (`Length[0] as u64 + …`).
- `auto resume_helper = tr_torrent::ResumeHelper{ *tor };` is `tr_torrent__ResumeHelper::new(unsafe { &mut *tor })` (torrent.rs:175), as in part .01.
- `tr_resume::save/load` are `resume::save(tor, &resume_helper)` (resume.rs:1907) and `resume::load(tor, &mut resume_helper, resume::All, unsafe { &*ctor })` (resume.rs:1882, `All` resume.rs:90). `loaded & tr_resume::Filenames` is `loaded & resume::Filenames` (resume.rs:77), with `EXPECT_NE(decltype(loaded){0}, …)` as `EXPECT_NE!(0, …)` (the form part .01 uses).

## Library items used, with Rust definition (file:line)

- Fixtures (part .01 names): `RenameTest::{torrentRemoveAndWait (method), createMultifileTorrentContents, expectHaveNone, testFileExistsAndConsistsOfThisString, torrentRenameAndWait, createTorrentFromBase64Metainfo (method)}` in part .01 (lines 74, 106, 192, 168, 216, 136 of part .01); `SandboxedTest::sync` test_fixtures.rs:585; `SessionTest::blockingTorrentVerify` test_fixtures.rs:939 (`&mut self`, called as `this.base.blockingTorrentVerify`); `SessionTest::zeroTorrentInit` test_fixtures.rs:743 (`&mut self`, called as `this.base.zeroTorrentInit`); `SessionTest__ZeroTorrentState::Partial` test_fixtures.rs:688; `SessionTest.session_` via `this.base.session_`.
- Torrent: `tor.total_size` torrent.rs:656; `piece_size` torrent.rs:640; `piece_count` torrent.rs:632; `file_count` torrent.rs:987 (usize); `file_subpath` torrent.rs:997 (`&Vec<u8>`); `set_file_subpath` torrent.rs:1017 (`&mut self`, `&[u8]`); `current_dir` torrent.rs:933 (`tr_interned_string`, `.sv()`); `tr_torrentFile` torrent.rs:5548 (`tr_file_view`: `name: *const c_char`, `have: u64`, transmission.rs ~2024-2030); `tr_torrentFindFile` torrent.rs:7106 (`Vec<u8>`); `tr_torrentName` torrent.rs:3124; `tr_isTorrent` torrent.rs:2849; `tr_torrentStat` torrent.rs:5530 (part .01 call form).
- Stat: `tr_stat` transmission.rs:2506-2515 (`sizeWhenDone`, `leftUntilDone`, `haveValid`, `haveUnchecked`, `desiredAvailable`: all `u64`).
- Session/ctor: `tr_ctorNew` torrent_ctor.rs:699; `tr_ctorFree` torrent_ctor.rs:707; `tr_sessionSetIncompleteFileNamingEnabled` session.rs:5661, re-exported transmission.rs:473 (`use crate::transmission::*`, which part .01 has).
- Files and strings: `tr_sys_path_remove__2` file.rs:399 (template); `tr_sys_path_dirname` file_posix.rs:439 (`&[u8] -> &[u8]`, re-exported file.rs:356); `tr_pathbuf::new__2` tr_strbuf.rs:128 with `tr_strbuf__Arg` for `u8` (tr_strbuf.rs:649) and `&[u8]`; `sv()` tr_strbuf.rs:290; `sv!` shim/strings.rs:9; `sv_find`/`SV_NPOS` not used here.

## For the build-fix to reconcile

1. `let mut str = …;` names a local `str`, which shadows the primitive type name in expression position. It is legal Rust; if rustc objects, the rename is `str_` in this range only (names.md 2.1 is then a noted change).
2. The `resume_helper` (holds `&mut *tor`) is live while `(*tor).set_file_subpath(…)` runs through a second `&mut` (SAFETY note at the call). Upstream does the same on purpose ("this is a bit dodgy"). This is an aliasing case for the Phase 4 Miri list, not a build problem.
3. `EXPECT_EQ!(expected.sv(), actual)` compares `&[u8]` with `Vec<u8>`; the `PartialEq for tr_strbuf<u8,N>` glue (tr_strbuf.rs:731) is not used here.
4. `RenameTest::testFileExistsAndConsistsOfThisString(tor, …)` is called with `*mut` where the signature takes `*const`; the implicit `*mut` to `*const` coercion applies at call sites.
