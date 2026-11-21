# RW-29 changed lines of existing tests (cell B89, COORD 91)

Base b32f817f. Every changed line of an existing test, with its reason (RULEBOOK "Migrations"). No test was removed or renamed, no `//|` line changed (line-check OK on all 7 files), no test-only function removed. Line numbers are at the base.

## Mechanical call-line changes (one line per pattern)

| Pattern | Count | Files:lines | Reason |
|---|---|---|---|
| P2 `createFileWithContents(path, X.as_ptr() as *const c_void, n)` / `.cast::<c_void>()` -> `createFileWithContents(path, X, n)` (`&contents` for a Vec) | 9 | remove_test.rs 356, 491, 529, 539, 575; file_test.rs 2279; copy_test.rs 60; torrent_files_test.rs 159, 238 | the helper takes the payload as the slice it already is (`&[u8]`); the `n` argument (3-argument overload) stays |
| P3 `createTmpfileWithContents(tmpl, payload.as_ptr() as *const c_void, n)` -> `createTmpfileWithContents(tmpl, &payload, n)` | 1 | makemeta_test.rs 97 | same as P2 |

## P1 depthFirstWalk lines (byte paths instead of a C string)

| File:line | Before | After | Reason |
|---|---|---|---|
| remove_test.rs:390 | `let mut file_func = \|filename: *const c_char\| {` | `let mut file_func = \|filename: &[u8]\| {` | the walker hands each entry out as `&[u8]` |
| remove_test.rs:392 | `// SAFETY: filename is a NUL-terminated C string passed by depthFirstWalk(), as upstream.` | (removed) | comment of the removed `c_sv` call; nothing unsafe left |
| remove_test.rs:393 | `filenames.insert(c_sv(filename).to_vec());` | `filenames.insert(filename.to_vec());` | the entry already is a byte slice |
| remove_test.rs:398 | `depthFirstWalk(tr_pathbuf::new__2((parent_dir,)).operator_auto() as *const c_char, &mut file_func);` | `depthFirstWalk(parent_dir, &mut file_func);` | the walker takes the path as `&[u8]`; the `tr_pathbuf` C-string detour goes |
| session_test.rs:817 | `depthFirstWalk(c_str(dir).as_ptr(), &mut \|path: *const std::ffi::c_char\| {` | `depthFirstWalk(dir, &mut \|path: &[u8]\| {` | as remove_test.rs:390/398 |
| session_test.rs:821, 832, 835 | `// SAFETY: path is the NUL-terminated entry name that depthFirstWalk passes to this callback.` | (removed, 3 lines) | comments of the removed unsafe blocks |
| session_test.rs:822 | `let info = tr_sys_path_get_info(unsafe { cstr_to_sv(path) }, 0, None);` | `let info = tr_sys_path_get_info(path, 0, None);` | the entry already is a byte slice (1 unsafe removed) |
| session_test.rs:833 | `ASSERT_TRUE!(tr_file_read(unsafe { cstr_to_sv(path) }, &mut contents, None));` | `ASSERT_TRUE!(tr_file_read(path, &mut contents, None));` | same (1 unsafe removed) |
| session_test.rs:836 | `let key = unsafe { cstr_to_sv(path) }.to_vec();` | `let key = path.to_vec();` | same (1 unsafe removed) |

Totals: 21 changed lines in 6 files (17 code lines, 4 SAFETY comment lines removed): remove_test.rs 9 (P1 3 code + 1 comment, P2 5), session_test.rs 7 (P1 4 code + 3 comment), file_test.rs 1, copy_test.rs 1, torrent_files_test.rs 2, makemeta_test.rs 1. Matches the design note r2 §2.

## Not changed

test_fixtures.rs `hk22_deadline_scale_parse` (the one test in that file) is unchanged. move_test.rs is not edited (`settings()` keeps its `*mut tr_variant` return). The new tests are all in the new file tests/rw29_regress.rs (16 tests: 14 `#[test]`, 2 `TEST_F`).
