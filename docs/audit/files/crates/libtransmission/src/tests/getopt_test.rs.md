# crates/libtransmission/src/tests/getopt_test.rs
lines: 433 | unsafe: 3

## BUG?
- crates/libtransmission/src/tests/getopt_test.rs:87,91 — the reads `*expected_c.add(n)` and `*expected_args.add(n)` run even after the non-fatal EXPECT_LT at line 83 has failed, so they can read past expected_n (upstream UB-getopt_test-001).

## UNSAFE
- crates/libtransmission/src/tests/getopt_test.rs:81 — FFI-required — the call into the C `tr_getopt`.
- crates/libtransmission/src/tests/getopt_test.rs:87,91 — removable-with-refactor (take `&[i32]` and `&[*const c_char]` slices and read with `.get(n)`) — removes the raw out-of-bounds reads that UB-getopt_test-001 describes.

## RUSTIFY
- crates/libtransmission/src/tests/getopt_test.rs:68 — raw `argv`/`argc`/`expected_*` pointer-plus-count pairs should be slices, so `expected_n` becomes the slice length.
- crates/libtransmission/src/tests/getopt_test.rs:78 — `while { c = ...; c != TR_OPT_DONE }` assigns inside the loop condition; `loop { let c = ...; if c == TR_OPT_DONE { break } ... }` is clearer.
- crates/libtransmission/src/tests/getopt_test.rs:93 — manual counter `n` with `n += 1` indexes the expected arrays; `zip` over the expected slices removes the index and the out-of-range read.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/getopt_test.rs:2 — `c_void` is imported but never used (dead import).
- crates/libtransmission/src/tests/getopt_test.rs:124,140,156,172,188,204,220,236,252,268,286,303,319,335,351,367,383,399,415,431 — each of the 20 TEST_F bodies repeats the same argv[0] literal and the same three-line `runTest(...)` call; a table of (args, expected) cases driven by one test removes the repetition.

## COMPLEXITY
- none

## REWRITE?
no — the test logic is sound; the one real defect (the out-of-bounds reads at lines 87 and 91) is fixed in place by passing slices.
