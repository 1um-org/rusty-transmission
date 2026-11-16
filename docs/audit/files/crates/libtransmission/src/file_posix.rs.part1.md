# crates/libtransmission/src/file_posix.rs [lines 1-987]
lines: 987 | unsafe: 19

## BUG?
- crates/libtransmission/src/file_posix.rs:634,776 — no zero-byte guard: when copy_file_range returns 0 (:634-675) or the fallback read reports success with 0 bytes at EOF (:776-806), file_size never decreases, so the loop spins forever if the source is shorter than its stat size; upstream has the same loop shape.
- crates/libtransmission/src/file_posix.rs:817 — the close() result of the destination is discarded, so a write-back failure is lost and the function returns true at :837; inherited from the upstream cleanup.
- crates/libtransmission/src/file_posix.rs:747 — the fallback condition is p6_copy_fallback_errno (also ENOSYS, EOPNOTSUPP, EPERM; defined at :1917, outside this range), diverging from the upstream test quoted at :742; intentional per DEVIATIONS file_posix.103.
- crates/libtransmission/src/file_posix.rs:834-836 — on success the caller's `error` is overwritten via set_from_errno(0) when copy_file_range failed earlier, whereas upstream never writes `error` on success; intentional (UB-file_posix-001) but a visible side effect.

## UNSAFE
- crates/libtransmission/src/file_posix.rs:184,213,245,253,336,520,639,852,936,971 — FFI-required — direct libc calls (posix_fadvise, access, stat, lstat, rename, copy_file_range, remove, open, mkstemp) on caller-supplied paths or fds with no std equivalent for these semantics.
- crates/libtransmission/src/file_posix.rs:761 — FFI-required — two lseek(2) calls on raw file descriptors.
- crates/libtransmission/src/file_posix.rs:366 — FFI-required — realpath(3) writing into a PATH_MAX stack buffer.
- crates/libtransmission/src/file_posix.rs:233,328,331 — FFI-required — zero-initialised libc::stat out-buffers that the stat calls fill; MaybeUninit would still need an unsafe assume_init.
- crates/libtransmission/src/file_posix.rs:370,573 — removable-with-refactor (take &CStr or &[u8] at the API boundary instead of *const c_char) — cstr_to_sv exists only to bridge the raw pointers returned by realpath and passed in as src_path.

## RUSTIFY
- crates/libtransmission/src/file_posix.rs:207,318,512,540,846 — bool return plus `Option<&mut tr_error>` out-param; use Result<(), tr_error> or io::Result.
- crates/libtransmission/src/file_posix.rs:213,520,852,936,971 — -1 sentinel return with errno re-read afterwards; use io::Error::last_os_error() inside a Result.
- crates/libtransmission/src/file_posix.rs:173,589,610,940,975 — TR_BAD_SYS_FILE handle sentinel compared as an integer; use Option<OwnedFd>.
- crates/libtransmission/src/file_posix.rs:406,423,454,491 — usize::MAX used as npos; use Option<usize> or rposition.
- crates/libtransmission/src/file_posix.rs:586,604,881,909-914,943 — flags passed as i32 built from `.0 as i32` casts of TR_SYS_FILE_* masks; use a typed flags set (bitflags).
- crates/libtransmission/src/file_posix.rs:908-916 — NativeMap has a 7th all-zero row that is iterated at :923 as a no-op; use a 6-entry const slice.
- crates/libtransmission/src/file_posix.rs:751-753 — Vec::new() followed by resize(Buflen, Default::default()); use vec![0u8; BUF_LEN].
- crates/libtransmission/src/file_posix.rs:749 — `const Buflen` violates Rust constant naming (non_upper_case_globals); rename to BUF_LEN.

## DRY / YAGNI / KISS
- crates/libtransmission/src/file_posix.rs:219,345,526,578,591,614,654,766,825,835,858,954,977 — the `error.as_deref_mut().unwrap().set_from_errno(...)` / prefix_message block is repeated 13 times, each behind its own is_some check; one helper would replace them.
- crates/libtransmission/src/file_posix.rs:245,253 — the stat and lstat branches differ only in the function called; select the function once.
- crates/libtransmission/src/file_posix.rs:632-675,774-806 — the copy_file_range loop and the read/write fallback loop repeat the same while/chunk/remaining-count structure with different chunk clamps.
- crates/libtransmission/src/file_posix.rs:642 — `TR_ASSERT!(copied == -1 || copied >= 0)` is always true for ssize_t, so it checks nothing (upstream :641 is the same).
- crates/libtransmission/src/file_posix.rs:869-871 — tr_sys_path_native_separators is an identity on POSIX; its production callers (torrent.rs:3665, makemeta.rs:563) discard the return, so it does nothing here; kept for Windows parity.
- crates/libtransmission/src/file_posix.rs:389 — the `error` parameter of tr_sys_path_basename is never used; kept for upstream signature parity.
- crates/libtransmission/src/file_posix.rs:274-296 — info is initialised with a placeholder type of 0 and then overwritten in an if/else chain; build the struct directly.

## COMPLEXITY
- crates/libtransmission/src/file_posix.rs:540 — tr_sys_path_copy, about 19 branches, nesting up to 4 (while :634, then if :646, then if :659); mixes copy_file_range, fallback read/write and error plumbing.
- crates/libtransmission/src/file_posix.rs:439 — tr_sys_path_dirname, about 7 branches, nesting 3 (while, then if/else, then nested if).
- crates/libtransmission/src/file_posix.rs:230 — tr_sys_path_get_info, about 6 branches.
- crates/libtransmission/src/file_posix.rs:877 — tr_sys_file_open, about 6 branches (loop with nested if).

## REWRITE?
no — the file is mostly thin libc wrappers; only tr_sys_path_copy needs restructuring (EOF guard and error handling), not a rewrite.
