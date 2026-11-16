# crates/libtransmission/src/tests/file_piece_map_test.rs
lines: 774 | unsafe: 0

## BUG?
- crates/libtransmission/src/tests/file_piece_map_test.rs:85 — `wrapping_mul/wrapping_add/wrapping_sub` in the `FileSizes[12]` const silently masks underflow, as C++ size_t arithmetic also does.
- crates/libtransmission/src/tests/file_piece_map_test.rs:102-104 — the const assert sums with `wrapping_add`, so it only checks the sum mod 2^64 and cannot detect a wrapped file size.
- crates/libtransmission/src/tests/file_piece_map_test.rs:249,261,586 — `as tr_file_index_t` narrows a `usize` length without a check; correct for 17 entries but unguarded.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/tests/file_piece_map_test.rs:237,274,285,302,336,394,444,599,610,714 — manual `{ let mut i; while i < n { ...; i = i.wrapping_add(1) } }` index loops; `for i in 0..n` is idiomatic.
- crates/libtransmission/src/tests/file_piece_map_test.rs:495,756 — `vec![0; n]` then an `iter_mut().enumerate()` fill; `(0..n).collect()` does it in one expression.
- crates/libtransmission/src/tests/file_piece_map_test.rs:499,511,561,568,570,758,766 — `set__2(ptr, len, pri)` passes a raw pointer and length pair; a slice-taking variant would remove the pair.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/file_piece_map_test.rs:320-323,341-344,361-363,373-376,384-387,403-406,419-422,434-437,453-456,474-477,486-489,504-507,516-519 — the `mark_file_endpoints_as_high_priority(); compare_to_expected(...)` pair repeats 13 times in `priorities`; one helper would remove the repetition.
- crates/libtransmission/src/tests/file_piece_map_test.rs:102-104 — the 17-term `wrapping_add` chain repeats the sum check at line 113; a `const fn` sum over `FileSizes` would replace it.
- crates/libtransmission/src/tests/file_piece_map_test.rs:133 — the trait `SetUp` forwards to the inherent `SetUp` (line 96) via `FilePieceMapTest::SetUp(self)`; the same name shadows and adds indirection.
- crates/libtransmission/src/tests/file_piece_map_test.rs:39,43,71,95 — four separate `impl FilePieceMapTest` blocks hold constants and one method; a single block would do.

## COMPLEXITY
- crates/libtransmission/src/tests/file_piece_map_test.rs:255 — `priorities`, 267 lines, about 8 loop/if sites (274,285,302,309,336,394,444,495); nested while-then-if at 302-313.
- crates/libtransmission/src/tests/file_piece_map_test.rs:580 — `wanted`, 195 lines, about 5 loop sites (599,610,714,756 plus the closure loops).

## REWRITE?
no — a mechanical 1:1 test port; loops and wrapping arithmetic can be tidied in place.
