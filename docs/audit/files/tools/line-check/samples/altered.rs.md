# tools/line-check/samples/altered.rs
lines: 136 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/line-check/samples/altered.rs:35 — fixture copy of good.rs; the only change is the deliberate typo `cade_` in a `//|` line, which the checker must flag.

## COMPLEXITY
- none

## REWRITE?
no — the single deliberate defect is the test input (tools/line-check/tests/cli.rs:48-59), so nothing to rewrite.
