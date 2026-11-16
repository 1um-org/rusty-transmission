# tools/u10d/src/main.rs
lines: 118 | unsafe: 0

## BUG?
- tools/u10d/src/main.rs:116 — Unknown or missing subcommand prints usage to stderr but falls through with exit status 0, so scripts cannot detect the failure.
- tools/u10d/src/main.rs:112 — The `num` closure silently substitutes the default when an argument fails to parse (e.g. `emit abc`), losing the parse error.
- tools/u10d/src/main.rs:70 — `Rng(seed | 1)` maps seed 0 and seed 1 to the same stream, so two distinct seeds can emit identical tuples.
- tools/u10d/src/main.rs:105-106 — `bench 0` divides by `n == 0` with no guard and prints NaN timings.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/u10d/src/main.rs:85-101 — The two bench loops repeat the same key-array setup and `DH::new` scaffold, differing only in the fill byte and multiplier.

## COMPLEXITY
- none

## REWRITE?
no — Small, idiomatic test-harness binary with no unsafe code; the findings are minor argument-handling and edge-case fixes.
