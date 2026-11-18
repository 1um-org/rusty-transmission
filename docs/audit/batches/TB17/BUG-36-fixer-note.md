# BUG-36 fixer note (TB17-F)

## What changed
- `file_posix.rs` `tr_sys_path_copy`: a 0-byte `copy_file_range` (source shorter than stat) fails with EIO instead of looping (DEV file_posix.105); the user-space fallback fails on 0-byte read or short/zero write (same row); the destination close is checked: on failure error "Unable to close destination file", partial destination removed, source kept (file_posix.106). Signature unchanged.
- `tr_sys_file_read_at`: EOF (0 bytes, size > 0) sets EIO (file_posix.107, UB-file_posix-004). The inout.007 EIO fix stays (now redundant, harmless).
- `tr_sys_file_lock`: invalid operation (none/both of SH,EX, unknown bits) returns false with EINVAL before the debug asserts and before any fcntl (file_posix.108, UB-file_posix-003). The `_` match arm also yields `Some(false)` so no fcntl is reached.
- `file.rs`: `tr_sys_dir_get_files` records ENOENT/ENOTDIR for a missing/non-folder path (file.101); new `tr_sys_dir_get_files_checked -> Result<Vec<Vec<u8>>, tr_error>` (file.102); Rust-only flag `TR_SYS_FILE_EXCL` (1<<5, file.103), mapped to `O_EXCL` in `tr_sys_file_open`.
- `open_files.rs`: writable open of a not-yet-seen file first tries `O_CREAT|O_EXCL`; EEXIST sets `already_existed` (open_files.010); preallocate fallback loop fails on 0-byte write (open_files.011).
- `inout.rs` `write_entire_buf`: 0-byte write fails with EIO (inout.010).
- `makemeta.rs`: `walkTree` takes `failed: &mut bool`; a directory listing error is logged and `findFiles` returns no files (makemeta.302).
- `session.rs` `get_remaining_files` and `blocklist.rs` `getFilenamesInDir` use the checked form and log a warning on Err (session.569, blocklist.102); result stays empty on error.

## Deviations / scope notes
- `tr_sys_dir_get_files` keeps its `Vec` + `error` signature (watchdir.rs:317 calls it and is off limits); the Result API is the new `_checked` fn. watchdir.rs can move to it later.
- Copy-destination close failure cannot be induced through any entry point (close of a local fd does not fail); covered by code only. The 0-byte progress loops are covered by the sysfs-copy test (parent hangs, fixed returns Err).
- Not done: a shared `read_exact_at`/`write_all_at` helper (the loops each got a local 0-byte check); `tr_sys_file_read`/`write`/preallocate-helper loops in file_posix have no loop of their own.

## Tests (crates/libtransmission/src/tests/bug36_regress.rs, registered in tests/mod.rs)
- `bug36_copy_of_source_shorter_than_stat_terminates_with_error` (before: hangs, 20 s timeout; after: ok)
- `bug36_read_at_eof_sets_error` (before: fail; after: ok)
- `bug36_invalid_lock_operation_is_einval` (before: SIGABRT on the debug assert; after: ok)
- `bug36_dir_get_files_reports_error` (before: fail; after: ok)
- `Bug36OpenFilesTest_exclusive_create_decides_already_existed` (dangling symlink; before: target preallocated to 4096; after: 0)
Logs: ci-logs/gr-TB17-BUG-36-before.log, ci-logs/gr-TB17-BUG-36-after.log (after also runs file_test, open_files_test, inout, makemeta, blocklist, p6_u, phase6_regress: all pass).

## Checks
clippy -D warnings clean, fmt clean, line-check OK on all changed mirrored files. unsafe count (grep -c unsafe), parent vs branch: file_posix 38/38, inout 5/5, open_files 5/5, file 2/2, makemeta 2/2 (port has 5, differs by A11 base), blocklist 11/11, session 328/328.
