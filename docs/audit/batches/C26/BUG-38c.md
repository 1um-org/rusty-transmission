# BUG-38c (D-3230): records

Fix and tests are in commit b94bc2b6 (fixer note: docs/audit/batches/C26/BUG-38c-fixer-note.md).

## What changed
- inout.rs: `tr_ioRead(tor, loc, setme: &mut [u8])`, `tr_ioWrite(tor, loc, writeme: &[u8])`; length is the slice length; the raw `from_raw_parts` blocks are gone.
- cache.rs: `write_contiguous` takes `&[u8]`; `read_block` (raw, kept for peer_msgs.rs) builds one slice for tr_ioRead.

## Records
- DEVIATIONS.md: inout.011 text updated (public tr_ioRead/tr_ioWrite now take slices). No new row.
- DECISIONS.md: D-3230.
- LEDGER.csv: note on the inout.cc row.

## Tests
- GR `bug38c_regress::Bug38cTest_io_read_write_are_bounded_by_the_slice`: fails to compile before (E0061), passes after. Logs: ci-logs/gr-C26-BUG-38c-before.log, ci-logs/gr-C26-BUG-38c-after.log.
- Module tests `cache inout p6_uc bug38`: 28 passed, 0 failed (ci-logs/C26-BUG-38c-libtests.log).

## Unsafe
- inout.rs 5 to 3; cache.rs 11 to 12 (raw read_block slice, removed by UNS-13c or deferred); TOTAL 3617 to 3617.

## Deferred
- Cache::read_block raw caller peer_msgs.rs:4536 (BUG-31 file) keeps the old raw API.
