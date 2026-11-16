# crates/tr-libnatpmp-sys/tests/link.rs
lines: 30 | unsafe: 6

## BUG?
- none

## UNSAFE
- crates/tr-libnatpmp-sys/tests/link.rs:6,8,14,24,28 — FFI-required — natpmp C calls and `CStr::from_ptr` on C-owned strings.
- crates/tr-libnatpmp-sys/tests/link.rs:22 — FFI-required — `mem::zeroed()` for the C `natpmp_t` struct, which has no Rust constructor.

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none

## REWRITE?
no — small FFI tests; the gateway bytes use `from_ne_bytes`, which yields the network-order memory layout libnatpmp expects.
