# crates/libtransmission/src/tests/p6_u16_regress.rs
lines: 82 | unsafe: 2

## BUG?
- none

## UNSAFE
- crates/libtransmission/src/tests/p6_u16_regress.rs:11,46 — FFI-required — calls the C crcany oracle `crc32iscsi_byte`; the cross-check against C is the test's purpose (the C side returns 0 for a NULL pointer, crc32iscsi.c:380, so the NULL call at line 46 is defined).

## RUSTIFY
- crates/libtransmission/src/tests/p6_u16_regress.rs:4 — `use std::os::raw::c_void;` should be `std::ffi::c_void`, the current path.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/p6_u16_regress.rs:36,60,64,80 — repeated `assert_eq!(rust_crc32c(x), c_crc32c(x))` pattern; one helper that takes a slice and a message would do.
- crates/libtransmission/src/tests/p6_u16_regress.rs:51-56,70-77 — two hand-rolled PRNGs (LCG and xorshift) in the same file; one small helper could serve both.

## COMPLEXITY
- none

## REWRITE?
no — a small table-driven oracle test; only the PRNG helper, the import path and the assertion helper need tidying.
