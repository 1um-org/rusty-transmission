# crates/tr-crcany-sys/tests/link.rs
lines: 8 | unsafe: 1

## BUG?
- none

## UNSAFE
- crates/tr-crcany-sys/tests/link.rs:6 — FFI-required — calls the C `crc32iscsi_byte` with a raw pointer obtained from a byte-string slice.

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none

## REWRITE?
no — an 8-line link smoke test.
