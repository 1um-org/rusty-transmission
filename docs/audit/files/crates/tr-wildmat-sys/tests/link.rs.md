# crates/tr-wildmat-sys/tests/link.rs
lines: 17 | unsafe: 1

## BUG?
- none

## UNSAFE
- crates/tr-wildmat-sys/tests/link.rs:7 — FFI-required — DoMatch call on NUL-terminated CStrings.

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none

## REWRITE?
no — a small match-table test.
