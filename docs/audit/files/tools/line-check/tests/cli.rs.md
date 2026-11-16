# tools/line-check/tests/cli.rs
lines: 163 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- tools/line-check/tests/cli.rs:16 — `cwd: &PathBuf` should be `&Path` (clippy `ptr_arg`); the callers pass `PathBuf` values by reference, which deref to `&Path` without change.

## DRY / YAGNI / KISS
- tools/line-check/tests/cli.rs:43 — the literal `"OK good.rs (2 sections, 90 lines)\n"` is repeated at lines 43 and 115, and the same count appears at line 162; a shared const would keep it in one place.
- tools/line-check/tests/cli.rs:12 — `upstream_dir()` repeats the `../../upstream` resolution already in tools/line-check/src/lib.rs:292.
- TEST-ONLY: none (no production code is involved; the helpers at lines 8-37 exist only for these tests).

## COMPLEXITY
- none

## REWRITE?
no — integration tests exercise the built binary end to end and are readable as they are.
