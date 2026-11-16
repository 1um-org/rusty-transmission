# crates/libtransmission/src/tests/torrent_files_test.rs
lines: 361 | unsafe: 1

## BUG?
- crates/libtransmission/src/tests/torrent_files_test.rs:299 — `NotWin32` is hard-coded to `true`, but upstream `TR_IF_WIN32(false, true)` (upstream/tests/libtransmission/torrent-files-test.cc:165) is `false` on Windows, so the expectations at 335-345 would not match Windows behavior.
- crates/libtransmission/src/tests/torrent_files_test.rs:357 — the call passes an extra `true` (`os_specific`) that upstream's one-argument call at upstream/tests/libtransmission/torrent-files-test.cc:201 does not; the test is only faithful if that flag matches the upstream default, which is not verified here.

## UNSAFE
- crates/libtransmission/src/tests/torrent_files_test.rs:258 — removable-with-refactor (`has_any_local_data` takes a slice, so the test passes `&search_path[1..]` instead of `as_ptr().add(1)`) — pointer offset exists only because the API takes pointer plus length.

## RUSTIFY
- crates/libtransmission/src/tests/torrent_files_test.rs:174,186,202,214,226,253,255,259,261 — `find()` and `has_any_local_data()` take a raw pointer plus count (`search_path.as_ptr(), search_path.len()`); a `&[&[u8]]` parameter removes the pairs and the pointer arithmetic at 258.
- crates/libtransmission/src/tests/torrent_files_test.rs:159,238 — `createFileWithContents` takes `*const c_void` plus a length built from `Contents.as_ptr()`; take `&[u8]`.
- crates/libtransmission/src/tests/torrent_files_test.rs:157,169,196,198,224 — overload-suffixed names (`new__2`, `tr_sys_path_rename__2`, `tr_sys_path_remove__2`) are C++ overload leftovers.
- crates/libtransmission/src/tests/torrent_files_test.rs:273 — `parse_torrent_file(..., None, None)` uses trailing optional out-params, and `filename.operator_string_view()` is a C++ operator-name leftover; accept `&[u8]` / `&str` directly.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/torrent_files_test.rs:51 — `#[repr(C)]` on a test fixture wrapper has no FFI purpose; drop it.
- crates/libtransmission/src/tests/torrent_files_test.rs:156-158,235-238 — the "write `/first_dir/hello.txt` with `hello` under the sandbox" setup is duplicated between `find` and `hasAnyLocalData`; extract one helper.
- crates/libtransmission/src/tests/torrent_files_test.rs:167-169,172,184,200,212 and 246-248,251 — the search-path construction (`tr_pathbuf::new__2((sv!("/tmp"),))` and `vec![search_path_1.sv(), search_path_2.sv()]`) is repeated in both tests and in each `find` re-check.
- crates/libtransmission/src/tests/torrent_files_test.rs:177,190,206,218 — `EXPECT_TRUE(found.is_some())` is followed by `debug_assert!(found.is_some())` on the same condition; one check is enough.

## COMPLEXITY
- none

## REWRITE?
no — small mechanical test file; the substantive fixes are the slice-based `find`/`has_any_local_data` signatures and the `NotWin32` constant.
