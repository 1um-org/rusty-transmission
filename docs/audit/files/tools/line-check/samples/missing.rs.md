# tools/line-check/samples/missing.rs
lines: 135 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/line-check/samples/missing.rs:23 — fixture copy of good.rs with the `tr_error() = default;` original line (good.rs:23) deleted, which shifts every later original up by one; intentional.

## COMPLEXITY
- none

## REWRITE?
no — the deleted line is the test input (tools/line-check/tests/cli.rs:62-73), so nothing to rewrite.
