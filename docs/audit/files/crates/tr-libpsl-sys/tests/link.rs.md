# crates/tr-libpsl-sys/tests/link.rs
lines: 30 | unsafe: 2

## BUG?
- none

## UNSAFE
- crates/tr-libpsl-sys/tests/link.rs:6,22 — FFI-required — psl C API calls on raw pointers, with an out-param receiving a C-allocated lowercased string.

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none

## REWRITE?
no — small FFI tests.
