# crates/libtransmission/src/tests/block_info_test.rs
lines: 492 | unsafe: 0

## BUG?
- crates/libtransmission/src/tests/block_info_test.rs:38,81,111,135,159,199,252,313,397 — `PieceSize as u32` is a silent u64-to-u32 narrowing; it is correct for the 65536 constant but would hide overflow if the constant grows.
- crates/libtransmission/src/tests/block_info_test.rs:53,54,57,58 — expectations pin that an out-of-range index on an empty `tr_block_info` (via `wrapping_sub(1)` on a zero count) returns 0 instead of panicking; this matches upstream size_t wrap semantics, so intended, but it is a contract worth naming.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/tests/block_info_test.rs:323,339 — manual `let mut i: u64` / `while i < PieceCount` / `i = i.wrapping_add(1)` loop; `for i in 0..PieceCount` is the idiomatic form.
- crates/libtransmission/src/tests/block_info_test.rs:38,45,52,58,81,86,111,114,... — `new__2` and `piece_size__2` are C++ overload-mangled names; distinct idiomatic names (or a constructor taking named args) would remove the `__2` suffixes.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/block_info_test.rs:26,69,99,123,147,187,240,301,385 — the same five-line constant block (ExpectedBlockSize, ExpectedBlocksPerPiece, PieceSize, PieceCount, TotalSize) and the `tr_block_info::new__2(TotalSize, PieceSize as u32)` construction are repeated in nine tests; hoist to module-level consts and one helper.
- crates/libtransmission/src/tests/block_info_test.rs:25,68,98,122,146,186,239,300,384 — the `|this|` closure parameter is unused in every `TEST_F!` body (drop it if the macro arm allows).
- crates/libtransmission/src/tests/block_info_test.rs:31,35,74,78,104,108,128,132,152,156,192,196,... — `wrapping_mul`/`wrapping_sub`/`wrapping_add` on compile-time test constants that cannot overflow add noise; plain arithmetic reads better.

## COMPLEXITY
- none

## REWRITE?
no — a near-1:1 assertion port; cleanup is the constant hoisting and the loop form.
