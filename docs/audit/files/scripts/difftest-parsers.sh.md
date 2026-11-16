# scripts/difftest-parsers.sh
lines: 66 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- scripts/difftest-parsers.sh:50,58 — the `bs()` batch-size function is defined twice, and the C++ and Rust loops at L49-54 and L57-62 are near-identical.
- scripts/difftest-parsers.sh:52-53,60-61 — paths hard-code `/w/target/difftest` instead of using `$work`/`$out` (L27-29), so changing `work` breaks the loops.

## COMPLEXITY
- none

## REWRITE?
no — Orchestration script; the duplicated batch function and hard-coded paths are the fixes.
