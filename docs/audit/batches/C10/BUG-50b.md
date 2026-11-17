# C10 BUG-50b: shim fmt/time/strings (partial)

## Changed
- shim/conc.rs: `AsyncFuture::get` rethrows the task panic payload (SHIM-B6).
- shim/fmt.rs: `fmt_strftime_checked`, `fmt_strftime_gmt_checked` (SHIM-B8, UB-remote-100); `fmt_strftime*` keep signatures, fall back to the decimal time_t.
- shim/time.rs: saturating chrono arithmetic (SHIM-B13); `to_time_t` truncates toward zero (SHIM-B12).
- shim/strings.rs: `try_c_stream_write`, `try_c_stdout_write`, `try_c_stderr_write` (SHIM-B11).

## Not done (see DECISIONS D-1615)
SHIM-B7, SHIM-B9, SHIM-B10; utils call-site conversion to the fallible writers (SHIM-B11 follow-up).

## Rows
DECISIONS D-1610..D-1616.

## Tests
- shim::conc::tests::future_get_rethrows_task_panic_payload (before: FAIL, after: ok)
- shim::time::tests::to_time_t_truncates_toward_zero (before: FAIL, after: ok)
- shim::time::tests::arithmetic_saturates (before: FAIL, after: ok)
- shim::fmt::tests::strftime_conversion_failure_is_detected (new API; after: ok)
- shim::strings::write_tests::full_device_write_is_an_error, writes_to_a_regular_file_succeed (new API; after: ok)

## Evidence
- ci-logs/gr-C10-BUG-50b-before.log (rc 101), ci-logs/gr-C10-BUG-50b-after.log (rc 0, 119 shim tests passed)
- ci-logs/final-C10-BUG-50b.log: shim 119 ok, utils all ok, clippy libtransmission -D warnings ok
- ci-logs/fmt-C10-BUG-50b.log: fmt --check ok after cargo fmt on the four shim files
- unsafe count: conc 14->14, fmt 9->9, time 2->2, strings 6->11 (3 new SAFETY-commented writer blocks, 2 test-only fopen blocks)

## Second commit (COORD 10 escalation)
- strings.rs: c_stdio_write returns io::Result; `output_exit_code`; utils create/edit/remote/show `main` use it (SHIM-B11). unsafe: strings 11->5 (port 6), fmt 9, conc 14, time 2 (unchanged).
- fmt.rs: raw locale bytes (B7), overflow panics in fmt_runtime (B9 part). B9 kind check and B10 open: D-1619.
- Tests: shim::fmt::tests::b9_overflowing_{width,precision}_panics (before FAIL, after ok), b7_locale_separator_keeps_raw_bytes, shim::strings::write_tests::{full_device_write_is_an_error (new API output_exit_code), writes_to_a_regular_file_succeed}.
- Logs: ci-logs/gr-C10-BUG-50b-2-{before,after,after2}.log
