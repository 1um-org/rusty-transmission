# crates/libtransmission/src/cache.rs
lines: 648 | unsafe: 12

## BUG?
- crates/libtransmission/src/cache.rs:520-523 — read_block passes `len` as the copy count into the unsafe shim::copy_n without checking `len <= buf.len()`, so an oversized caller read goes past the cached block (upstream cache.cc:521 has the same unchecked std::copy_n).
- crates/libtransmission/src/cache.rs:454,478 — write_block takes `Option<Box<...>>` (line 435) and stores it unchecked (line 473), then unwraps at 478 (and 454 in the bypass path), so a `None` panics; upstream dereferences the unique_ptr unconditionally too (cache.cc:477).
- crates/libtransmission/src/cache.rs:593 — `tor_id + 1` is i32 (transmission.rs:61) and overflows at i32::MAX; in release the wrapped `hi` is below `lo`, so the drain at line 560 panics (upstream cache.cc:591 has the same `tor_id + 1`).
- crates/libtransmission/src/cache.rs:546-560 — when write_contiguous fails at 548, spans already written in the loop are not drained (erase happens only at 560), so they are written again on a later flush; duplicate writes, not data loss (same flow as cache.cc:546-559).
- crates/libtransmission/src/cache.rs:425-426 — `new` stores `torrents as *mut tr_torrents` with no lifetime and takes `&mut` where upstream takes `const&` (cache.cc:419); the only caller (session.rs:8122) passes a session field, so a moved session leaves the pointer dangling for the derefs at lines 370 and 447.

## UNSAFE
- crates/libtransmission/src/cache.rs:352,357 — removable-with-refactor (copy each block into the joined Vec with `extend_from_slice` and drop the raw walk pointer and end-pointer assert) — raw pointer copy into a Vec that is already sized, so safe slice copies suffice.
- crates/libtransmission/src/cache.rs:370,381,387,447,451,453 — removable-with-refactor (hold a borrowed torrent registry, or pass `&tr_torrent` in, instead of dereferencing the `*mut` stored at line 180) — no FFI boundary in this file, and the raw deref is only needed because of the stored back-pointer.
- crates/libtransmission/src/cache.rs:516,520,523 — removable-with-refactor (make get_block take `&self`, since it only reads blocks_, then make read_block take `&self` and `&mut [u8]` instead of `*mut Cache` and `*mut u8`; inout.rs:441 must change with it) — the raw self pointer exists only to work around `&mut self` on a read-only lookup.

## RUSTIFY
- crates/libtransmission/src/cache.rs:318 — every fallible method (write_contiguous, write_block, set_limit, read_block, flush_*, cache_trim) returns i32 errno codes with `if err != 0 { return err; }` and `libc::EINVAL` sentinels (lines 375, 448); these should return Result and use `?`.
- crates/libtransmission/src/cache.rs:180 — `torrents_: *mut tr_torrents` is a C++ `const&` back-reference; a `&'a tr_torrents` lifetime or a parameter passed per call removes the raw pointer.
- crates/libtransmission/src/cache.rs:183-186 — Cell counters exist only because write_contiguous is `&self` (line 318, mirroring C++ `const`); flush_span already holds `&mut self`, so making write_contiguous `&mut self` lets plain usize fields replace the Cells.
- crates/libtransmission/src/cache.rs:155,163,170-173 — the C++ comparator functor is emulated by a unit struct, a `pub const`, and `operator_call`/`operator_call__2` names; a plain fn or closure passed to partition_point is enough.
- crates/libtransmission/src/cache.rs:258-269 — manual index while-loop emulating std::adjacent_find; `blocks[begin..end].windows(2).position(...)` expresses it directly.
- crates/libtransmission/src/cache.rs:326-354 — manual index loop with a raw walk pointer emulating std::accumulate and std::copy_n; `iter().map(|b| b.buf.len()).sum()` and `extend_from_slice` replace it (the fold at 338 also uses wrapping_add for a sum).
- crates/libtransmission/src/cache.rs:279-301 — find_biggest_span takes `&usize` begin/end, returns an index tuple, and computes lengths as isize from usize casts (285, 295); a usize range and `len()` avoid the signed casts.
- crates/libtransmission/src/cache.rs:466-468 — inserts a placeholder block (`key: (0, 0), buf: None`) and then sets key and buf in two steps; inserting the full block once is equivalent.

## DRY / YAGNI / KISS
- crates/libtransmission/src/cache.rs:613-623 — flush_biggest repeats flush_span's write-then-drain body (546-560); it can call `self.flush_span(&begin, &end)`.
- crates/libtransmission/src/cache.rs:461,498-499,579-580,592-593 — the same partition_point-with-comparator pattern is repeated seven times, and get_block (487-508) hand-rolls equal_range with two calls; one helper for lower_bound and upper_bound covers all of them.
- crates/libtransmission/src/cache.rs:88,435 — `Option<Box<Cache__BlockData>>` boxes a `Vec<u8>` that is already heap-allocated, which is needless indirection; `Option<Vec<u8>>` is enough.
- crates/libtransmission/src/cache.rs:49-53,75,92-94 — `Cache__`-prefixed aliases (BlockData, Memory, Key, Blocks, CIter = usize) add names without adding meaning, and CIter as a bare usize is an index standing in for an iterator.
- crates/libtransmission/src/cache.rs:1 — no TEST-ONLY items: every function has a production caller (session.rs:7035, 7821, 7840, 8122; webseed.rs:1012; inout.rs:441).

## COMPLEXITY
- crates/libtransmission/src/cache.rs:318 — write_contiguous: about 5 branches (if >1, while, TR_ASSERT, null check, error check), nesting depth 3.
- crates/libtransmission/src/cache.rs:435 — write_block: about 4 branches (bypass if, ternary, found-or-insert if), nesting depth 2.

## REWRITE?
yes — the module is a line-by-line port built around a raw back-pointer, i32 error codes and index-as-iterator emulation; rebuilding it on a borrowed registry, Result and slice ranges removes all 12 unsafe occurrences and most shims while keeping the same flush and trim behavior.
