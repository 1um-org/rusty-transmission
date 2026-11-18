# BUG-38c (D-3230) fixer note: inout public API over slices

## What changed
- inout.rs: `tr_ioRead(tor, loc, setme: &mut [u8])` and `tr_ioWrite(tor, loc, writeme: &[u8])`; the length is the slice length. The two `from_raw_parts` blocks are gone.
- cache.rs: `write_contiguous` keeps `out` as `&[u8]` (no raw pointer); `write_block` bypass passes the block buffer; `read_block` (raw, kept for peer_msgs.rs) builds one slice from `setme`/`len` for `tr_ioRead`.
- tests/cache_test.rs, inout.rs test module: adapted to the slice signature (same assertions). tests/cache_session_thread_test.rs only mentions tr_ioWrite in comments (no change needed).
- New GR tests/bug38c_regress.rs (+ one line in tests/mod.rs).

## Tests
- GR `bug38c_regress::Bug38cTest_io_read_write_are_bounded_by_the_slice`: type-level, does not compile on the parent (E0061, `tr_ioRead` takes `len, *mut u8`): ci-logs/gr-C26-BUG-38c-before.log. After: 1 passed, ci-logs/gr-C26-BUG-38c-after.log.
- Module tests `cache inout p6_uc bug38`: 28 passed, 0 failed (ci-logs/C26-BUG-38c-libtests.log).

## Unsafe (scripts/count-unsafe.sh)
- inout.rs 5 -> 3; cache.rs 11 -> 12 (one from_raw_parts_mut in the raw read_block kept for peer_msgs.rs, removed by UNS-13c/deferred); TOTAL 3617 -> 3617.

## Deferred
- torrent.rs / peer_*.rs have no tr_ioRead/tr_ioWrite callers. Cache::read_block raw caller peer_msgs.rs:4536 (BUG-31 file) keeps the old raw API.

## Suggested rows
- None needed: no deviation text changed (type-level API change; behaviour identical).
