# UNS-16 rest (C58): show.rs output and daemon log sink on std

Changes
- crates/utils/src/show.rs: extern `stdout` static removed; `fflush(stdout)` (2 sites) -> `shim::strings::c_stdout_flush()`, `putc('\n', stdout)` -> `shim::strings::c_stdout_write(b"\n")`. Same C stdout stream as `bprint!` (D-045), so bytes and flush order are unchanged. Output is pinned by the existing golden test `run_transmission_show` (reference files).
- crates/daemon/src/daemon.rs: `log_stream_: *mut FILE` -> `LogSink { None, Stderr, File(std::fs::File) }`. Open: OpenOptions append+create (= fopen "a"); one unbuffered write per message (write failure -> note_output_failure); Stderr via `c_stderr_write`; old file closed by drop; flush after pump only for File (no-op). No `c_stderr_stream` use left in daemon.rs.
- DEVIATIONS.md: daemon.256 added, show.251 and daemon.251 withdrawn, show.184 reworded.

Tests: utils + daemon `cargo test`: 67 passed, 0 failed before (ci-logs/gr-C58-UNS-16-before.log) and after (gr-C58-UNS-16-after.log). Workspace build, fmt, clippy -D warnings, line-check (show.rs, daemon.rs), devcheck 0 findings.

Unsafe (count-unsafe.sh): daemon.rs 80 -> 76, show.rs 7 -> 4, create.rs 1 -> 1, strings.rs unchanged; TOTAL 3023 -> 3016.

Kept / DEFERRED
- shim stdout stays on C stdio (D-045: ordering with stderr when redirected); `c_stdout_stream` stays (used by c_stdout_write_impl), `c_stdout_flush` kept (callers show.rs, create.rs), `c_stderr_stream` and the `stderr` extern static in strings.rs deleted (no caller left). DEFERRED: moving shim stdout itself to std::io (strings.rs c_stdout_write_impl + OUTPUT_FAILED), needs a D-045 ruling.
- create.rs stdout lines: nothing further changed (only c_stdout_flush call).
