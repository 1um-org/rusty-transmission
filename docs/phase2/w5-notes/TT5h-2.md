# TT5h-2 notes (Phase 2 Wave 5, sub-wave 5h, test translator)

Files:
- `crates/libtransmission/parts/file_test.cc.02.rs.part`: upstream `tests/libtransmission/file-test.cc` lines 339-642 (TEST_F pathExists, pathIsRelative, pathIsSame). No `//@` line. Part .01 (1-338) and parts .03 (643-1027) and .04 (1028-1394) are other tasks.

Verification: 304 `//|` lines, 0 `//@` lines. Assembled with part .01 and `line-check scaffold` lines 643-1394 (scratch `TT5h-2/assembled.rs`); `line-check --upstream upstream` prints OK (1 section, 1394 lines). No cargo run. No edits outside the part and this notes file.

## Counts vs upstream (339-642)

| Form | Upstream (range) | Rust (part .02) |
|---|---|---|
| TEST_F | 3 | 3 |
| EXPECT_TRUE | 32 (8 inactive) | 24 |
| EXPECT_FALSE | 87 (14 inactive) | 73 |
| ASSERT_* / `assert(` | 0 / 0 | 0 / 0 |
| fmt::print / beprint! | 4 / 4 | 4 |

The 22 inactive expectations are the `#ifdef _WIN32` block of pathIsRelative (upstream 404-427). They are `//|` only, under `[no-equivalent-block: out-of-scope platform]` (D-124(3)). Active Rust count = 97 = 119 - 22.

Gaps (`[gap:`): 4. `__FUNCTION__` in the four `fmt::print` sites (pathExists 390, pathIsSame 583, 623, 633); each is written as the literal `"TestBody"` through `beprint!` (same as part .01 line 557).

Test deviations (`[deviation: test]`): none. DEV ids: none. UB ids: none.

## Non-rule forms (no tag)

- `test_dir.data()` (upstream, on a const tr_pathbuf) is `test_dir.c_str() as *const c_char` (tr_strbuf.rs:280): same pointer and content.
- `".." NATIVE_PATH_SEP "missing"` (upstream 565) is `[sv!(".."), NATIVE_PATH_SEP, sv!("missing"), sv!("\0")].concat().as_ptr() as *const c_char`; the temporary lives to the end of the statement.
- `path3.assign(test_dir, "/c"sv)` is `path3.assign((&test_dir, sv!("/c")))` (tr_strbuf.rs:497); `path3` is `let mut`.
- `createSymlink` / `createHardlink` results are discarded where upstream discards them (507, 516, 530, 546, 554, 556, 597, 612); bool, so no `unused_must_use`.
- `"..."` / `"."` / `"missing"` C-string arguments to `createSymlink` / `createHardlink` are `c"...".as_ptr() as *const c_char` (R4.15).
- `pathIsRelative`: `#ifdef _WIN32` (403) tagged `[no-equivalent-block: out-of-scope platform]`; `#else /* _WIN32 */` (428) and `#endif /* _WIN32 */` (433) tagged `[no-equivalent: preprocessor directive]`. The active branch (429-432) is Rust. TEST_F closure param is `_this` (fixture not used upstream either).
- `NOLINTBEGIN` / `NOLINTEND` (438, 640) are comment-only `//|` lines (as version.rs does).

## Signatures used (Rust definition file:line)

- `tr_sys_path_exists__2<T: HasCStr>(&T, Option<&mut tr_error>)`: file.rs:278 (tr_pathbuf arguments, upstream template overload). Raw `tr_sys_path_exists(*const c_char, ..)`: file_posix.rs:207.
- `tr_sys_path_is_relative(&[u8]) -> bool`: file_posix.rs:310 (re-export file.rs:294). Called as `sv!("")`, etc.
- `tr_sys_path_is_same(*const c_char, *const c_char, Option<&mut tr_error>)`: file_posix.rs:318. Used at 495, 497 (char const* plus tr_pathbuf, i.e. the non-template overload).
- `tr_sys_path_is_same__2<T: HasCStr, U: HasCStr>(&T, &U, ..)`: file.rs:315. Used for tr_pathbuf pairs.
- `tr_sys_path_remove__2<T: HasCStr>(&T, ..)`: file.rs:399. `tr_sys_dir_create__2<T: HasCStr>(&T, flags, perms, ..)`: file.rs:626.
- tr_pathbuf `new__2`, `assign`: tr_strbuf.rs:497 (args tuples, as in part .01). `c_str`: tr_strbuf.rs:280. `operator_auto`: tr_strbuf.rs:548. `sv`: tr_strbuf.rs:290. `HasCStr` impl: tr_strbuf.rs:724.
- `tr_error::new()`: error.rs:28; `operator_bool(&self)`: error.rs:81.
- `SandboxedTest::createFileWithContents__3(path: &[u8], payload: *const c_void)`: test_fixtures.rs:571. `SandboxedTest::currentTestName()`: test_fixtures.rs:393.
- Fixture helpers from part .01: `this.createTestDir(..)` (part .01 line 96), `FileTest::createSymlink(dst, src, is_dir)` (line 111, dst first), `FileTest::createHardlink(dst, src)` (line 134).
- Macros: `sv!` shim/strings.rs:9 (`as_bytes`), `beprint!` shim/strings.rs:96.

## Build-fix reconcile points

- `createSymlink` is called here with `dst_is_dir` true and false; part .01's `[[maybe_unused]]` note still applies to the Linux build only.
- Overload choice: tr_pathbuf-pair calls use `__2`; `char const*` mixed calls use the raw `tr_sys_path_is_same`. If the build-fix prefers one form, the change is local to this part.
- No cross-part name is new: every helper named here comes from part .01 or the Rust crate as listed above.
