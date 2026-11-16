# crates/libtransmission/src/tests/phase5_regress.rs
lines: 61 | unsafe: 0

## BUG?
- crates/libtransmission/src/tests/phase5_regress.rs:31-35,43-47,56-60 — each test selects one expectation by `c_char::MIN < 0`, so on any given host only one of the two platform outcomes is checked; the other branch is never exercised there.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/tests/phase5_regress.rs:16-17 — `tr_clientForId` writes into a caller-supplied `buf`/`buflen` and the test rescans for a NUL sentinel; a `-> String` return would remove the out-param and the sentinel scan.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/phase5_regress.rs:54 — `id[4..].fill(b'x')` is a no-op, because `peer_id` (:22) already fills bytes 4..20 with `b'x'`.
- crates/libtransmission/src/tests/phase5_regress.rs:31-35,43-47,56-60 — three identical `if signed_char() { EXPECT_EQ } else { EXPECT_EQ }` blocks; one helper taking both expectations would do.
- TEST-ONLY: crates/libtransmission/src/tests/phase5_regress.rs:10 signed_char, :14 client_for_id, :21 peer_id — test helpers with no production caller; not removed now.

## COMPLEXITY
- none

## REWRITE?
no — three small tests; the helper and the dropped no-op line are local fixes.
