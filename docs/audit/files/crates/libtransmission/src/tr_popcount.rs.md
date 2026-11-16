# crates/libtransmission/src/tr_popcount.rs
lines: 173 | unsafe: 0

## BUG?
- crates/libtransmission/src/tr_popcount.rs:46-60 — the C++ `static_assert`s (integral type, `sizeof(T) <= sizeof(uint64_t)`, unsigned-size sanity) have no Rust counterpart; the only remaining constraint is the `shim::CInt` bound at line 68.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/tr_popcount.rs:166-170 — `tr_popcnt<T>` is a zero-sized namespace struct around one associated fn; a free generic `fn popcnt<T: CInt>(v: T) -> u32` is the idiomatic form (sole caller bitfield.rs:360 uses `tr_popcnt::<u8>::count`).
- crates/libtransmission/src/tr_popcount.rs:73 — explicit `return` in tail position, and the `unsigned_v` binding at line 71 is used only once.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tr_popcount.rs:55 — the `tr_popcnt__unsigned_T<T>` alias is used only at line 71; inline it.
- crates/libtransmission/src/tr_popcount.rs:166-170 — `#[repr(C)]` and the `Clone, Copy, Debug` derives on a struct that is never built as a value and has no FFI consumer.

## COMPLEXITY
- none

## REWRITE?
no — a three-line popcount wrapper; only the namespace struct and the missing static_asserts need attention.
