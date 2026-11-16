# crates/libtransmission/src/tests/file_test.rs lines 1197-2324
lines: 1128 | unsafe: 4

## BUG?
- crates/libtransmission/src/tests/file_test.rs:1727 — the "source exists but is inaccessible" check relies on `chmod(path1, 0)` denying the copy, so it fails spuriously when the suite runs as root (DAC is bypassed); the same assumption is inherited from upstream file-test.cc.
- crates/libtransmission/src/tests/file_test.rs:1976 — `tr_sys_file_truncate` is called on `fd` after it was already closed at 1963, a stale descriptor number that could hit a descriptor reused by another thread; mirrors upstream file-test.cc:1190 (coverity USE_AFTER_FREE note).

## UNSAFE
- crates/libtransmission/src/tests/file_test.rs:1689 — FFI-required — calls `tr_sys_path_native_separators` and reads its returned C string via `shim::cstr_to_sv`.
- crates/libtransmission/src/tests/file_test.rs:1725,1734 — removable-with-refactor (`std::fs::set_permissions` with `std::os::unix::fs::PermissionsExt::from_mode`) — plain `libc::chmod` on a path that is already a valid buffer; the error result is discarded, as in the C++ `(void)chmod`.
- crates/libtransmission/src/tests/file_test.rs:2310 — removable-with-refactor (safe `Option<&CStr>` wrapper around `tr_sys_dir_read_name`) — dereferences the returned name pointer, which is valid only until the next read call.

## RUSTIFY
- crates/libtransmission/src/tests/file_test.rs:1713,1727,1738,1748,1768,1776,1796,1807,1817,1823,1831,1854,1894,1955,1996,2043,2110,2154,2156 — raw `path.operator_auto() as *const c_char` casts passed to `tr_sys_*` calls; pass `&tr_pathbuf`/`sv` where the wrapper allows it.
- crates/libtransmission/src/tests/file_test.rs:1454,1462,1470,1490,1496,1608,1652,1717,1731,1742,1774,1782,1800,1980,2032,2077 — `error = tr_error::new()` reset after each `Some(&mut error)` out-param check; a `Result<_, tr_error>` return removes the manual reset.
- crates/libtransmission/src/tests/file_test.rs:1768,1776,1796,2271,2281 — `TR_BAD_SYS_FILE`/`TR_BAD_SYS_DIR` sentinel compared against the returned handle; `Option`/`Result` return would replace it.
- crates/libtransmission/src/tests/file_test.rs:2300,2303 — null pointer from `tr_sys_dir_read_name` used as the end-of-iteration sentinel; `Option<&CStr>` would replace it.
- crates/libtransmission/src/tests/file_test.rs:1807,1854,1894,1955,1996,2043,1846,1870 — integer open/stat flags built by hand from `.0 as i32` and `|`; typed flag sets would replace them.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/file_test.rs:1894,1955,1996,2043 — identical `tr_sys_file_open(path, WRITE|CREATE, 0o600, None)` expression repeated four times (plus the 0o640 variant at 1807); a helper would remove it.
- crates/libtransmission/src/tests/file_test.rs:1848,1862,1872,1904,1917,1930,1947,1967,2009,2054 — the `debug_assert!(info.is_some())` plus `info.as_ref().unwrap().size` check is repeated ten times; a `size_of(path)` helper would remove it.
- crates/libtransmission/src/tests/file_test.rs:1418,1473,1612,1638,1842,2115,2224,2233 — `createFileWithContents(path, "test")` repeated eight times with the same content.
- crates/libtransmission/src/tests/file_test.rs:1375,1376 — duplicate `"/usr/"` dirname case (also duplicated in upstream file-test.cc:1358-1359); harmless but redundant.

## COMPLEXITY
- crates/libtransmission/src/tests/file_test.rs:1406 `pathRename` — about 4 branches (two if/else for symlink and hardlink) plus about 24 assertions.
- crates/libtransmission/src/tests/file_test.rs:1989 `filePreallocate` — about 4 branches (two if/else on preallocate success), nesting depth 2.
- crates/libtransmission/src/tests/file_test.rs:2254 `dirOpen` — loop plus if, nesting depth 2.

## REWRITE?
no — the tests are straight-line ports of the upstream cases; the cleanups above (helpers, Result/Option returns, typed flags) are incremental refactors, not a rewrite.
