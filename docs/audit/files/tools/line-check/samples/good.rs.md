# tools/line-check/samples/good.rs
lines: 136 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/line-check/samples/good.rs:1 — lines 1-136 are the base fixture (two sections, 90 original lines) that altered.rs, extra.rs, missing.rs and reordered.rs copy almost verbatim; intentional, not production code.

## COMPLEXITY
- none

## REWRITE?
no — a passing fixture that matches upstream exactly, as asserted by tools/line-check/tests/cli.rs:43.
