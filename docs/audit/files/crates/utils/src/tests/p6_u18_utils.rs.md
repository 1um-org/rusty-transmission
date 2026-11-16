# crates/utils/src/tests/p6_u18_utils.rs
lines: 225 | unsafe: 0

## BUG?
- crates/utils/src/tests/p6_u18_utils.rs:206-217 — `edit_replace_with_one_argument_fails` asserts only `!status.success()`, so a crash or signal exit of the binary would pass; it does not check the usage/error message.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- crates/utils/src/tests/p6_u18_utils.rs:15 — TEST-ONLY: `run_edit` duplicates `run_edit` in crates/utils/src/tests/p6_ud_edit.rs:5 (same signature, same write/run/read/remove flow); one shared test helper module would serve both.
- crates/utils/src/tests/p6_u18_utils.rs:6 — TEST-ONLY: `tmp` builds the temp path with the same CARGO_TARGET_TMPDIR + pid pattern as the inline path in p6_ud_edit.rs:6-11.
- crates/utils/src/tests/p6_u18_utils.rs:132 — TEST-ONLY: `run_create` is used only by tests in this file.
- crates/utils/src/tests/p6_u18_utils.rs:150 — TEST-ONLY: `contains` is used only by tests in this file.
- crates/utils/src/tests/p6_u18_utils.rs:208-214 — the `path`/`tmp("rep2")` setup inlines what `run_edit` does; the test could use the helper with an assertion on stdout.

## COMPLEXITY
- none

## REWRITE?
no — these are characterization tests that run the real binaries; only the helper duplication and the weak failure assertion are worth fixing.
