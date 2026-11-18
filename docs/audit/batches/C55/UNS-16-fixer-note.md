# UNS-16 fixer note (D-6130)

Partial unit: the parts that are safe while track B holds `show.rs` (its C `stdout` static and `fputc`/`fflush` stay).

## Changes
- shim/time.rs: `system_clock`/`time_now` on `SystemTime`; `steady_clock` on `Instant` (process-local origin, offset one day so `now - long duration` stays positive). Grep: no caller compares steady/system readings with libevent monotonic values (users: watchdir, verify, daemon lock deadline, test_fixtures waits, timer_test, all compare only steady with steady). `clock_gettime` and `time(2)` unsafe removed (2).
- shim/sys.rs: `errno()` via `io::Error::last_os_error`. `set_errno` and the `errno_location` pair stay (std has no setter).
- shim/gtest.rs: `TestInfo::name()` / `test_suite_name()` return `&CStr`; test adapted, same assertion.
- shim/strings.rs: stderr writes (`c_stderr_write`, `try_c_stderr_write`, `beprint!`, `output_exit_code`) go through `std::io::stderr` (unbuffered, same as C stderr, so ordering with the daemon's C `stderr` log stream is kept). Failures still set OUTPUT_FAILED (SHIM-B11 tests pass). New safe `c_stdout_flush()`, `c_stdout_stream()`, `c_stderr_stream()`. stdout stays on C stdio (D-045) because `show.rs` still uses `fputc`/`fflush(stdout)` on the C stream: moving it to std's buffer would reorder output.
  Part 2 (review: closed stderr no longer sets OUTPUT_FAILED): not reproducible. The Rust runtime reopens a closed fd 0-2 as /dev/null before `main` (verified on Linux daemon `-V 2>&-` exit 0, and on macOS with a probe: stderr write and dup both succeed), so no Rust binary ever sees a closed fd 2; `2>&-` exits 0 independent of the write path. A dup-based `std_stderr_write` was tried: same result, reverted (no effect, no test can fail before it).
- daemon.rs: `extern static stderr` removed (4 unsafe), `printf` x2 becomes `bprint!` (same C stdout stream; a failed write is now recorded for the exit code, anchor daemon.254).
- create.rs: `extern static stdout` removed; `fflush` via `c_stdout_flush()` (1 unsafe left: strtoul).
- test_fixtures.rs: `cstr_to_sv` call sites use the `c_sv` helper, `getenv` -> `std::env::var_os`, `currentTestName` on `&CStr`, `strlen` via `c_sv` (11 unsafe removed). `SessionTest::session()` already exists (UNS-14 can use it).

## Unsafe (scripts/count-unsafe.sh; shim is not counted)
daemon.rs 85 -> 80; test_fixtures.rs 52 -> 41; create.rs 2 -> 1; log.rs 4 -> 4. TOTAL 3324 -> 3307. Shim: time.rs 2 -> 0, sys.rs 5 -> 4 (grep), gtest.rs unchanged tests.

## Wrappers kept / DEFERRED
- Kept: `c_stdout_write`/`try_c_stdout_write` on C stdio; C stdout/stderr statics now only in shim/strings.rs (2 extern statics).
- DEFERRED: show.rs:18-21,668,900,926 (track B: stdout static, fflush, fputc) -> then stdout can go to std::io.
- DEFERRED: daemon.rs `log_stream_` stays a `FILE*` (fopen/fwrite/fflush/fclose, lines ~680-880): needs an enum log sink refactor.
- Not done: log.rs (only `tzset` in a test, no std equivalent; BUG-49 wrappers untouched); tr_getopt.rs:104 (libtransmission/src/tr_getopt.rs, not on the list; crates/daemon/src/tr_getopt.rs does not exist); test_fixtures depthFirstWalk/rimraf/blockingFileWrite on std fs (raw C-pointer callbacks used by remove_test.rs, not on the list); `sync()` (no std global sync); SHIM-B16 (file not on list).

## Tests
ci-logs/gr-C55-UNS-16-{before,after}.log: libtransmission lib (shim::, test_fixtures, sandbox, time, sys, errno, log::, remove_test, file_test) 198 passed / 4 ignored both; `-p utils` and `-p daemon` all pass both.

## Suggested records
- DEV daemon.254 locator add: printf -> bprint! in start() (lines ~2041, ~2077); daemon.251 now uses `shim::strings::c_stderr_stream()`; create.001 now `c_stdout_flush()`.
- DEV row needed: `steady_clock` on `Instant` pauses during macOS sleep (CLOCK_MONOTONIC did not); harmless for differences.
