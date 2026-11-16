# crates/libtransmission/src/file_capacity.rs
lines: 822 | unsafe: 16

## BUG?
- crates/libtransmission/src/file_capacity.rs:480 — quotactl is called with Linux argument order (cmd, device, id, addr) for every target, while C++ line 449 uses device-first order on __APPLE__/BSD, so the non-Linux branches were dropped and macOS would be mis-called.
- crates/libtransmission/src/file_capacity.rs:528 — spaceused always uses dqb_curspace via btodb, but C++ line 518 uses dqb_curbytes on __APPLE__, so macOS usage values diverge.
- crates/libtransmission/src/file_capacity.rs:543,545 — the *1024 scaling is applied unconditionally, but C++ lines 537-538 (__APPLE__) return unscaled values, so macOS free/total are off by 1024x.
- crates/libtransmission/src/file_capacity.rs:533 — `limit - spaceused` is unchecked i64 subtraction that can overflow when the u64 quota fields exceed i64::MAX.
- crates/libtransmission/src/file_capacity.rs:366 — when the last '/' is at index 0 the path becomes "" and "/" is never probed, so root-mounted paths get no quota device (same as C++ line 365).
- crates/libtransmission/src/file_capacity.rs:212,308 — mnt_fsname/mnt_type are read after endmntent() closed the stream, relying on getmntent's static storage (C++ lines 207-210 share this order); getmntent is also not thread-safe.
- crates/libtransmission/src/file_capacity.rs:295 — mnt->mnt_fsname is dereferenced with no null check, unlike the mnt_dir check at line 199; low risk but inconsistent.
- crates/libtransmission/src/file_capacity.rs:496,502 — u64 quota limits are cast to i64 without range check, so values >= 2^63 wrap negative (C++ does the same implicit conversion).
- crates/libtransmission/src/file_capacity.rs:670,671 — `f_bavail * f_frsize` and `f_blocks * f_frsize` are unchecked i64 multiplications that can overflow.

## UNSAFE
- crates/libtransmission/src/file_capacity.rs:178,193,209,274,289,305 — FFI-required — setmntent/getmntent/endmntent calls on the mount table stream.
- crates/libtransmission/src/file_capacity.rs:199,212,295,308 — FFI-required — dereference of raw mntent pointers and CStr views of their fields.
- crates/libtransmission/src/file_capacity.rs:351,702 — removable-with-refactor (getdev/getfstype return Option<Vec<u8>> or Option<&CStr>, so callers stop converting raw pointers) — raw C string pointer converted to bytes.
- crates/libtransmission/src/file_capacity.rs:441,661 — FFI-required — zeroed libc C structs (dqblk, statvfs) used as out-params.
- crates/libtransmission/src/file_capacity.rs:480,666 — FFI-required — quotactl and statvfs system calls.

## RUSTIFY
- crates/libtransmission/src/file_capacity.rs:148,244 — getdev/getfstype return `*const c_char` with null as the "not found" sentinel; return Option<Vec<u8>> instead.
- crates/libtransmission/src/file_capacity.rs:178-185,274-281 — manual setmntent/endmntent pairing with early returns; wrap the FILE* in a Drop guard.
- crates/libtransmission/src/file_capacity.rs:191-195,287-291 — `while { mnt = ...; !mnt.is_null() } { ... }` expression-in-condition loop; use `loop` with `let Some(..)` or an iterator.
- crates/libtransmission/src/file_capacity.rs:356-359 — `usize::MAX` used as npos sentinel although rposition already returns Option; use let-else.
- crates/libtransmission/src/file_capacity.rs:433,622,636,730 — raw `*const c_char` parameters and `c_str(..).as_ptr()` at call sites; take &CStr or &[u8] instead.
- crates/libtransmission/src/file_capacity.rs:445,604,667,719 — `{-1,-1}` sentinel capacity signals errors; return Option/Result instead.
- crates/libtransmission/src/file_capacity.rs:717 — errno side channel (`set_errno(EINVAL)`) plus sentinel return; return Err directly.
- crates/libtransmission/src/file_capacity.rs:767 — `info.as_ref().unwrap()` after an is_none check; use let-else, and the call uses camelCase `isFolder()`.
- crates/libtransmission/src/file_capacity.rs:135 — `#[repr(C)]` on a struct holding Vec fields that never cross FFI; drop it.

## DRY / YAGNI / KISS
- crates/libtransmission/src/file_capacity.rs:2 — `c_void` is imported but never used.
- crates/libtransmission/src/file_capacity.rs:12 — `use libc;` is redundant with the `libc::` paths and `use libc::quotactl;`.
- crates/libtransmission/src/file_capacity.rs:148,244 — getdev and getfstype are near-identical mount-table scans (setmntent/getmntent/endmntent loop); extract one helper parameterised by the match predicate and returned field.
- crates/libtransmission/src/file_capacity.rs:611-615 — the xfs branch is empty (HAVE_XQM inactive), so XFS quota is silently skipped and the code only falls through to getDiskSpace; the no-op branch adds nothing.
- crates/libtransmission/src/file_capacity.rs:691,693 — `path` is copied twice (struct literal, then `out.path = path.to_vec()`).
- crates/libtransmission/src/file_capacity.rs:366 — `min(pos, path.len())` is redundant because pos is always less than len.
- crates/libtransmission/src/file_capacity.rs:445,604,667,719 — the `tr_sys_path_capacity { free: -1, total: -1 }` literal is repeated; define one constant or Default.

## COMPLEXITY
- crates/libtransmission/src/file_capacity.rs:148 getdev — about 5 decision points (two null checks, loop condition, path match, final ternary), nesting depth 3.
- crates/libtransmission/src/file_capacity.rs:244 getfstype — about 5 decision points, nesting depth 3, mirror of getdev.

## REWRITE?
yes — the mount-table lookups and quota code are raw-pointer and null-sentinel based, duplicated across getdev/getfstype, and drop the non-Linux quota branches, so values and argument order are wrong off Linux; a single safe mntent helper returning Option/Result would fix both.
