# tools/line-check/samples/no_section.rs
lines: 6 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/line-check/samples/no_section.rs:3 — a plain `TrError` struct that repeats the Rust struct of good.rs:88; intentional fixture for the no-sections error path.

## COMPLEXITY
- none

## REWRITE?
no — a fixture for the "no sections" error (tools/line-check/tests/cli.rs:101-109).
