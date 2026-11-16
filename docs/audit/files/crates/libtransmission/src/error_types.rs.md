# crates/libtransmission/src/error_types.rs
lines: 74 | unsafe: 0

## BUG?
- crates/libtransmission/src/error_types.rs:46-58 — `tr_error_is_enoent` has no Windows branch; upstream's `ERROR_FILE_NOT_FOUND` / `ERROR_PATH_NOT_FOUND` check (upstream L47-49) is dropped, so on Windows it matches only errno `ENOENT`.
- crates/libtransmission/src/error_types.rs:62-74 — `tr_error_is_enospc` drops upstream's `ERROR_DISK_FULL` branch (upstream L63-65), so on Windows it matches only errno `ENOSPC`.
- crates/libtransmission/src/error_types.rs:37,39 — `TR_ERROR_EINVAL` and `TR_ERROR_EISDIR` are only the POSIX values; the Windows mappings (upstream L25, L27) are not ported.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/error_types.rs:46-58,62-74 — integer errno comparisons; matching on `io::Error::kind()` (`ErrorKind::NotFound`, `ErrorKind::StorageFull`) would be platform-neutral, though callers pass raw `i32` codes, so the signatures would change.

## DRY / YAGNI / KISS
- crates/libtransmission/src/error_types.rs:34 — `use libc;` is redundant under edition 2018+, since `libc::` paths resolve without it.

## COMPLEXITY
- none

## REWRITE?
no — two constant predicates and two constants; only the Windows gap needs work, and Windows is out of scope for the port.
