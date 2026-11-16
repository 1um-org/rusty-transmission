# crates/libtransmission/src/macro_probe_a.rs
lines: 11 | unsafe: 0

## BUG?
- crates/libtransmission/src/macro_probe_a.rs:9 — `assert_eq!` runs in a non-test library function, so a mismatch panics in production builds rather than failing a test.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- crates/libtransmission/src/macro_probe_a.rs:6 — `probe_a_value` has no caller anywhere under `crates/` (only `lib.rs:529` declares the module); dead probe code, not TEST-ONLY.
- crates/libtransmission/src/macro_probe_a.rs:7-10 — the `LazyLock` static `G` is always 5 and cancels against the trailing `- 5`, so the function always returns 6; the static adds nothing.

## COMPLEXITY
- none

## REWRITE?
no — a 11-line macro-visibility probe; the dead-code unit decides its fate, and no rewrite is warranted.
