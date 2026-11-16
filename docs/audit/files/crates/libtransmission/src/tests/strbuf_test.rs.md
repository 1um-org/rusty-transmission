# crates/libtransmission/src/tests/strbuf_test.rs
lines: 383 | unsafe: 4

## BUG?
- crates/libtransmission/src/tests/strbuf_test.rs:380-381 — `*src.at(0)` dereferences the mutable accessor on a moved-from buffer whose Vec is unallocated (the comment at line 371 says so), so the test reads memory the buffer does not own.
- crates/libtransmission/src/tests/strbuf_test.rs:222,239 — `buf.at__2(begin)` passes an iterator where the C++ original dereferences `*begin`; confirm this overload dereferences the iterator rather than treating it as an index.

## UNSAFE
- crates/libtransmission/src/tests/strbuf_test.rs:77,88 — removable-with-refactor (store the literal as `&CStr` and use `count_bytes()`) — `strlen` on a literal whose length is already known.
- crates/libtransmission/src/tests/strbuf_test.rs:83 — removable-with-refactor (use a `b"ello, World!\0"` literal instead of `Value.add(1)`) — pointer arithmetic into a string literal.
- crates/libtransmission/src/tests/strbuf_test.rs:267 — removable-with-refactor (make `tr_pathbuf::c_str()` return `&CStr`, then compare `to_bytes()`) — raw read of the `c_str()` pointer.

## RUSTIFY
- crates/libtransmission/src/tests/strbuf_test.rs:72,83,142,276 — NUL-terminated byte-string pointers (`b"...\0".as_ptr()`, `Value as *const u8`) are passed where a slice would do.
- crates/libtransmission/src/tests/strbuf_test.rs:280,284,288,295,299,303,307,321,325,329,336,340,344,348 — the raw-pointer `starts_with__3`/`ends_with__3` overloads are called beside the slice overloads for the same literal; the slice form alone is idiomatic.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/strbuf_test.rs:17-18 — `use crate::tr_strbuf::tr_strbuf;` repeats the glob import on line 17.
- crates/libtransmission/src/tests/strbuf_test.rs:32,53,97,129,152,209 — the same `sv!("Hello, World!")` constant is re-declared in each test; hoist it to one constant.
- crates/libtransmission/src/tests/strbuf_test.rs:274-311,315-352 — the starts_with/ends_with checks repeat one needle list in three forms (char, pointer, sv); a table-driven loop would remove about 60 lines.
- crates/libtransmission/src/tests/strbuf_test.rs:24 — TEST-ONLY: `pub type StrbufTest = TransmissionTest;` is the fixture alias used only by tests in this file.

## COMPLEXITY
- none

## REWRITE?
no — the file is a straight transliteration of upstream TEST_F cases; the items above are fixable in place.
