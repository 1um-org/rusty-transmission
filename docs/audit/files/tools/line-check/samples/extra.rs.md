# tools/line-check/samples/extra.rs
lines: 137 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/line-check/samples/extra.rs:114 — fixture copy of good.rs with the deliberate `//| // invented extra line` added after section 1's Rust code; the checker attributes it to section 1 as an extra line.

## COMPLEXITY
- none

## REWRITE?
no — the invented line is the test input (tools/line-check/tests/cli.rs:89-98), so nothing to rewrite.
