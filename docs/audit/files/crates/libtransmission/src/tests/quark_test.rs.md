# crates/libtransmission/src/tests/quark_test.rs
lines: 57 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/tests/quark_test.rs:31-43 — the C-style `for (size_t i = 0; ...)` is a manual `while` with a hand-advanced index; `for i in 0..(TR_N_KEYS as usize)` expresses the same loop, and the `wrapping_add` at :43 becomes unnecessary.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/quark_test.rs:37-39 — `ASSERT_TRUE!(q.is_some())` is followed by `debug_assert!(q.is_some())` at :39, which checks the same condition twice; the `unwrap` at :41 already panics on None.

## COMPLEXITY
- none

## REWRITE?
no — two short tests; the loop rewrite is local.
