# crates/libtransmission/src/tests/serializer_tests.rs
lines: 698 | unsafe: 0

## BUG?
- crates/libtransmission/src/tests/serializer_tests.rs:672 — `tr_variant::make_map(0)` passes an argument, while upstream line 671 calls `tr_variant::make_map()` with none; confirm the Rust signature takes a capacity and the value is intended.
- crates/libtransmission/src/tests/serializer_tests.rs:130 — `as i32` silently truncates the i64 fields; matches upstream `static_cast<int>` at C++ line 129, so no divergence, but out-of-range input wraps unchecked.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/tests/serializer_tests.rs:62-67,89-93 — hand-written `operator_eq` plus a `PartialEq` forwarder on `Rect`; `#[derive(PartialEq)]` on the struct at :71 gives the same field-wise comparison.
- crates/libtransmission/src/tests/serializer_tests.rs:571-577,607-611 — same manual `operator_eq`/`PartialEq` pattern for `Endpoint`; `derive(PartialEq)` at :591 would replace it.
- crates/libtransmission/src/tests/serializer_tests.rs:613-635 — `Endpoint__address` and `Endpoint__port` marker types with `Field__MemberPtr` impls stand in for C++ pointer-to-member template arguments; closure accessors on `Field` would drop about 22 lines if the shim allows it.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/serializer_tests.rs:79-82,84-88,597-606 — `new()` builds `let mut this = Self{..}; this` and `Default` forwards to it; return the struct literal directly and derive `Default` on `Rect`.
- crates/libtransmission/src/tests/serializer_tests.rs:300-328,330-358 — `usesLists` and `usesVectors` bodies are identical apart from the container type; one generic helper would cover both.
- crates/libtransmission/src/tests/serializer_tests.rs:315-319,345-349,401-404,412-413 — repeated `value_if::<&[u8]>().unwrap_or(&b""[..])` element checks; a loop over expected values would shorten them.
- crates/libtransmission/src/tests/serializer_tests.rs:582-587 — `Endpoint::operator_ne` has no caller in this file (`EXPECT_NE!` uses `!=`); TEST-ONLY: and redundant once `PartialEq` is derived.
- crates/libtransmission/src/tests/serializer_tests.rs:72-77 — TEST-ONLY: `Rect` struct, used only by this file's custom-converter tests.
- crates/libtransmission/src/tests/serializer_tests.rs:98-163 — TEST-ONLY: `registerRectConverter`, used only by tests in this file.
- crates/libtransmission/src/tests/serializer_tests.rs:592-595 — TEST-ONLY: `Endpoint` struct, used only by the field save/load tests.
- crates/libtransmission/src/tests/serializer_tests.rs:613,625 — TEST-ONLY: `Endpoint__address` and `Endpoint__port` marker types.

## COMPLEXITY
- crates/libtransmission/src/tests/serializer_tests.rs:101 — `ToRect` closure (lines 101-134), about 7 branch points (two `if`s; one with 2 `||` operands, one with 4).

## REWRITE?
no — mechanical test port; remaining items are cosmetic cleanup.
