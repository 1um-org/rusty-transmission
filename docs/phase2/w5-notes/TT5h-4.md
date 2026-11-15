# TT5h-4 notes (Phase 2 Wave 5, sub-wave 5h, test translator)

File: `crates/libtransmission/parts/file_test.cc.04.rs.part`: upstream `tests/libtransmission/file-test.cc` lines 1028-1394 (fileCopy .. dirOpen, closing `} // namespace libtransmission::test`). No `//@` line. Part .01 (1-338) and the common brief are as in TT5h-1 and TT5h-common.

Verification: 367 `//|` lines (= range length 1028-1394), 0 `//@` lines, 627 total lines. Assembled with part .01 + `line-check scaffold` lines for upstream 339-1027 (scratch `TT5h-4/assembled.rs`, 1931 lines); `line-check --upstream upstream` prints `OK (1 sections, 1394 lines)`. No cargo run. No edits to part .01, `lib.rs`, `tests/mod.rs` or other modules.

## Counts vs upstream (1028-1394)

| Item | Upstream | Rust (part .04) | Note |
|---|---|---|---|
| TEST_F | 8 | 8 | fileCopy, fileOpen, fileTruncate, filePreallocate, dirCreate, dirCreateTemp, dirRead, dirOpen |
| EXPECT_EQ | 17 | 16 | the 17th is the inactive `#ifdef _WIN32` line 1083 (kept as `//|`) |
| EXPECT_NE | 5 | 5 | |
| EXPECT_TRUE | 51 | 50 | the 51st is the inactive `#ifdef _WIN32` line 1084 (kept as `//|`) |
| EXPECT_FALSE | 36 | 36 | |
| ASSERT_* | 0 | 0 | |
| `assert(` / `debug_assert!(` | 10 | 10 | |

Gaps (`[gap:`): 2, both `__FUNCTION__` in the `fmt::print(stderr, ...)` of filePreallocate (full and sparse branches): written as the literal `"TestBody"` through `beprint!`, as in part .01.
Test deviations (`[deviation: test]`): none. DEV ids: none. UB ids: none.

## Platform-configuration form (D-124(3), R4.27)

- fileOpen, upstream 1081-1086 `#ifdef _WIN32`: directive `//| #ifdef _WIN32` with `// [no-equivalent-block: out-of-scope platform]` below it, the inactive lines `//|` only, `//| #endif` with `// [no-equivalent: preprocessor directive]`. No Rust.

## Non-rule forms (no tag)

- `auto const path1 = tr_pathbuf{ test_dir, "/a"sv }` is `tr_pathbuf::new__2((&test_dir, sv!("/a")))` (R4.8 / tr_strbuf args). Plain `"..."` literals use `sv!` too (a `&[u8]`).
- `tr_pathbuf::assign(test_dir, "...")` is `path.assign((&test_dir, sv!("...")))`.
- `std::data(path)` on a non-const `tr_pathbuf` is `path.data() as *mut c_char` (tr_strbuf.rs:258, `&mut self`).
- `(void)chmod(path, mode)` is `let _ = unsafe { libc::chmod(path.operator_auto() as *const c_char, mode) };` with a SAFETY line above (fileCopy, 2 sites; §7). `0600` is `0o600`.
- `std::set<std::string>` (dirOpen) is `std::collections::BTreeSet::<Vec<u8>>::new()` (full path, precedent remove_test.rs:344). Element `std::string` from `char const*` is `CStr::from_ptr(filename).to_bytes().to_vec()` in an unsafe block with SAFETY.
- `auto prealloc_size = size_t{ 50 }` is `let mut prealloc_size: usize = 50;` and each use against a `uint64_t` size is `prealloc_size as u64` (R4.18 mixed-width rule).
- `size_t{ 500U } * 1024U * 1024U` is `500 * 1024 * 1024` (typed by the usize variable).
- `tr_error{}` is `tr_error::new()`; `err = {}` is `err = tr_error::new();`.
- `fmt::print(stderr, "...{:s}...", error.message(), error.code())` is `beprint!` (R5.1) with `shim::B(error.message())` (`{:s}` on bytes, shim/strings.rs:21) and `error.code()` (i32).
- `std::size(files)` is `files.len()`; `std::size(Contents)` is `Contents.len()`.
- `for (;;)` is `loop`; `if (filename == nullptr)` is `filename.is_null()`.
- The `coverity[USE_AFTER_FREE]` comment (fileTruncate, upstream 1190) stays on its `//|` line.
- `TR_SYS_FILE_WRITE | TR_SYS_FILE_CREATE` (and other flag ORs) is `(TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32)`, as file_posix.rs:604.
- `"hello, world!"sv` constexpr is `const Contents: &[u8] = sv!("hello, world!");`. `std::data(Contents)` is `Contents.as_ptr() as *const c_void`.

## Overload choice (C++ template `T const&` overloads vs raw pointer)

Upstream file.h has `T const&` templates for `tr_sys_path_exists` (file.h:174), `tr_sys_path_remove` (file.h:279) and `tr_sys_dir_create` (file.h:489). The Rust `__2` forms take `&T: HasCStr` and are used for every tr_pathbuf argument of those three. Upstream has no template for the others, so they take `operator_auto() as *const c_char` (`tr_sys_path_copy`, `tr_sys_file_open`), `tr_sys_dir_create_temp` (`data() as *mut c_char`) or `&[u8]` (`tr_sys_path_get_info`, `tr_sys_dir_open`).

## Signatures used (Rust definition file:line)

- `tr_pathbuf::new__2` (tr_strbuf.rs:128), `assign` (tr_strbuf.rs:497), `data` (tr_strbuf.rs:258, `&mut self`), `sv` (tr_strbuf.rs:290), `operator_auto` (tr_strbuf.rs:548); tuple `Arg` impls `&T` / `[u8; K]` / `[u8]` / `tr_strbuf<u8, M>` (tr_strbuf.rs:~655-690).
- `tr_sys_path_exists__2<T: HasCStr>(path: &T, error)` (file.rs:278); `tr_sys_path_remove__2` (file.rs:399); `tr_sys_dir_create__2(path: &T, flags: i32, permissions: i32, error)` (file.rs:626).
- `tr_sys_path_copy(src: *const c_char, dst: *const c_char, error)` (file_posix.rs:540, re-exported file.rs:233).
- `tr_sys_path_get_info(path: &[u8], flags: i32, error) -> Option<tr_sys_path_info>` (file_posix.rs:230); the 1-arg upstream form uses flags `0`.
- `tr_sys_file_open(path: *const c_char, flags: i32, permissions: i32, error)` (file_posix.rs:870); `tr_sys_file_close(handle, error)` (984); `tr_sys_file_truncate(handle, size: u64, error)` (1230); `tr_sys_file_preallocate(handle, size: u64, flags: i32, error)` (1341).
- `TR_SYS_FILE_WRITE/CREATE/TRUNCATE` (file.rs:75/77/79), `TR_SYS_FILE_READ` (file.rs:73), `TR_SYS_FILE_PREALLOC_SPARSE` (file.rs:112), `TR_SYS_DIR_CREATE_PARENTS` (file.rs:121), `TR_SYS_PATH_NO_FOLLOW` (`.0 as i32`).
- `tr_sys_dir_create_temp(path_template: *mut c_char, error)` (file_posix.rs:1781).
- `tr_sys_dir_open(path: &[u8], error) -> tr_sys_dir_t` (file_posix.rs:1815); `tr_sys_dir_read_name(handle, error) -> *const c_char` (1843); `tr_sys_dir_close(handle, error) -> bool` (1878).
- `TR_BAD_SYS_FILE` (file.rs:50), `TR_BAD_SYS_DIR` (file.rs:68).
- `tr_error::new()`, `code()` (error.rs:51), `message() -> &[u8]` (error.rs:61), `operator_bool()` (error.rs:81).
- `SandboxedTest::currentTestName() -> Vec<u8>` (test_fixtures.rs:393); `SandboxedTest::createFileWithContents(path, payload: *const c_void, n: usize)` (test_fixtures.rs:532), `__2(path, payload: &[u8])` (test_fixtures.rs:561), `__3(path, payload: *const c_void)` (test_fixtures.rs:571).
- Part .01 helpers: `FileTest::createTestDir(&mut self, &[u8]) -> tr_pathbuf` (part .01 line 96); `FileTest::validatePermissions(*const c_char, u32) -> bool` (part .01 line 224); `FileTest::testDirReadImpl(&tr_pathbuf, &mut bool, &mut bool)` (part .01 line 308).
- `shim::B` (shim/strings.rs:21), `beprint!` (shim/strings.rs ~96), `sv!` (shim/strings.rs:9), `EXPECT_*!` / `TEST_F!` (shim/gtest.rs:322-398, 743).

## Test deviations and gaps for the build-fix

- No `[deviation: test]` and no DEV/UB rows from this part.
- Reconcile points: `tr_pathbuf` arguments to `tr_sys_path_exists__2` / `tr_sys_path_remove__2` / `tr_sys_dir_create__2`, and `path.data()` for `tr_sys_dir_create_temp`, are the only shape-sensitive calls. Any compile error on those is a call-site shape issue, not a test-semantics one.
- `libc::chmod` and `CStr::from_ptr` are full paths (no new `use`); `BTreeSet` is also a full path (no new `use`), so `file_test.rs` needs no import beyond part .01's.
- The `let mut` on `err` in dirOpen and `error` in filePreallocate are reassigned (no warnings expected). `info` in filePreallocate is immutable (not reassigned).
