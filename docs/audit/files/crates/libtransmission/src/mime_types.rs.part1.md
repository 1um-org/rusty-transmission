# crates/libtransmission/src/mime_types.rs lines 1-1277
lines: 1277 | unsafe: 0

## BUG?
- crates/libtransmission/src/mime_types.rs:1190 — The suffix table is not sorted: `x_t` (line 1189) is followed by `x32` (line 1190), and a standard binary search (as used by `partition_point` at crates/libtransmission/src/utils.rs:1743) misses `x_b`, `x_t`, `x32` and `x3d`; the same order is in the live table at crates/libtransmission/src/mime_types.rs:2433-2436, and it is inherited from the upstream data.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/mime_types.rs:26 — `#[repr(C)]` only mirrors the C++ struct layout; no FFI use of `mime_type_suffix` exists in `crates/`, so a plain Rust struct is enough (removable-trivially).
- crates/libtransmission/src/mime_types.rs:29,30 — `suffix` and `mime_type` are `&'static [u8]` (C++ `string_view` mirror); `&'static str` would be the idiomatic type (removable-with-refactor (use `&'static str` in the table and in utils.rs lookups)).

## DRY / YAGNI / KISS
- crates/libtransmission/src/mime_types.rs:34-1276 — The 1243-entry C++ table is kept verbatim in `//|` comments and duplicates the live table below it (lines 1278-2522); it is a reference mirror, not dead code, so it is not removed.
- none (no TEST-ONLY items in range)

## COMPLEXITY
- none (no functions in range)

## REWRITE?
no — This is a generated data table with one struct; the only real defect is the sort-order issue above, which is a data fix, not a rewrite.
