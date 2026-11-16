# crates/libtransmission/src/transmission.rs [lines 1298-2613]
lines: 1316 | unsafe: 0

## BUG?
- crates/libtransmission/src/transmission.rs:1577,1580,1583,1602 — callback typedefs are `Option<fn(...)>` with Rust ABI, not `extern "C"`, while the C++ originals (`tr_torrent_completeness_func` etc.) are C function pointers; a C caller passing an `extern "C"` callback through `tr_sessionSetCompletenessCallback` / `tr_sessionSetRatioLimitHitCallback` would be an ABI mismatch.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/transmission.rs:1398,1434,1559,1831,2220,2251,2294 — integer-as-enum newtypes `struct tr_x(pub u8)` with separate `pub const` values; FFI-required to keep C enum layout, but a `#[repr(u8)]` enum plus a C-facing alias would give exhaustive matching where Rust-side code needs it.
- crates/libtransmission/src/transmission.rs:2269-2273 — `tr_eta` uses sentinel values -1 (`TR_ETA_NOT_AVAIL`) and -2 (`TR_ETA_UNKNOWN`) in an i64 newtype instead of a Rust-side `Option`/enum.
- crates/libtransmission/src/transmission.rs:2507,2537 — `tr_stat.errorString` is a nullable `*const c_char` paired with a separate `error` code (`tr_stat_errtype`); the pairing is only documented in comments, not encoded in the type.
- crates/libtransmission/src/transmission.rs:1749,1918-1919,2027,2060,2122-2126 — raw `*const c_char` string fields that rely on `""`/null sentinels and comment-documented lifetimes instead of borrowed `&CStr` or `Option` on the Rust side.
- crates/libtransmission/src/transmission.rs:1747-1748,1920-1923 — fixed-size `[u8; N]` buffers (`addr`, `host_and_port`, `sitename`, `lastAnnounceResult`, `lastScrapeResult`) as hand-rolled C-string storage; needed for the C layout but copied by value on every `tr_tracker_view` copy.

## DRY / YAGNI / KISS
- crates/libtransmission/src/transmission.rs:1396-1401,1432-1437 — `tr_ratiolimit` and `tr_idlelimit` are identical newtype-plus-three-consts blocks; the same pattern repeats at 1557-1562, 1829-1835, 2218-2227, 2249-2259, 2292-2299, so a single macro would replace seven copies.
- crates/libtransmission/src/transmission.rs:1763-1798,1947-1983,2064-2075,2134-2153,2547-2594 — each struct has a `new()` holding all field initializers plus an `impl Default` that only delegates to `new()`; one of the two is redundant.
- crates/libtransmission/src/transmission.rs:2026-2035 — `tr_file_view` has no `new()`/`Default` impl, unlike sibling view structs `tr_tracker_view`, `tr_webseed_view`, and `tr_torrent_view`, even though its C++ original gives every field a default initializer.
- crates/libtransmission/src/transmission.rs:2609-2613 — `tr_isDirection` uses an explicit `return` inside braces where the bare expression `d == TR_UP || d == TR_DOWN` is enough.

## COMPLEXITY
- none

## REWRITE?
no — this range is almost entirely a C-ABI mirror of the public header (`#[repr(C)]` structs, `u8`/`i64` newtype enums, re-exports); the worthwhile changes are small DRY and consistency fixes, and layout-changing rewrites would break FFI.
