# crates/libtransmission/src/tests/file_test.rs lines 1-1196
lines: 1196 | unsafe: 14

## BUG?
- crates/libtransmission/src/tests/file_test.rs:422 — `createFileWithContents__3` receives a NUL-terminated C string as an untyped `*const c_void`, so the written length is implied by the helper and not passed explicitly (unlike the `&[u8]` overload used at 575); the size checks at 436 and 499 depend on it.
- crates/libtransmission/src/tests/file_test.rs:434 — `info.as_ref().unwrap()` follows a non-aborting `EXPECT_TRUE!(info.is_some())`, so a failed check panics instead of reporting cleanly; the C++ original dereferences an empty optional here (UB).
- crates/libtransmission/src/tests/file_test.rs:977 — `[..].concat().as_ptr()` takes a pointer into a temporary Vec that is only valid until the end of that statement; it is correct here but fragile.

## UNSAFE
- crates/libtransmission/src/tests/file_test.rs:116,139 — removable-with-refactor (std::os::unix::fs::symlink and std::fs::hard_link) — the libc calls only create links and can take path types.
- crates/libtransmission/src/tests/file_test.rs:174 — removable-with-refactor (byte-slice position search for `b'/'`) — strchr over a raw C string.
- crates/libtransmission/src/tests/file_test.rs:229,232 — removable-with-refactor (std::fs::metadata with PermissionsExt::mode) — zeroed libc::stat buffer and raw stat call.
- crates/libtransmission/src/tests/file_test.rs:171,192,198,211 — removable-with-refactor (CStr::from_ptr then split on `/`) — pointer arithmetic walks the path string.
- crates/libtransmission/src/tests/file_test.rs:275 — removable-with-refactor (take `&[FileTest__XnameTestData]` instead of a raw pointer and count) — reads through `data.add(i)`.
- crates/libtransmission/src/tests/file_test.rs:340,349,357 — removable-with-refactor (match on CStr::from_ptr(name).to_bytes(), with tr_sys_dir_read_name returning a typed name) — strcmp on directory entry names.
- crates/libtransmission/src/tests/file_test.rs:99 — removable-with-refactor (pass configDir or &Session from the fixture) — dereferences the fixture's raw `session_` pointer.

## RUSTIFY
- crates/libtransmission/src/tests/file_test.rs:263 — raw data pointer plus count and a manual `while` index loop (270, 300 with `wrapping_add`); take a slice and use `for`.
- crates/libtransmission/src/tests/file_test.rs:164 — pathContainsNoSymlinks walks a C string with strchr/strlen pointer arithmetic; iterate over `&[u8]` or `Path::components`.
- crates/libtransmission/src/tests/file_test.rs:203 — `info.is_none() || (!info.as_ref().unwrap().isFile() && ...)` unwraps twice; use `let Some(info) = info else { return false };`.
- crates/libtransmission/src/tests/file_test.rs:337 — strcmp chain in testDirReadImpl; match on byte slices.
- crates/libtransmission/src/tests/file_test.rs:111,134,224 — createSymlink, createHardlink and validatePermissions take `*const c_char` and call libc; accept `&[u8]` or `&Path`.
- crates/libtransmission/src/tests/file_test.rs:250 — `#[repr(C)]` on a Rust-only fixture table with `&'static [u8]` fields is unnecessary.
- crates/libtransmission/src/tests/file_test.rs:422 — `c"test".as_ptr() as *const c_void` should be the `&[u8]` form used at 575 (`b"test"`).
- crates/libtransmission/src/tests/file_test.rs:1137,1153 — `shim::c_str(&resolved).as_ptr()` passed to a C-string helper; pass `&resolved` directly.
- crates/libtransmission/src/tests/file_test.rs:411 — out-param error plumbing (`Some(&mut err)` followed by `EXPECT_FALSE!(err.operator_bool(); err)`); return a Result instead.
- crates/libtransmission/src/tests/file_test.rs:573,604 — non-snake-case locals `Contents` and `Expected`.
- crates/libtransmission/src/tests/file_test.rs:315 — `let mut dd` is never reassigned.
- crates/libtransmission/src/tests/file_test.rs:103,205,216,232 — `return` in tail position; use tail expressions.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/file_test.rs:558,702,1011,1079,1098,1162 — six copies of the "unable to run symlink tests" beprint fallback with a hard-coded "TestBody"; one helper.
- crates/libtransmission/src/tests/file_test.rs:469,658,855 — the same symlink/directory/file setup and teardown triad is repeated in getInfo, pathExists and pathIsSame.
- crates/libtransmission/src/tests/file_test.rs:471,528,660,684,857,880,895,918,944,958,962,976,1023,1032,1057,1085,1131,1147 — `FileTest::createSymlink(path.operator_auto() as *const c_char, ...)` pointer-cast boilerplate repeated; a path-taking helper removes it.
- crates/libtransmission/src/tests/file_test.rs:422,485,638,669,794,812,929,1019,1055,1127 — identical `createFileWithContents__3(..., c"test" ...)` calls.
- crates/libtransmission/src/tests/file_test.rs:442,633 — the `tr_sys_path_remove__2(&p, None)` and `EXPECT_FALSE!(error.operator_bool(); error)` pairs repeat about 50 and 60 times across the file; helpers would shorten each test.
- crates/libtransmission/src/tests/file_test.rs:860,864 — use the raw-pointer overload `tr_sys_path_is_same` while every other call uses `tr_sys_path_is_same__2`.
- crates/libtransmission/src/tests/file_test.rs:108 — `dst_is_dir` is unused on non-Windows builds and warns; the C++ original had `[[maybe_unused]]`.
- crates/libtransmission/src/tests/file_test.rs:74 — `pub const NATIVE_PATH_SEP` is used once (977); inlining it is simpler.

## COMPLEXITY
- crates/libtransmission/src/tests/file_test.rs:164 — pathContainsNoSymlinks: while loop, null-check if, and path-info if with `||`/`&&`; about 4 branches, nesting 3.
- crates/libtransmission/src/tests/file_test.rs:263 — testPathXname: for-style loop with one if/else; about 3 branches.
- crates/libtransmission/src/tests/file_test.rs:308 — testDirReadImpl: loop with null break, continue, and an if/else-if/else FAIL chain; about 6 branches, nesting 3.
- crates/libtransmission/src/tests/file_test.rs:398 — getInfo: about 165 lines, if/else around the symlink block, about 40 EXPECT macros; about 3 branches.
- crates/libtransmission/src/tests/file_test.rs:767 — pathIsSame: about 345 lines, three if/else pairs plus `&&`, about 60 EXPECT macros; about 8 branches.
- crates/libtransmission/src/tests/file_test.rs:1115 — pathResolve: if/else around the symlink block; about 2 branches.

## REWRITE?
no — this is a line-for-line port with a clear C-to-Rust shim layer; refactor the helpers, the C-string walking and the duplicated symlink triads, but keep every test.
