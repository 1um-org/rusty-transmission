# crates/tr-libb64-sys/tests/link.rs
lines: 38 | unsafe: 2

## BUG?
- crates/tr-libb64-sys/tests/link.rs:24 — `elen >= text.len()` compares the raw encoder return (which includes newlines) against the newline-filtered `text`, so the check is weak and never validates the returned length.

## UNSAFE
- crates/tr-libb64-sys/tests/link.rs:7,27 — FFI-required — calls the base64 encode and decode C functions on raw buffers with C-defined state structs.

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none

## REWRITE?
no — a small encode/decode round-trip test.
