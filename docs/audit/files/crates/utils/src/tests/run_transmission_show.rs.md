# crates/utils/src/tests/run_transmission_show.rs
lines: 203 | unsafe: 0

## BUG?
- crates/utils/src/tests/run_transmission_show.rs:52-63 — a failed `File::create` or `try_clone` silently skips running transmission-show, and the spawn/exit result at 61 is discarded; the failure surfaces only later as a content mismatch with no cause (matches the CMake execute_process with no RESULT_VARIABLE, but loses the error).
- crates/utils/src/tests/run_transmission_show.rs:145-148 — `compare_files_ignore_eol` returns false on any read error, so a missing output file is reported as a content mismatch rather than an I/O error.

## UNSAFE
- none

## RUSTIFY
- crates/utils/src/tests/run_transmission_show.rs:68-72 — `status: i32` set to 0/1 and tested with `status != 0`; a `bool` (`same` / `!same`) is the idiomatic form.

## DRY / YAGNI / KISS
- crates/utils/src/tests/run_transmission_show.rs:74,83 — the `String::from_utf8_lossy(&std::fs::read(..).unwrap_or_default())` expression is repeated for the expected and received files; one helper.
- crates/utils/src/tests/run_transmission_show.rs:124,130 — `let _ = std::fs::remove_file(&output_file)` appears in both branches; hoist it above the `if`.
- crates/utils/src/tests/run_transmission_show.rs:39,45 — `env_lc_all` and `env_tz` are single-use locals; inline the literals into the `.env(...)` calls.
- crates/utils/src/tests/run_transmission_show.rs:9 — TEST-ONLY: `run_transmission_show` is called only from the `AddShowTest!` macro expansions in this file.
- crates/utils/src/tests/run_transmission_show.rs:141 — TEST-ONLY: `compare_files_ignore_eol` is used only by `run_transmission_show`.
- crates/utils/src/tests/run_transmission_show.rs:152 — TEST-ONLY: `program_found` is used only by `run_transmission_show`.
- crates/utils/src/tests/run_transmission_show.rs:177 — TEST-ONLY: `AddShowTest!` macro is used only by the test registrations at lines 193-203.

## COMPLEXITY
- crates/utils/src/tests/run_transmission_show.rs:9 run_transmission_show — about 10 branches (two `if let Ok`, status, diff-program fallback chain), depth 4 at lines 93-107.

## REWRITE?
no — a direct test harness port; fix the discarded errors and the status-as-int, and dedupe the output-reading helper.
