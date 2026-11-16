# crates/libtransmission/src/tests/variant_test.rs lines 783-1557
lines: 775 | unsafe: 5

## BUG?
- crates/libtransmission/src/tests/variant_test.rs:1518,1542 — `inplace()` parse is called on an immutable `&[u8]` taken from a static literal; if the inplace parse path writes into its input this writes read-only memory, so the inplace path needs confirming (unverified).

## UNSAFE
- crates/libtransmission/src/tests/variant_test.rs:1476 — removable-with-refactor (safe `&mut [u8]` wrapper around `tr_rand_buffer`) — raw pointer and length come from a live, just-resized `Vec`; FFI-required only if `tr_rand_buffer` is a C-ABI symbol.
- crates/libtransmission/src/tests/variant_test.rs:1524,1548 — removable-with-refactor (index the literal slice as `full_in[offset]`) — raw `as_ptr().add(..)` reads one byte that a bounds-checked index can read.
- crates/libtransmission/src/tests/variant_test.rs:1528,1552 — removable-with-refactor (have `end()` return a `usize` offset into the input) — `offset_from` is pointer subtraction within one allocation.

## RUSTIFY
- crates/libtransmission/src/tests/variant_test.rs:830,832,834,836,838,840,842,844,846,848,861,866,871,876,881,886,891,896,901 — `.index()` is compared against `tr_variant::XIndex.0 as usize` integer constants; a discriminant enum (or `matches!`) removes the integer-as-enum casts.
- crates/libtransmission/src/tests/variant_test.rs:1448,1449,1450,1451,1452 — same integer-index casts used as the expected BTreeMap keys.
- crates/libtransmission/src/tests/variant_test.rs:1333,1335 — `Vec::new()` followed by `reserve(64)`; `Vec::with_capacity(64)` is the idiom.
- crates/libtransmission/src/tests/variant_test.rs:1349 — block-scoped `let n = ...; *n = n.wrapping_add(1);`; `*entry += 1` is the idiom.
- crates/libtransmission/src/tests/variant_test.rs:1471,1483 — manual `while i < 100000` loop with `i.wrapping_add(1)`; `for _ in 0..100000` replaces it.
- crates/libtransmission/src/tests/variant_test.rs:1042,1048,1054,1060,1066,1137,1227 — C++ assert-then-deref (`ASSERT_TRUE!(x.is_some())` then `x.unwrap()`); `let Some(x) = ... else { panic!() }` is the idiom.
- crates/libtransmission/src/tests/variant_test.rs:981,983,1007,1009 — parse failure is reported through an errno-style `error_.code()` field compared to `E2BIG` rather than an `Err` variant.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/variant_test.rs:966,989 — `stackSmashBenc` and `stackSmashJson` have the same flow differing only in codec and input bytes; one helper taking serde and input covers both.
- crates/libtransmission/src/tests/variant_test.rs:1509,1533 — the two loops in `serdeEnd` repeat the same body, and the NUL-append tables at 1495-1506 are duplicated in shape.
- crates/libtransmission/src/tests/variant_test.rs:1040,1130,1234 — `map.as_ref().unwrap()` is repeated about 45 times across `valueIfCanReadBoolsAndIntsInterchangeably`, `dictFindType` and `mapContains`; bind it once after the assert.
- crates/libtransmission/src/tests/variant_test.rs:829,854 — `variantConstructor` and `variantAssingmentOperator` repeat the same nine-type sequence; a shared table removes the duplication while keeping both tests.
- crates/libtransmission/src/tests/variant_test.rs:1371,1372,1373,1374,1375,1377 — identical push arms (`flatten.flattened.push(tr_variant::new__2(*val))`) for scalar alternatives.
- crates/libtransmission/src/tests/variant_test.rs:1406,1408 — the `tr_variant__Visitor` impl forwards every arm to an inherent method of the same name, so `FlattenVisit::operator_call` resolves to the inherent method only by priority, which reads as recursion.
- crates/libtransmission/src/tests/variant_test.rs:1516,1540 — `tr_variant_serde::json().inplace().clone()` clones a just-built serde that is never shared; the clone is unnecessary.
- crates/libtransmission/src/tests/variant_test.rs:1342,1355 — TEST-ONLY: `Flatten` and `FlattenVisit` helper types exist only for `visitsNodesDepthFirst`; not removed now.

## COMPLEXITY
- crates/libtransmission/src/tests/variant_test.rs:1347 — `Flatten::operator_call` (inside `visitsNodesDepthFirst`, line 1303) with a nested visitor of 9 alternatives (1371-1393) plus recursion, roughly 10 branches.

## REWRITE?
no — this is a mechanical port of the C++ tests; the problems are local (unsafe pointer offsets, integer index casts, repeated unwraps), so no structural rewrite is needed.
