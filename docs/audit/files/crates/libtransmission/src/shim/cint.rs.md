# crates/libtransmission/src/shim/cint.rs
lines: 107 | unsafe: 0

## BUG?
- none — all conversions use `as` with the truncation semantics documented at line 16; no upstream C++ line to diverge from.

## UNSAFE
- none

## RUSTIFY
- none — the trait is already idiomatic Rust.

## DRY / YAGNI / KISS
- crates/libtransmission/src/shim/cint.rs:20 — TEST-ONLY: `cast` (only called in the tests at lines 79-84).
- crates/libtransmission/src/shim/cint.rs:23-25 — TEST-ONLY: `wrapping_add`, `wrapping_sub`, `wrapping_mul` (only called in the `wrapping_generic` test at lines 88-105; grep-based, generic call sites may be missed).
- crates/libtransmission/src/shim/cint.rs:26 — TEST-ONLY: `wrapping_neg` (only called in the test at line 94).
- crates/libtransmission/src/shim/cint.rs:28-29 — TEST-ONLY: `leading_zeros`, `trailing_zeros` (only called in the test at lines 104-105).
- crates/libtransmission/src/shim/cint.rs:9-12 — TEST-ONLY: `MAX`, `MIN`, `BITS`, `IS_SIGNED` (only referenced in the tests at lines 62-72 and 68-72).
- crates/libtransmission/src/shim/cint.rs:42-48 — the trait-method forwarders are one-line wrappers around the inherent primitive methods; they exist only to support the trait, so they are not an extra layer to remove.

## COMPLEXITY
- none

## REWRITE?
no — 107 lines of idiomatic, self-contained trait; only the test-only surface is excess.
