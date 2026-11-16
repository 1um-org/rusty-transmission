# crates/libtransmission/src/tests/json_test.rs
lines: 547 | unsafe: 2

## BUG?
- crates/libtransmission/src/tests/json_test.rs:508 — `slice_from_raw_parts(std::ptr::null::<u8>(), 0)` passes a null pointer to a slice constructor; if the shim forwards to `std::slice::from_raw_parts` this is UB even at length 0 (verify the shim).

## UNSAFE
- crates/libtransmission/src/tests/json_test.rs:508 — removable-with-refactor (pass `&[]`) — the unsafe only wraps the shim's raw-slice constructor; `&[]` removes it but drops the null-pointer case the test intends to cover.
- crates/libtransmission/src/tests/json_test.rs:526 — removable-trivially (`serde.parse(&buf)`) — `buf` is a live `Vec<u8>`, so the raw-pointer slice constructor is unnecessary.

## RUSTIFY
- crates/libtransmission/src/tests/json_test.rs:61,98,100,105,117,121,546 — the locale parameter is a raw `*const c_char`; use `&'static CStr` (the `c"..."` literals at :546 already produce CStr values).
- crates/libtransmission/src/tests/json_test.rs:514,517,518,528 — manual index `while` loop with `wrapping_add`; use `for _ in 0..100_000`.
- crates/libtransmission/src/tests/json_test.rs:521,522 — raw pointer plus length passed to `tr_rand_buffer`; a slice-taking wrapper (or `&mut buf[..]`) removes the cast.
- crates/libtransmission/src/tests/json_test.rs:157,227,378,502 — builder configured by separate `serde.inplace().compact()` statements where the C++ chains; a direct chain is more idiomatic if the setters return `Self`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/json_test.rs:161,231,248,273,294,311,321,337,347,… — `get_if::<Map>()` followed by `ASSERT_TRUE(map.is_some())` and `map.as_ref().unwrap()` is repeated about 20 times; a helper or `let Some(map) = … else` would collapse it.
- crates/libtransmission/src/tests/json_test.rs:229-240,246-257,271-282,292-303,319-330,345-356 — the parse → get_if → value_if → EXPECT sequence is repeated six times inside `testUtf8`; factor it into a helper.
- crates/libtransmission/src/tests/json_test.rs:157,227,378,443,461,483,502 — the `tr_variant_serde::json()` builder is constructed inline seven times with minor variations; a shared constructor would reduce noise.

## COMPLEXITY
- crates/libtransmission/src/tests/json_test.rs:220 — `testUtf8`: flat, about 22 ASSERT/EXPECT branch points, depth 1.
- crates/libtransmission/src/tests/json_test.rs:128 — `testElements`: flat, about 15 ASSERT/EXPECT branch points, depth 1.
- crates/libtransmission/src/tests/json_test.rs:362 — `test1`: flat, about 14 ASSERT/EXPECT branch points, depth 1.
- crates/libtransmission/src/tests/json_test.rs:501 — `parseJsonFuzz`: one `while` loop inside a block, about 2 branch points, depth 2.

## REWRITE?
no — this is a faithful gtest port; the raw-pointer parameter, loop and repeated-assert issues are local cleanups.
