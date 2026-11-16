# crates/libtransmission/src/tests/remove_test.rs
lines: 655 | unsafe: 2

## BUG?
- crates/libtransmission/src/tests/remove_test.rs:65 — `sysPathRemove` is a safe fn taking a raw `*const c_char` and forwarding it to `tr_sys_path_remove`, so safe callers can pass a dangling pointer (soundness hazard).
- crates/libtransmission/src/tests/remove_test.rs:342 — `createFiles` is a safe fn that takes `parent: *const c_char` and dereferences it through `tr_sys_path_is_same` and `tr_pathbuf`, with the same soundness hazard as :65.
- crates/libtransmission/src/tests/remove_test.rs:354 — `&(parent as *const u8)` passes a reference to a raw pointer as a `tr_pathbuf` component, unlike every other call site, so it is correct only if the `tr_pathbuf::new__2` shim treats `&*const u8` as a C string (unverified).
- crates/libtransmission/src/tests/remove_test.rs:398 — `tr_pathbuf::new__2((parent_dir,)).operator_auto()` hands a pointer into a temporary to `depthFirstWalk`; it is valid only because the temporary lives to the end of that statement.
- crates/libtransmission/src/tests/remove_test.rs:431,457,483,519,567,613 — `c_str(&parent).as_ptr()` takes a pointer from a temporary and passes it to `createFiles`; valid only within the same statement (fragile, not currently wrong).

## UNSAFE
- crates/libtransmission/src/tests/remove_test.rs:393,625 — removable-with-refactor (have `depthFirstWalk` hand its callback a `&CStr` or `&[u8]` instead of `*const c_char`) — the `unsafe { cstr_to_sv(filename) }` exists only because the callback receives a raw NUL-terminated pointer.

## RUSTIFY
- crates/libtransmission/src/tests/remove_test.rs:65 — raw `*const c_char` parameter; take `&CStr` (or `&[u8]`) instead.
- crates/libtransmission/src/tests/remove_test.rs:342 — raw `*const c_char` parameter for `parent`; take `&[u8]` (as `getSubtreeContents` already does).
- crates/libtransmission/src/tests/remove_test.rs:348,349,351,371 — manual index `while` loop with `i.wrapping_add(1)`; use `for i in 0..files.file_count()` if `tr_file_index_t` is an integer type.
- crates/libtransmission/src/tests/remove_test.rs:636,639,643 — same manual `while` index loop as :348-371 in `PreservesDirectoryHierarchyIfPossible`; use a range `for`.
- crates/libtransmission/src/tests/remove_test.rs:356,491,529,539,575 — `as *const c_void` plus separate `len()` for file contents; pass the byte slice to `createFileWithContents` directly.
- crates/libtransmission/src/tests/remove_test.rs:603,604 — `TR_SYS_DIR_CREATE_PARENTS.0 as i32` integer cast of a flag and a raw `0o777` mode; use typed flags if the shim allows.
- crates/libtransmission/src/tests/remove_test.rs:51,55,59 — string_view constants modelled as `&'static [u8]` through `sv!`; use `&'static str` literals where consumers accept `str`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/remove_test.rs:50,54,58,64,74,314,341,383 — each C++ member is wrapped in its own `impl RemoveTest` block (eight blocks); merge into one impl.
- crates/libtransmission/src/tests/remove_test.rs:296,323 — identical `for file in … { files.add(filename, size) }` loops in `aliceFiles` and `ubuntuFiles`; extract one helper that builds `tr_torrent_files` from a slice.
- crates/libtransmission/src/tests/remove_test.rs:422,448,474,510,558,594 — identical preamble (sandbox dir, `expected_tree` initialisation, first `EXPECT_EQ`) repeated in all six tests.
- crates/libtransmission/src/tests/remove_test.rs:430,456,482,518,566,612 — `createFiles` followed by the same assertion repeated in six tests; extract a helper.
- crates/libtransmission/src/tests/remove_test.rs:435,461,497 — identical `files.remove(...)` plus reset-to-root-and-assert teardown in three tests; extract a helper.
- crates/libtransmission/src/tests/remove_test.rs:488,526,536,572,601,640,647,649,651 — repeated `tr_pathbuf::new__2((&parent, sep, x))` construction and `expected_tree.insert(...to_vec())` (over a dozen times); a small path-join/insert helper removes the noise.
- crates/libtransmission/src/tests/remove_test.rs:43 — TEST-ONLY: `SubpathAndSize` type alias, used only by this file's test helpers.
- crates/libtransmission/src/tests/remove_test.rs:51,55,59 — TEST-ONLY: `Content`, `JunkBasename`, `NonJunkBasename` constants, used only by the tests in this file.
- crates/libtransmission/src/tests/remove_test.rs:65 — TEST-ONLY: `sysPathRemove` helper, used only as a test callback.
- crates/libtransmission/src/tests/remove_test.rs:75 — TEST-ONLY: `aliceFiles` fixture builder.
- crates/libtransmission/src/tests/remove_test.rs:315 — TEST-ONLY: `ubuntuFiles` fixture builder.
- crates/libtransmission/src/tests/remove_test.rs:342 — TEST-ONLY: `createFiles` helper.
- crates/libtransmission/src/tests/remove_test.rs:384 — TEST-ONLY: `getSubtreeContents` helper.
- crates/libtransmission/src/tests/remove_test.rs:408 — TEST-ONLY: `RemoveTest` fixture struct.

## COMPLEXITY
- crates/libtransmission/src/tests/remove_test.rs:342 — `createFiles`, about 3 branch points (outer `while`, inner parent-walk `while`, plus the loop bound), nesting depth 3; the other functions are linear.

## REWRITE?
no — this is a faithful, line-by-line test port; the fixes are local (raw-pointer parameters to slices/CStr, loop and helper extraction), not a rewrite.
