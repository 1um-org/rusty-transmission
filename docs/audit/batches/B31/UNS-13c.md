# UNS-13c rest (D-3721): records

Fix and tests are in commit de1d2494 (fixer note: docs/audit/batches/B31/UNS-13c-fixer-note.md).

## What changed
- cache.rs: raw write_block and read_block removed; stored torrents_ pointer dropped; write_block_in and read_block_slice take the registry per call.
- peer_msgs.rs, webseed.rs: callers use write_block_in / read_block_slice.
- tests: safe fixture accessors in test_fixtures.rs; move, rename, remove, watchdir tests use them.

## Records
- DECISIONS.md: D-3721.
- DEVIATIONS.md: cache.004 and cache.005 text updated in place (no new row).
- UPSTREAM_BUGS.md: no. LEDGER.csv: no note required.
- DEFERRED: Cache::new `_torrents` parameter removal needs session.rs:8265 (track C).

## Tests
- Compile_fail doctests on write_block_in: before ci-logs/gr-B31-UNS-13c-before.log (raw names still compile, 2 FAILED); after ci-logs/gr-B31-UNS-13c-after.log (3 ok).

## Unsafe
- cache.rs 9 to 4; test_fixtures.rs 44 to 52 (accepted test-only growth); move_test 18 to 12; rename_test 24 to 7; watchdir_test 8 to 4; remove_test 2 to 0.
