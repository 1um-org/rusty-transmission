# C10 BUG-52: daemon review rows A14-B12..B16

## Changes (crates/daemon only)
- A14-B12 pidfile: `write_pidfile` checks the write (full length) and the close; on failure the caller removes the file it created and `pidfile_created` stays false.
- A14-B13 `sigfd_` is `Option<OwnedFd>`, taken in `cleanup_signals`; the second close in `Drop` is gone.
- A14-B14 early `return 1` paths in `start` call `release_early_exit` (signals, then the event base via `free_event_base`). Covered by ASan/GA gates, not a unit test.
- A14-B15 `set_system_error` format string closes its parenthesis.
- A14-B16 `spawn` stdio redirection moved to `redirect_stdio(path, error)`, which reports a failed open.

## Rows added
- DECISIONS: D-1630.
- DEVIATIONS: daemon.252, daemon_posix.004, daemon_posix.005.

## Tests
- `daemon::sigfd_tests::sigfd_is_closed_once`: fails before (IO safety abort: fd reused by a later pipe was closed by Drop), passes after.
- `daemon_posix::error_tests::set_system_error_closes_parenthesis`: fails before, passes after.
- `daemon::pidfile_tests::write_pidfile_reports_full_device` (linux only, /dev/full): new helper, no before run (helper did not exist).
- `daemon_posix::error_tests::redirect_stdio_reports_missing_path`: new helper, no before run.

## Evidence
- `ci-logs/gr-C10-BUG-52-before.log`, `ci-logs/gr-C10-BUG-52-before-b15.log` (before), `ci-logs/gr-C10-BUG-52-after.log` (4 passed), `ci-logs/clippy-C10-BUG-52.log` (rc 0), `ci-logs/fmt-C10-BUG-52.log` (rc 0 for `fmt --check`).
- unsafe count (grep -c unsafe): daemon.rs 100 -> 100, daemon_posix.rs 32 -> 29.
