# crates/libtransmission/src/tests/bitfield_test.rs
lines: 848 | unsafe: 0

## BUG?
- crates/libtransmission/src/tests/bitfield_test.rs:135,172,216 — `set_from_bools` and `set_raw` are safe `pub fn`s (bitfield.rs:804, 769) taking a raw `*const` plus a length, and this safe test code passes `as_ptr()` / `&by as *const u8` with no slice bound, so the length is trusted without any check.
- crates/libtransmission/src/tests/bitfield_test.rs:737-738 — after `b &= a` the test asserts `a.percent()` (still 0.1) instead of `b`, so the AND result is never checked; this mirrors upstream bitfield-test.cc:434-435, so it is a weak assertion carried over, not a port divergence.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/tests/bitfield_test.rs:559,568,577,594,628 — `a.operator_bitor_assign(&b)` instead of `a |= &b` via a `BitOrAssign` impl.
- crates/libtransmission/src/tests/bitfield_test.rs:647,656,665,682,710,723,736 — `operator_bitand_assign(&b)` calls instead of `&=` via a `BitAndAssign` impl.
- crates/libtransmission/src/tests/bitfield_test.rs:135,172,216 — pointer-plus-length arguments mirror C++ `std::data`/`std::size`; `&[bool]` / `&[u8]` slice parameters would remove the raw pointers (see the BUG? item above).
- crates/libtransmission/src/tests/bitfield_test.rs:37,45,64,148,183,243,256,268,277,290,304,318,332,346,360,374,606,692,800 — manual `while` loops with `i = i.wrapping_add(1)` instead of `for i in 0..n`.
- crates/libtransmission/src/tests/bitfield_test.rs:76,85,87,92,94,98,100,102 — `count__2` is a mangled C++-overload-style name; a descriptive name such as `count_range` would read idiomatically.
- crates/libtransmission/src/tests/bitfield_test.rs:124 — `filter(|&&f| f == true)` compares a bool to a literal; `filter(|&&f| f)` is the idiomatic form.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/bitfield_test.rs:243,256,268,277,290,304,318,332,346,360,374 — eleven near-identical loops check `field.test(i)` against a predicate; one helper taking a closure would cover them all.
- crates/libtransmission/src/tests/bitfield_test.rs:606-620,692-706,800-814 — the same even/odd split that fills `a` and `b` is copied three times across bitwiseOr, bitwiseAnd and intersects.
- crates/libtransmission/src/tests/bitfield_test.rs:585-588,673-676,781-784 — the same half-split span setup is repeated across three tests; 716-721,729-734,824-829,837-842 repeat the 10%/5% span setup in bitwiseAnd and intersects.
- crates/libtransmission/src/tests/bitfield_test.rs:435,442,444,451,453,460,462,471,476,485,495,497,502,511 — `EXPECT_TRUE!(!x)` double negation where `EXPECT_FALSE!(x)` says the same thing.

## COMPLEXITY
- crates/libtransmission/src/tests/bitfield_test.rs:234 `bitfields` — about 13 branches (11 loops plus `if` at 246 and 280), nesting depth 2.
- crates/libtransmission/src/tests/bitfield_test.rs:31 `count` — about 4 branches (loops at 37, 45, 64 and `if` at 67), nesting depth 3.
- crates/libtransmission/src/tests/bitfield_test.rs:548 `bitwiseOr`, 636 `bitwiseAnd`, 744 `intersects` — about 3 branches each (loop plus `if`/`else`), nesting depth 2.

## REWRITE?
no — the file is a 1:1 translation of the upstream tests; the operator naming, manual loops, pointer-plus-length APIs and duplicated setup can all be cleaned up locally without rewriting the suite.
