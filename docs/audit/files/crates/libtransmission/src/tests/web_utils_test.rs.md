# crates/libtransmission/src/tests/web_utils_test.rs
lines: 582 | unsafe: 54

## BUG?
- none

## UNSAFE
- crates/libtransmission/src/tests/web_utils_test.rs:52,56,60,64,68,72,85,89,93,97,101,105,118,122,126,130,134,138,151,155,159,163,167,171,225,229,233,237,247,259,263,267,271,285,289,293,297,311,315,319,323,335,339,343,347,359,363,367,371,383,387,391,395 — removable-with-refactor (give `tr_url_parsed_t` borrowed `&'a [u8]` or `Option<&str>` fields, or accessor methods, so the test reads parts without deref) — each deref reads a raw `*const [u8]` field that points into a string literal the test owns.
- crates/libtransmission/src/tests/web_utils_test.rs:419 — removable-trivially — `tr_urlParse(&buf)` takes the Vec's slice directly; `shim::slice_from_raw_parts(buf.as_ptr(), buf.len())` is an unneeded raw slice of a buffer that is not resized during the call.

## RUSTIFY
- crates/libtransmission/src/tests/web_utils_test.rs:45-72 and 77-107 — absent URL parts are represented by empty slices (`""`) as a sentinel, and each present part is a raw pointer; `Option<&[u8]>` or an accessor returning `Option` expresses absence directly.
- crates/libtransmission/src/tests/web_utils_test.rs:433 — `parsed.query = sv!(...) as *const [u8];` assigns a raw pointer field from a cast; a borrowed slice field removes the pointer cast.
- crates/libtransmission/src/tests/web_utils_test.rs:411-422 — the fuzz loop is a manual `let mut i` counter with `while` and `wrapping_add`; `for _ in 0..100_000` is the idiomatic form.
- crates/libtransmission/src/tests/web_utils_test.rs:436-506 — `urlQueryEntries` walks the entries with a `usize` cursor and `wrapping_add` against `end`; iterating `keyvals` directly and asserting the count would be idiomatic.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/web_utils_test.rs:51-53 — the three-line field check (`let uv = unsafe { &*... }; EXPECT_EQ!(...)`) repeats for every part of every case (about 54 times across lines 43-398); one helper taking a field accessor collapses it and leaves a single unsafe site.
- crates/libtransmission/src/tests/web_utils_test.rs:43-398 — `urlParse` is 357 lines of straight-line assertions over nine URLs; a table of (input, expected parts) would remove most of the repetition.

## COMPLEXITY
- none

## REWRITE?
no — The test logic matches upstream; the raw-pointer `tr_url_parsed_t` fields and the repeated checks are fixed by a small change in web_utils plus a helper, not a rewrite.
