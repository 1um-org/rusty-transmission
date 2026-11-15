# TT5h-3 notes (Phase 2 Wave 5, sub-wave 5h, test translator)

Files:
- `crates/libtransmission/parts/file_test.cc.03.rs.part`: upstream `tests/libtransmission/file-test.cc` lines 643-1027 (pathResolve, pathBasename, pathDirname, pathRename, pathRemove, pathNativeSeparators). No `//@` line. Part .01 (TT5h-1) is not edited. Parts .02 and .04 are other translators' work.

Verification: 385 `//|` lines = range length (643-1027). Trailing blank line 1027 is `//|` (added after the first count came out at 384). Assembled as `.01` + scaffold 339-642 + this part + scaffold 1028-1394 in scratch `TT5h-3/assembled.rs`; `line-check --upstream upstream` prints OK (1 section, 1394 lines). No cargo run. No `lib.rs`, `tests/mod.rs` or module edits.

## Counts vs upstream (643-1027)

| Range | TEST_F upstream / Rust | EXPECT upstream / Rust | ASSERT upstream / Rust | `assert(` / `debug_assert!(` |
|---|---|---|---|---|
| file-test.cc 643-1027 | 6 / 6 | 71 / 65 | 0 / 0 | 0 / 0 |

EXPECT split (upstream / Rust): EXPECT_EQ 7/4, EXPECT_FALSE 28/27, EXPECT_TRUE 36/34.
The 6 missing Rust EXPECTs are all inside the inactive `#ifdef _WIN32` block of pathResolve (upstream 676-697): EXPECT_EQ at 678, 683, 694; EXPECT_TRUE at 679, 684; EXPECT_FALSE at 695. They are kept as `//|` lines under `[no-equivalent-block: out-of-scope platform]` (D-124(3)). Active EXPECT count is therefore complete (65 + 6 inactive = 71).

Gaps (`[gap:`): 3. `__FUNCTION__` in the `else` branches of pathResolve (1) and pathRename (2): gtest's method name `TestBody`, written as the literal `"TestBody"` through `beprint!`, same as the .01 precedent.
Test deviations (`[deviation: test]`): none in this part.
DEV ids: none. UB ids: none.

## Non-rule forms (no tag)

- Octal literals: `0755` -> `0o755`, `0777` -> `0o777`.
- `createFileWithContents(path, "test")` -> `SandboxedTest::createFileWithContents__3(path.sv(), c"test".as_ptr() as *const c_void)` (same overload as .01).
- `std::vector<XnameTestData>{ ... }` (auto const, with `#ifdef` inside) -> `let x: Vec<FileTest__XnameTestData> = vec![ FileTest__XnameTestData { input: sv!(..), output: sv!(..) }, ... ];`. Brace elision made explicit. Rust placed after the statement's last `//|` line (`//|     };`), as RULEBOOK 1.2 rule 5.
- `static auto constexpr DirnameTests = std::array<pair, N>{ {...} }` -> `const DirnameTests: [(&[u8], &[u8]); N] = [...]` (api_compat precedent). The Rust array follows its last `//|` line (`//|     } };`) before the `//| #endif` of that branch (NATIVE_PATH_SEP precedent in .01).
- `static auto constexpr Tests` (native separators) -> `const Tests: [(&[u8], &[u8]); 5]`.
- `for (auto const& [input, expected] : X)` -> `for &(input, expected) in X.iter() {`.
- `TR_IF_WIN32("a", "a")` -> `TR_IF_WIN32!(sv!("a"), sv!("a"))` (tr_macros.rs:52; the Linux arm is the second argument).
- `EXPECT_EQ(nullptr, tr_sys_path_native_separators(nullptr))` -> `EXPECT_EQ!(std::ptr::null_mut(), tr_sys_path_native_separators(std::ptr::null_mut()))`.
- `error = {};` -> `error = tr_error::new();`.
- `auto path3 = tr_pathbuf{ path2, "/c"sv };` + `path3.assign(test_dir, "/c"sv)` -> `let mut path3 = tr_pathbuf::new__2((&path2, sv!("/c")))` and `path3.assign((&test_dir, sv!("/c")))`.
- `std::data(buf)` in `EXPECT_EQ(expected, tr_sys_path_native_separators(...))`: the returned `char*` is compared as a string view (C++ `string_view == char*`), so `shim::cstr_to_sv(...)` (shim/strings.rs:106) wraps it in an unsafe block with a SAFETY line.
- `resolved.c_str()` (pathResolve, `resolved` is `Vec<u8>` from `tr_sys_path_resolve`, which has no NUL) -> `tr_pathbuf::new__2((&resolved,)).operator_auto() as *const c_char` (NUL-terminated copy).
- `EXPECT_EQ(expected, path) << ... << path` (pathDirname) -> `EXPECT_EQ!(expected, path.sv(); ..., shim::B(path.sv()), ...)`.
- `path.popdir();` returns bool (upstream void); the bool is discarded.
- `EXPECT_TRUE(createSymlink(path2, path1, true)); /* Win32: ... */` keeps its trailing comment as a comment-only part of the `//|` line.
- Commented-out upstream line 738 (`// testPathXname(... tr_sys_path_dirname)`) is a comment-only line: `//|` only, no Rust. Upstream calls only `tr_sys_path_basename` on the xname tables.
- Win32-only blocks: pathResolve 676-697 (`#ifdef`, no `#else`), basename 705-734 (`#ifdef`/`#else`, the Linux element `{ "////", "/" }` is active and in the vec), basename 746-760 (`#ifdef`, no `#else`), dirname 768-842 (`#ifdef`/`#else`; Linux array active).
- Directive tags: `#ifdef _WIN32` gets `[no-equivalent-block: out-of-scope platform]` on the line after the directive (dht_test.rs:41 precedent); `#else` and `#endif` get `[no-equivalent: preprocessor directive]`.

## Signatures used (Rust definition file:line)

- `tr_sys_path_exists__2<T: HasCStr>(&T, Option<&mut tr_error>) -> bool` (file.rs:278); `tr_sys_path_is_same__2(&T, &U, Option<&mut tr_error>)` (file.rs:315); `tr_sys_path_rename__2(&T, &U, Option<&mut tr_error>)` (file.rs:376); `tr_sys_path_remove__2(&T, Option<&mut tr_error>)` (file.rs:399); `tr_sys_dir_create__2(&T, i32, i32, Option<&mut tr_error>)` (file.rs:626).
- `tr_sys_path_resolve(path: &[u8], Option<&mut tr_error>) -> Vec<u8>` (file_posix.rs:356; re-exported at file.rs:332).
- `tr_sys_path_basename<'a>(&'a [u8], Option<&mut tr_error>) -> &'a [u8]` (file_posix.rs:389; re-exported file.rs:345).
- `tr_sys_path_dirname(&[u8]) -> &[u8]` (file_posix.rs:439; file.rs:356).
- `tr_sys_path_native_separators(*mut c_char) -> *mut c_char` (file_posix.rs:862).
- `tr_sys_path_exists` raw-pointer form (file_posix.rs:207) is not called from this part; all calls use the `__2` HasCStr form with `&tr_pathbuf`.
- `FileTest::testPathXname(data: *const FileTest__XnameTestData, data_size: usize, func: for<'a> fn(&'a [u8], Option<&mut tr_error>) -> &'a [u8])` (part .01); called with `.as_ptr()`, `.len()`, `tr_sys_path_basename`.
- `FileTest::createSymlink`, `createHardlink`, `pathContainsNoSymlinks`: part .01 signatures (`*const c_char` args).
- `tr_strbuf` (tr_strbuf.rs): `new__2` (128), `assign` (497), `popdir` (558), `data` (258), `sv` (290), `operator_auto` (548), `HasCStr` (724), `Display` (693).
- `tr_error::new()`, `operator_bool()` (error.rs:28/81, per TT5h-1).
- `shim::cstr_to_sv(*const c_char) -> &'static [u8]` (shim/strings.rs:106); `shim::B` (strings.rs:21); `beprint!` (strings.rs:96); `sv!` (strings.rs:9); `TR_IF_WIN32!` (tr_macros.rs:52).
- `SandboxedTest::currentTestName`, `SandboxedTest::createFileWithContents__3` (test_fixtures.rs:393, 571): as used in part .01.

## Build-fix reconcile points

- The part registers nothing; the build-fix must confirm the `FileTest__XnameTestData` name (part .01, module level) and the `NATIVE_PATH_SEP` constant are in scope (both in part .01).
- `testPathXname` takes `*const` + `usize`: the Vec-built tables use `.as_ptr()` and `.len()`.
- Unused `dst_is_dir` in createSymlink (part .01) is already noted there.
- `let mut` on `path3` (pathRename) is needed (assign); `path3` in pathRemove is not `mut` (no assign).
- `let mut resolved` in pathResolve is reassigned in the `if` block; `let mut error` is needed.
- `EXPECT_EQ!(std::ptr::null_mut(), ...)` needs Debug for `*mut c_char` in `__gt_val`; should be fine (raw pointers implement Debug), but confirm when the build runs.
- `Tests` and `DirnameTests` are `const` arrays inside fn bodies (stack-only), no statics.

## Handover

None. Done in one pass.
