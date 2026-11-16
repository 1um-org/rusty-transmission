# crates/libtransmission/src/tests/announce_list_test.rs
lines: 1230 | unsafe: 26

## BUG?
- crates/libtransmission/src/tests/announce_list_test.rs:781 — the scratch-file cleanup `libc::remove` runs only on the success path, so an aborting EXPECT! would leave the torrent behind (redundant if Sandbox removes its directory on drop).

## UNSAFE
- crates/libtransmission/src/tests/announce_list_test.rs:73,77,125,129,133,143,147,151 — removable-with-refactor (store parsed host/authority as offsets or owned slices in tr_announce_list instead of raw pointers into the announce string) — the test dereferences raw `*const` fields of `announce_parsed` to build `&str`s.
- crates/libtransmission/src/tests/announce_list_test.rs:277,281,285,328,332,336,340,344,348,394,398,431,435 — removable-with-refactor (change `tr_announce_list::set` from pointer-plus-count to a slice of URL/tier pairs) — `cstr_to_sv` exists only because `set()` takes `*const c_char` arrays.
- crates/libtransmission/src/tests/announce_list_test.rs:718,722,726 — removable-trivially (keep the URLs as byte-string literals and pass them to `add__2` directly) — `cstr_to_sv` on literals that are already known.
- crates/libtransmission/src/tests/announce_list_test.rs:750 — removable-trivially (`original_content.as_slice()` in place of `slice_from_raw_parts`, if `parse_benc` takes a slice) — the Vec is alive and not resized across the call.
- crates/libtransmission/src/tests/announce_list_test.rs:781 — removable-trivially (`std::fs::remove_file` with the result ignored) — raw libc call with a pointer cast.

## RUSTIFY
- crates/libtransmission/src/tests/announce_list_test.rs:255,297,374,411,685 — C-style `[*const c_char; N]` arrays built from `c"..."` literals and `.as_ptr()`; a `&[&str]` slice does the same job.
- crates/libtransmission/src/tests/announce_list_test.rs:266,311,385,422 — `announce_list.set(ptr, ptr, count)` is a safe fn taking raw pointers and a separate count; a slice would make the length checked.
- crates/libtransmission/src/tests/announce_list_test.rs:647 — `#[repr(C)] pub struct ScrapeTest` declared inside the test body; `repr(C)` and `pub` are unneeded and a tuple array `[(&[u8], &[u8]); 3]` would do.
- crates/libtransmission/src/tests/announce_list_test.rs:705,709,731,741,751,757 — errors reported through `Option<&mut tr_error>` out-params and bool returns; `Result` would replace them.
- crates/libtransmission/src/tests/announce_list_test.rs:707,711,733,735,737,743 — error sentinel checks (`operator_bool`, `code() != 0`, `error = tr_error::new()` reset); `Result` makes these direct `is_err()` checks.
- crates/libtransmission/src/tests/announce_list_test.rs:62,458,701,709,1140 — mangled `__2`/`__3` suffixes on `add`, `remove`, `new`, `tr_file_save` are C++-overload workarounds; use distinct names or generics.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/announce_list_test.rs:71-80,123-152 — the same `unsafe { &*... }` host/authority assertion block repeats 8 times; one helper taking the tracker replaces them.
- crates/libtransmission/src/tests/announce_list_test.rs:276-286,326-349,392-399,429-436 — the `cstr_to_sv(UrlsN)` then `EXPECT_EQ` pattern repeats 13 times; a `&str` array or helper removes it.
- crates/libtransmission/src/tests/announce_list_test.rs:817-832,852-868,896-911,943-958,986-1001 — the identical three-tier assertion block appears in five parse tests; one helper covers them.
- crates/libtransmission/src/tests/announce_list_test.rs:913-919,960-966,1003-1009 — the same expected three-tier string is repeated in three tests; hoist it to one constant.
- crates/libtransmission/src/tests/announce_list_test.rs:64,169,192 — `.clone()` copies a whole tracker only to read fields; borrow it instead.
- crates/libtransmission/src/tests/announce_list_test.rs:1121-1151,1154-1189,1192-1229 — the three addAnnounce* tests repeat the same parse/add/assert scaffold; a shared helper would shrink them.

## COMPLEXITY
- none

## REWRITE?
no — a mechanical port of about 40 tests; the fixes are local (slice-based `set()`, `Result` out-params, helpers), not a rewrite.
