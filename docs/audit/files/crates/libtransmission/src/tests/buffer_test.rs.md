# crates/libtransmission/src/tests/buffer_test.rs
lines: 177 | unsafe: 0

## BUG?
- crates/libtransmission/src/tests/buffer_test.rs:65 — `EXPECT_FALSE!(buf.starts_with(b"Hello!\0"))` adds a NUL to the needle that the C++ line 64 (`"Hello!"`) does not have, so the check can never match ASCII text and would still pass if `starts_with` wrongly matched "Hello!"; use `b"Hello!"` or `sv!("Hello!")`.
- crates/libtransmission/src/tests/buffer_test.rs:109 — same vacuous `b"Hello!\0"` needle in the multi-segment test, diverging from C++ line 108 (`"Hello!"`).

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/tests/buffer_test.rs:126,175 — `let mut i: i32 = 0; while i < 100 { ... i = i.wrapping_add(1); }` should be `for _ in 0..100`.
- crates/libtransmission/src/tests/buffer_test.rs:87,89,91,94,96,98,100,102,104,107,109,111,113,115,117 — `Option<Box<Buffer>>` with `.as_mut().unwrap()` / `.as_ref().unwrap()` on every access; `let mut buf = Box::new(Buffer::new());` (the C++ `make_unique`) needs no Option layer.
- crates/libtransmission/src/tests/buffer_test.rs:45,50,63,89,94,107 — `add__2` and `new__2` are C++ overload-mangled names; distinct idiomatic names would remove the suffixes.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/buffer_test.rs:46-73 and 90-117 — the same 14-assertion `starts_with` sequence is duplicated for the single-segment and multi-segment tests; a helper taking `&Buffer` would share it.
- crates/libtransmission/src/tests/buffer_test.rs:34,78,123 — the `|this|` closure parameter is unused in each `TEST_F!` body (drop it if the macro arm allows).

## COMPLEXITY
- none

## REWRITE?
no — straightforward assertion port; the needed fixes are the NUL-terminated needle and the Option/loop cleanup.
