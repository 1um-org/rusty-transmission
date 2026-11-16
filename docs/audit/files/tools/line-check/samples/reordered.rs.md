# tools/line-check/samples/reordered.rs
lines: 136 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/line-check/samples/reordered.rs:10 — fixture copy of good.rs with the `#include <string>` and `#include <string_view>` originals swapped (lines 10 and 12); intentional, the checker must flag the order.

## COMPLEXITY
- none

## REWRITE?
no — the swapped lines are the test input (tools/line-check/tests/cli.rs:76-86), so nothing to rewrite.
