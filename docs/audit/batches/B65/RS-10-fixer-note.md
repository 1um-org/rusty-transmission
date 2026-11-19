# B65 RS-10 fixer note (disk-io)

Done
- file_posix.rs: `set_error_from_errno(&mut error, errnum)` replaces 27 copies of `error.as_deref_mut().unwrap().set_from_errno(..)` (same unwrap/panic behaviour, errno values untouched).
- watchdir_inotify.rs: `log_watch_error(dirname, code)` replaces three copies of the "Couldn't watch" log (text identical).
- open_files.rs: `log_open_files_error!` macro replaces four "Couldn't create/open/preallocate/truncate" log lines (texts and log levels identical).
- inout.rs: assert uses `checked_add(..).is_some_and(..)`.
- lock_file.rs: `#[must_use]` on `is_held`, `status`, `try_acquire` (no new warnings).
- watchdir_base.rs: `BaseWatchdir__Pending` derives `Default`; `new()` calls it.

Skipped (reason)
- Result error layer, OwnedFd/Dir/Bufferevent handles, enums for path type/preallocation/lock status/watchdir action, Option sentinels, `tr_sys_file_lock` loop, preallocate helpers as two `if`s, NativeMap row, `tr_sys_path_copy`/`get__2`/`processFile` splits, I/O-loop helpers (`read_exact_at`/`copy_range`): change signatures or code order across `//|` lines of 1:1 modules, or touch errno/behaviour paths (B4/B5 notes); belong to a rewrite unit.
- `Watchdir__generic_rescan_interval_` const: only writer is tests/watchdir_test.rs (track C).
- `setTimeoutDuration`/`retryDuration`/`new_move`: pub dead code, stays for DC-03. file_capacity items and cache.rs: rewritten/skipped. Test helpers (file_test, open_files_test): tests are 1:1 with `//|` lines, extraction would reorder them.
- watchdir_inotify `inotify` unsafe sites untouched.

Unsafe (lines containing `unsafe`, before/after): file_posix 11/11, file_capacity 4/4, inout 3/3, watchdir_base 1/1, watchdir_generic 4/4, watchdir_inotify 15/15, others 0. None removed, none moved.

Tests (container): check --workspace --all-targets, clippy -D warnings, fmt ok; lib tests file 74, open_files 10, config_dir_lock 7, watchdir 6 (+2 pre-existing ignored), lock_file 0 (none), inout 1 passed. `//|`/`//@` diff empty. No behaviour change, no DEV rows.

Fix round 1 (review rs11-rs10-review1)
- FIX done: watchdir_inotify `log_watch_error` is now `macro_rules! log_watch_error!`, so the three "Couldn't watch" errors keep their own logged line.
- MORE done: file_posix `tr_sys_file_preallocate` has no `Vec<Option<fn>>`: fallocate64 first, then (unless SPARSE) `full_preallocate_posix` unless errno is ENOSPC; errno reset before each attempt; same final errno/ENOSYS handling.
- Unsafe: unchanged (none touched); none removed, none moved. No DEV row. Tests: file 74, watchdir 6 (2 ignored as before), open_files 10 passed; check, clippy -D warnings, fmt ok; `//|`/`//@` diff empty. Log: ci-logs/test-B65-RS11-RS10-fix1.log.
