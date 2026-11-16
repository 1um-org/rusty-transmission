# crates/libtransmission/src/tests/open_files_test.rs
lines: 404 | unsafe: 30

## BUG?
- none

## UNSAFE
- crates/libtransmission/src/tests/open_files_test.rs:57,76,82,116,120,124,141,145,148,175,179,185,189,207,235,243,268,272,278,283,302,311,317,320,324,330,333,337,365,390 — removable-with-refactor (one fixture accessor returning the session reference, with a single SAFETY comment, replacing 30 identical deref blocks) — each block derefs the raw `this.session_` pointer; it is valid only because SetUp/TearDown bound its lifetime.

## RUSTIFY
- crates/libtransmission/src/tests/open_files_test.rs:358-369,383-394 — manual `while` loops with an `i32` counter and `i += 1`; use `for i in 0..LARGER_THAN_CACHE_LIMIT`, and make the const `usize` to drop the `as usize` casts at 365, 376-379, 390.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/open_files_test.rs:68-71,109-112,134-137,167-170,199-202,228-229,260-263,296-299 — every test repeats the sandbox-path build plus `createFileWithContents__2`; extract one helper.
- crates/libtransmission/src/tests/open_files_test.rs:66,107,132,165,197,225,258,291,345 — identical `Contents` const redefined in nine tests; hoist to one module-level const.
- crates/libtransmission/src/tests/open_files_test.rs:74-77,114-117,139-142,173-190,270-284,318-338 — repeated `let cached = unsafe{...}.get(...); EXPECT_*!(cached.is_some())`; a `cached(this, tor, file, write) -> bool` helper removes most of the unsafe blocks too.
- crates/libtransmission/src/tests/open_files_test.rs:86,154,156,211,247 — `debug_assert!(fd.is_some())` immediately before `fd.unwrap()`, which already panics; redundant.
- crates/libtransmission/src/tests/open_files_test.rs:376-379,396-398 — `sorted` is zero-initialised, overwritten, then sorted with `sort_unstable_by(|a, b| a.cmp(b))`; `let mut sorted = results; sorted.sort_unstable();` is equivalent.
- crates/libtransmission/src/tests/open_files_test.rs:402 — `filter(|e| **e == true)` can be `filter(|e| **e)`.

## COMPLEXITY
- none

## REWRITE?
no — a faithful transliteration of the gtest cases; only the fixture accessor, loop idioms and helper extraction need cleanup.
