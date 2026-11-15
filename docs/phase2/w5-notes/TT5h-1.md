# TT5h-1 notes (Phase 2 Wave 5, sub-wave 5h, test translator)

Files:
- `crates/libtransmission/parts/file_test.cc.01.rs.part`: upstream `tests/libtransmission/file-test.cc` lines 1-338 (holds the `//@` line, and the `use crate::*;` line before it). Parts .02 (339-642), .03 (643-1027) and .04 (1028-1394) are TT5h-2..4.

Verification: 338 `//|` lines, 1 `//@` line. Assembled with `line-check scaffold` lines 339-1394 of `tests/libtransmission/file-test.cc` (scratch `TT5h-1/assembled.rs`), `line-check --upstream upstream` prints OK (1 section, 1394 lines). No cargo run. No `lib.rs`, `tests/mod.rs` or module edits.

## Counts vs upstream (1-338)

| File | TEST_F upstream / Rust | EXPECT upstream / Rust | ASSERT upstream / Rust | `assert(` / `debug_assert!(` |
|---|---|---|---|---|
| file-test.cc 1-338 | 2 / 2 | 52 / 52 | 0 / 0 | 5 / 5 |

EXPECT split (upstream / Rust): EXPECT_EQ 13/13, EXPECT_FALSE 14/14, EXPECT_GE 4/4, EXPECT_LE 4/4, EXPECT_NE 5/5, EXPECT_TRUE 12/12.

Gaps (`[gap:`): 1. `__FUNCTION__` in the `else` branch of `getInfo` (gtest's method name, `TestBody`); written as the literal `"TestBody"` through `beprint!`.
Test deviations (`[deviation: test]`): none in this part.
DEV ids: none. UB ids: none.

## Non-rule forms (no tag)

- `static auto constexpr` none in this range. `auto constexpr Contents = "..."sv` is `const Contents: &[u8] = sv!(...)`. `auto constexpr Expected = Contents.substr(offset)` is a `let` (non-literal initialiser, R4.20).
- `auto const& [input, output] = data[i]` is `let (input, output) = unsafe { ... }` (copies of two `&'static [u8]`). `!std::empty(data[i].output)` is `!output.is_empty()` (same element, already bound).
- `*have1 = *have2 = false;` is two statements in upstream order (have2 first).
- `uint64_t(-1)` is `(-1i64) as u64`.
- `static_cast<size_t>(slash_pos - path + 1)` with `std::string{ path, n }` is `shim::slice_from_raw_parts(...).to_vec()`.
- `fmt::print(stderr, ...)` is `beprint!` (R5.1).
- `c"test"` passed as `void const*` is `c"test".as_ptr() as *const c_void` (R4.15); `createFileWithContents(path, "test")` picks the `void const*` overload (`__3`), as C++ does (array-to-pointer beats user-defined conversion to string_view).
- `'\0'`, `'/'`, `'\\'`: `0`, `b'/' as i32` (R4.18).
- The `#ifndef _WIN32` / `#else` and `#ifdef _WIN32` branches use the platform-configuration form (D-124(3)): inactive lines are `//|` only, under `[no-equivalent-block: out-of-scope platform]` on the opening directive of the inactive branch (`#else` or `#ifdef _WIN32`).
- `#if !defined(__OpenBSD__)` is active on Linux: its directive lines are `[no-equivalent: preprocessor directive]`. `HAVE_UNIFIED_BUFFER_CACHE` is a value-less `#define` (tag only). No use of it in this file.
- `NATIVE_PATH_SEP` (`#define ... "/"`) is `pub const NATIVE_PATH_SEP: &[u8] = b"/";` at module level (active branch). Used upstream at line 565 (part .02): `".." NATIVE_PATH_SEP "missing"` is `[..].concat()` there.
- Includes: `<cstring>` (first C header whose names are libc) is followed by `use libc;` and `use std::ffi::{c_char, c_void};`. `<sys/stat.h>` and `<unistd.h>` are `[no-equivalent: already imported]`.

## Fixture (struct and helpers) written in part .01

All helpers are in the `protected:` section of `class FileTest`, so `pub(crate)`. Upstream `static` members are associated fns with no receiver. Calls use the `FileTest::` path (own) or `SandboxedTest::` path (inherited statics). Nested struct `XnameTestData` is `FileTest__XnameTestData` (R2.3).

| Upstream | Rust signature (part .01) |
|---|---|
| `class FileTest : public SessionTest` | `pub struct FileTest { pub base: SessionTest }` + `impl Fixture for FileTest` (`__new`, `SetUpTestSuite` -> `SessionTest::SetUpTestSuite()`, `SetUp`/`TearDown` -> `self.base.SetUp()` / `self.base.TearDown()`) |
| `auto createTestDir(std::string const& child_name)` | `FileTest::createTestDir(&mut self, child_name: &[u8]) -> tr_pathbuf` (call: `this.createTestDir(&SandboxedTest::currentTestName())`) |
| `static bool createSymlink(char const* dst_path, char const* src_path, bool dst_is_dir)` | `FileTest::createSymlink(dst_path: *const c_char, src_path: *const c_char, dst_is_dir: bool) -> bool` (call: `FileTest::createSymlink(p.operator_auto() as *const c_char, q.operator_auto() as *const c_char, true)`) |
| `static bool createHardlink(char const* dst_path, char const* src_path)` | `FileTest::createHardlink(dst_path: *const c_char, src_path: *const c_char) -> bool` |
| `static void clearPathInfo(tr_sys_path_info* info)` | `FileTest::clearPathInfo(info: &mut tr_sys_path_info)` |
| `static bool pathContainsNoSymlinks(char const* path)` | `FileTest::pathContainsNoSymlinks(path: *const c_char) -> bool` (call sites upstream at 657, 666 pass `resolved.c_str()`) |
| `static bool validatePermissions(char const* path, unsigned int permissions)` | `FileTest::validatePermissions(path: *const c_char, permissions: u32) -> bool` (calls at 1099, 1270, 1296, 1297 pass `path1` (tr_pathbuf) and octal literals: `path.operator_auto() as *const c_char`, `0o640`) |
| `struct XnameTestData { string_view input; string_view output; }` | `#[repr(C)] #[derive(Clone, Copy, Debug)] pub struct FileTest__XnameTestData { pub input: &'static [u8], pub output: &'static [u8] }` (module level, emitted before `FileTest`) |
| `static void testPathXname(XnameTestData const* data, size_t data_size, std::string_view (*func)(std::string_view, tr_error*))` | `FileTest::testPathXname(data: *const FileTest__XnameTestData, data_size: usize, func: for<'a> fn(&'a [u8], Option<&mut tr_error>) -> &'a [u8])` (calls at 737, 763 pass `x.data(), x.size(), tr_sys_path_basename`; the dirname call at 738 is commented out upstream) |
| `static void testDirReadImpl(tr_pathbuf const& path, bool* have1, bool* have2)` | `FileTest::testDirReadImpl(path: &tr_pathbuf, have1: &mut bool, have2: &mut bool)` (calls at 1333-1348 pass `&test_dir, &mut have1, &mut have2`) |

Module-level constants: `pub const NATIVE_PATH_SEP: &[u8] = b"/";`.

## Signatures used (Rust definition file:line)

- `tr_pathbuf` = `tr_strbuf<u8, 4096>` (tr_strbuf.rs:721); `tr_pathbuf::new__2<A: tr_strbuf__Args<N>>(args)` (tr_strbuf.rs:128): tuples of `&Vec<u8>`, `&u8`, `&[u8]`, `&[u8; N]`, `&tr_pathbuf`; `sv()` (290), `operator_auto()` (548, the C++ `char const*` conversion), `HasCStr` impl (724).
- `tr_sys_dir_create__2<T: HasCStr>(path: &T, flags: i32, permissions: i32, error)` (file.rs:626): C++ overload with `T const&`.
- `tr_sys_path_remove__2<T: HasCStr>(path: &T, error)` (file.rs:399).
- `tr_sys_path_get_info(path: &[u8], flags: i32, error) -> Option<tr_sys_path_info>` (file_posix.rs:230).
- `tr_sys_path_info { pub r#type: tr_sys_path_type_t, pub size: u64, pub last_modified_at: i64 }` (file.rs:171); `tr_sys_path_info::new()` (file.rs:177); `isFile()`/`isFolder()` (file.rs:152/162).
- `tr_sys_path_type_t`: `TR_SYS_PATH_IS_FILE/IS_DIRECTORY/IS_OTHER` (file.rs:130-134), `TR_SYS_PATH_NO_FOLLOW` is `tr_sys_path_get_info_flags_t` (file.rs:103): use `.0 as i32`.
- `tr_sys_file_open(path: *const c_char, flags: i32, permissions: i32, error)` (file_posix.rs:870); `TR_SYS_FILE_READ` (file.rs:73, `.0 as i32`).
- `tr_sys_file_read(handle, buffer: *mut c_void, size: u64, bytes_read: Option<&mut u64>, error)` (file_posix.rs:1007); `tr_sys_file_read_at(..., size: u64, offset: u64, ...)` (file_posix.rs:1058); `tr_sys_file_close(handle, error)` (file_posix.rs:984).
- `tr_sys_dir_open(path: &[u8], error) -> tr_sys_dir_t` (file_posix.rs:1815); `tr_sys_dir_read_name(handle, error) -> *const c_char` (file_posix.rs:1843); `tr_sys_dir_close(handle, error) -> bool` (file_posix.rs:1878); `TR_BAD_SYS_DIR` (file.rs:68), `TR_BAD_SYS_FILE` (file.rs:50).
- `tr_error::new()` (error.rs:28), `operator_bool(&self)` (error.rs:81), `Display` (test_fixtures.rs:68).
- `SandboxedTest::currentTestName() -> Vec<u8>` (test_fixtures.rs:393); `createFileWithContents__2(path: &[u8], payload: &[u8])` (test_fixtures.rs:561); `createFileWithContents__3(path: &[u8], payload: *const c_void)` (test_fixtures.rs:571).
- `SessionTest` field `pub(crate) session_: *mut tr_session` (test_fixtures.rs:1101); `SessionTest::SetUp/TearDown` inherent (test_fixtures.rs:1060/1076); `session.configDir(&self) -> &Vec<u8>` (session.rs:2009).
- `shim::time_now() -> i64` (shim/time.rs:217); `shim::slice_from_raw_parts` (shim/slice.rs:20, unsafe); `shim::B<'a>(pub &'a [u8])` (shim/strings.rs:21); `beprint!` (shim/strings.rs:96); `sv!` (shim/strings.rs:9).
- gtest macros: `EXPECT_*!`, `FAIL!` (shim/gtest.rs:552), `TEST_F!`, `Fixture` trait.
- `libc::strchr`, `libc::strlen`, `libc::strcmp`, `libc::symlink`, `libc::link`, `libc::stat` (libc crate).

## Build-fix reconcile points

- `FileTest` is `pub struct` with `pub base: SessionTest`, not `TransmissionTest`: the `SessionTest` fixture path is live since 5g.
- Helpers `createTestDir` (`&mut self`) and the statics are called from parts .02-.04 with the names above. `pathContainsNoSymlinks` and `validatePermissions` take raw `*const c_char` / `u32`.
- Unused parameter `dst_is_dir` in `FileTest::createSymlink` (kept under `[[maybe_unused]]` upstream, Linux build) and some `let mut` that are never reassigned (`fd`, `err` in `testDirReadImpl`) may produce warnings only.
- `tr_sys_path_get_info` takes `&[u8]`, so every call with a `tr_pathbuf` uses `.sv()`.
- `FAIL!()` in `testDirReadImpl` returns from the fn (void), as `FAIL()` does upstream.
- The `TEST_F` bodies use `this.createTestDir(...)`, `SandboxedTest::createFileWithContents__2/__3`, `FileTest::createSymlink(...)`.
- `FileTest__XnameTestData` is the nested-type name for `XnameTestData`; parts .03/.04 use the same name.
