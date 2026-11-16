# crates/libtransmission/src/tests/values_test.rs
lines: 126 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/values_test.rs:52,59,64,69,74,89,94 — The `Speed::new__3(n, Value__Units::<SpeedUnits>::X)` construction is repeated inline in each assignment, while lines 121-125 use the shorter `SpeedUnits` form, so the test file mixes two spellings for the same call.

## COMPLEXITY
- none

## REWRITE?
no — The file is a small, straightforward translation of the upstream value tests plus one buffer-prefix test; nothing needs restructuring.
