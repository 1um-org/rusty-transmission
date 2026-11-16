# crates/libtransmission/src/file_posix.rs lines 988-1956
lines: 969 | unsafe: 21

## BUG?
- crates/libtransmission/src/file_posix.rs:1014,1065,1126,1177 — safe `pub fn` takes a raw `*mut/*const c_void` buffer and passes it to libc; only a debug `TR_ASSERT` checks for null, so safe callers can trigger UB.
- crates/libtransmission/src/file_posix.rs:1706,1788 — safe `pub fn` takes raw `*const/*mut c_char` paths and dereferences them through `unsafe` (`cstr_to_sv`, `mkdtemp`) with no validity contract in the signature.
- crates/libtransmission/src/file_posix.rs:1850,1866 — `tr_sys_dir_read_name` returns a raw `d_name` pointer with no lifetime tie to the handle; it dangles after the next `readdir`/`closedir` on that handle.
- crates/libtransmission/src/file_posix.rs:1113 — [upstream-bug: UB-file_posix-004] preserved: EOF (`my_bytes_read == 0`) returns false with no error set, matching the C++ `> 0` / `== -1` split.
- crates/libtransmission/src/file_posix.rs:1482-1487 — [upstream-bug: UB-file_posix-003] preserved: the default arm sets EINVAL but falls through to `fcntl` with a zeroed `l_type`, so the call can still report success.
- crates/libtransmission/src/file_posix.rs:1457,1272,1336,1495 — `libc::flock`, `fallocate64`, `posix_fallocate` and `F_OFD_SETLK` are used with no `#[cfg(target_os)]`/feature gate, where upstream guards them with `#ifdef`; verify this compiles on the macOS target.
- crates/libtransmission/src/file_posix.rs:1243,1272,1336 — `size as off_t` silently wraps for `size > i64::MAX` with no check; same implicit conversion as the C++ original, so this is a truncation hazard but not a new divergence.

## UNSAFE
- crates/libtransmission/src/file_posix.rs:1025,1082,1137,1194 — removable-with-refactor (take `&mut [u8]`/`&[u8]` and a `BorrowedFd`, then use `Read`/`Write` and `FileExt::read_at`/`write_at`) — the raw buffer plus raw fd are what force these blocks.
- crates/libtransmission/src/file_posix.rs:997,1243 — removable-with-refactor (wrap the fd in `OwnedFd`/`File` and use `File::set_len`, with drop replacing `close`) — fd-only libc calls with std equivalents.
- crates/libtransmission/src/file_posix.rs:1272,1336 — FFI-required — `fallocate64` and `posix_fallocate` have no std API.
- crates/libtransmission/src/file_posix.rs:1505 — FFI-required — `fcntl` with `F_OFD_SETLK`/`F_OFD_SETLKW` has no std equivalent.
- crates/libtransmission/src/file_posix.rs:1457 — removable-trivially — `std::mem::zeroed()` for `libc::flock` can be a struct literal listing all fields.
- crates/libtransmission/src/file_posix.rs:1596 — removable-with-refactor (`std::env::current_dir()`) — `getcwd` into a manually grown buffer.
- crates/libtransmission/src/file_posix.rs:1600,1725,1746 — removable-with-refactor (take `&CStr` or `&Path` instead of `*const c_char`) — `cstr_to_sv` wrappers exist only because the public signatures take raw C strings.
- crates/libtransmission/src/file_posix.rs:1670,1735 — removable-with-refactor (`std::fs::DirBuilder::new().mode(permissions)`) — plain `mkdir`.
- crates/libtransmission/src/file_posix.rs:1797 — FFI-required — `mkdtemp` has no std equivalent without a new dependency.
- crates/libtransmission/src/file_posix.rs:1827,1861,1866,1894 — removable-with-refactor (`std::fs::read_dir` returning `OsString` names) — `opendir`/`readdir`/`closedir` and the `d_name` raw deref.

## RUSTIFY
- crates/libtransmission/src/file_posix.rs:991,1014,1065,1126,1177,1237,1348,1444,1583,1706,1788,1822,1850,1886 — C-style `Option<&mut tr_error>` out-param plus `shim::errno()`; return `Result<T, tr_error>` (or `io::Error`) instead.
- crates/libtransmission/src/file_posix.rs:1001,1046,1113,1158,1224,1247,1431,1562,1617,1767,1809,1837,1873,1904 — `is_some()` check followed by `as_deref_mut().unwrap()`; use `if let Some(e) = error.as_deref_mut()`.
- crates/libtransmission/src/file_posix.rs:1014,1065,1126,1177,1788 — raw pointer plus separate size (or `*mut c_char` template) pairs; use `&[u8]`/`&mut [u8]`.
- crates/libtransmission/src/file_posix.rs:1624,1843,1880 — sentinel returns (empty `Vec`, `TR_BAD_SYS_DIR`, null pointer); use `Option`/`Result`.
- crates/libtransmission/src/file_posix.rs:1348,1374,1444,1448,1450,1461,1462,1706,1717 — integer bitmasks (`i32` plus `.0 as i32` casts); use a typed flag set with `contains()`.
- crates/libtransmission/src/file_posix.rs:1357,1367,1397,1398,1404,1408-1417 — `Vec<Option<fn>>` with `.unwrap()`, `insert(len, x)` and nested braces; use `Vec<fn>`, `push`, `iter()` and `if approach(handle, size) { return true; }`.
- crates/libtransmission/src/file_posix.rs:1497,1498,1501-1518 — `Option<bool>` sentinel driving `while result.is_none()`; use `loop` with direct returns (also `result.unwrap()` at 1554,1562,1569).
- crates/libtransmission/src/file_posix.rs:1008,1053,1120,1165,1231,1254,1438,1569,1696,1782,1816,1844,1911 — `return x;` as final statement (needless_return); use tail expressions.
- crates/libtransmission/src/file_posix.rs:1003,1048,1115,1160,1226,1249,1406,1421,1484,1512,1557,1855 — global `errno` through `shim::errno()`/`set_errno`; use `io::Error::last_os_error()` / `raw_os_error()`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/file_posix.rs:1014-1055,1065-1122,1126-1167,1177-1233 — four near-identical read/write bodies that differ only in the syscall and the `> 0` vs `!= -1` check; collapse into one helper parameterised by the syscall closure.
- crates/libtransmission/src/file_posix.rs:1027,1093,1139,1205 — identical `const _: () = assert!(size_of::<u64>() >= size_of::<isize>())` repeated four times; hoist to one module-level assertion.
- crates/libtransmission/src/file_posix.rs:1002,1047,1114,1159,1225,1248,1563,1618,1838,1874,1905,1811 — identical "if error present, set from errno" block repeated about twelve times; one helper function.
- crates/libtransmission/src/file_posix.rs:1258-1343,1351 — `mod preallocate_helpers` with `use super::*` and a glob `use` wraps two private functions used only by `tr_sys_file_preallocate`; inline them (KISS).
- crates/libtransmission/src/file_posix.rs:1399-1401,1408-1417 — the `approaches` Vec is built, then only ever has one entry pushed in the sparse-off branch; the list plus loop is heavier than a two-step `if` sequence (KISS).

## COMPLEXITY
- crates/libtransmission/src/file_posix.rs:1444 `tr_sys_file_lock` — about 9 branch points (3-arm match, while, nested if/else-if chain, two error branches), nesting depth 3.
- crates/libtransmission/src/file_posix.rs:1706 `tr_sys_dir_create` — about 8 branch points (flags, EEXIST, info-type check, error branches), nesting depth 3.
- crates/libtransmission/src/file_posix.rs:1637 `tr_mkdirp_` — about 7 branch points (while loop plus ifs for info, mkdir and end), nesting depth 3-4.
- crates/libtransmission/src/file_posix.rs:1348 `tr_sys_file_preallocate` — about 6 branch points (flags, for, success, ENOSPC, error), nesting depth 3.
- crates/libtransmission/src/file_posix.rs:1583 `tr_sys_dir_get_current` — about 5 branch points (loop, non-null, ERANGE, error).

## REWRITE?
no — these are thin libc wrappers; the error out-param and raw-buffer APIs can be refactored incrementally without rewriting the file.
