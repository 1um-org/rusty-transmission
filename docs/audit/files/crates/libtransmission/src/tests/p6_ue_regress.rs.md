# crates/libtransmission/src/tests/p6_ue_regress.rs
lines: 89 | unsafe: 2

## BUG?
- crates/libtransmission/src/tests/p6_ue_regress.rs:59-62 — the case-sensitivity guard returns early before the cleanup at line 70, so `scratch_dir("case")` leaks its directory; on a default case-insensitive volume (macOS APFS) the test returns here and passes without exercising UB-makemeta-002.

## UNSAFE
- crates/libtransmission/src/tests/p6_ue_regress.rs:20 — removable-with-refactor (have `tr_urlParseTracker` return the sitename as a borrowed slice instead of a raw pointer field) — the raw `sitename` pointer is dereferenced only to copy the bytes out.
- crates/libtransmission/src/tests/p6_ue_regress.rs:43 — removable-with-refactor (drop the raw-pointer round trip through `shim::AssertSend` at lines 38 and 41 and move the already-`&'static mut` builder into the thread, or make `tr_metainfo_builder` `Send`) — the cast and deref exist only to bypass `Send`; the `AssertSend` shim itself is an unchecked `Send` bypass defined outside this file.

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none

## REWRITE?
no — short regression tests pinning specific UB fixes; the real issues are the early-return cleanup and the two raw-pointer hops.
