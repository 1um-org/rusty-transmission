# BUG-36 (D-2303, cell TB17, branch TB17-F)

Fixer note: `BUG-36-fixer-note.md` (same folder). Code commit: ba14768.

## Changes
- file_posix.rs: copy 0-byte checks and EIO (file_posix.105), destination close check (file_posix.106), read_at EOF EIO (file_posix.107, UB-file_posix-004), lock EINVAL (file_posix.108, UB-file_posix-003).
- file.rs: dir listing ENOENT/ENOTDIR (file.101); TR_SYS_FILE_EXCL flag (file.103).
- open_files.rs: O_CREAT|O_EXCL first, already_existed (open_files.010); preallocate 0-byte loop (open_files.011).
- inout.rs: write_entire_buf 0-byte EIO (inout.010).
- makemeta.rs walkTree error flag (makemeta.302); session.rs (session.569); blocklist.rs (blocklist.102).

## Rows
DEVIATIONS.md: file_posix.105, file_posix.106, file_posix.107, file_posix.108, file.101, file.103, open_files.010, open_files.011, inout.010, makemeta.302, session.569, blocklist.102. No WITHDRAWN rows.
UPSTREAM_BUGS.md: "Fixed in audit (BUG-36)" for UB-file_posix-003, UB-file_posix-004, UB-inout-001 (follow-up).
DECISIONS.md: D-2303 (and D-2300, cell plan).

## Tests (crates/libtransmission/src/tests/bug36_regress.rs, registered in tests/mod.rs)
- bug36_copy_of_source_shorter_than_stat_terminates_with_error (before: hangs, 20 s timeout; after: ok)
- bug36_read_at_eof_sets_error (before: fail; after: ok)
- bug36_invalid_lock_operation_is_einval (before: SIGABRT on debug assert; after: ok)
- bug36_dir_get_files_reports_error (before: fail; after: ok)
- Bug36OpenFilesTest_exclusive_create_decides_already_existed (dangling symlink; before: target preallocated to 4096; after: 0)

Logs: ci-logs/gr-TB17-BUG-36-before.log, ci-logs/gr-TB17-BUG-36-after.log (after also runs file_test, open_files_test, inout, makemeta, blocklist, p6_u, phase6_regress: all pass).

## Checks
Fixer reports clippy -D warnings and fmt clean, line-check OK. Not run again by the paperwork worker (records only).
Not done: shared read_exact_at/write_all_at helper; copy-destination close failure has no entry-point test.
