# crates/tr-libutp-sys/tests/link.rs
lines: 32 | unsafe: 3

## BUG?
- none

## UNSAFE
- crates/tr-libutp-sys/tests/link.rs:4 — FFI-required — `unsafe extern "C"` send callback whose signature utp_set_callback requires.
- crates/tr-libutp-sys/tests/link.rs:10,30 — FFI-required — utp context calls, and a read of the hand-declared error-name static.

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none

## REWRITE?
no — small FFI tests.
