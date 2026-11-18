# UNS-13c (D-3231): records

Fix and tests are in commit 300787ea (fixer note: docs/audit/batches/C26/UNS-13c-fixer-note.md).

## What changed
- cache.rs: registry passed per call (`&tr_torrents`); new `write_block_in` and `read_block_slice`; no pointer on the new paths (cache.005); stored `torrents_` kept only for the raw entry points (cache.004).
- session.rs: cache call sites pass the registry.
- inout.rs `recalculate_hash`: calls `read_block_slice` (inout.005).
- watchdir.rs: local copy of the pending entry (watchdir.003); trait method `set_retry_duration` (watchdir.006).
- watchdir_inotify.rs: errno text via `errno_message` (io::Error), not tr_strerror; `inotify_event` literal instead of `zeroed()`.
- Tests off raw pointers: cache_test, cache_session_thread_test, move_test, open_files_test, rename_test, file_test, watchdir_test.

## Records
- DEVIATIONS.md: text updated for cache.004, cache.005, inout.005, inout.011, watchdir.003, watchdir.006, watchdir_test.002, watchdir_inotify.001, .002, .003, .004, .006. No new row, no withdrawn row. watchdir_test.002 stays active: its anchors (watchdir_test.rs:160, :477) remain and now mark the trait call.
- DECISIONS.md: D-3231.
- LEDGER.csv: notes on the cache.cc, inout.cc, watchdir.cc and watchdir-inotify.cc rows.

## Tests
- Lib filters `cache watchdir open_files rename move file copy remove`: before 126 passed, 0 failed, 2 ignored (ci-logs/gr-C26-UNS-13c-before.log); after 126 passed, 0 failed, 2 ignored (ci-logs/gr-C26-UNS-13c-after.log).
- clippy -p libtransmission --all-targets -D warnings clean (per fixer note).

## Unsafe
- cache.rs 11 to 9; inout.rs 5 to 3; watchdir.rs 1 to 0; watchdir_inotify.rs 21 to 15; session.rs 328 to 328.
- TOTAL 3617 to 3559 (from the C26-CACHE base, including BUG-38c).

## Deferred
- peer_msgs.rs:4003 (write_block), :4536 (raw read_block), webseed.rs:1011 (write_block): forbidden files. The raw entry points and the stored torrents_ pointer (2 unsafe in cache.rs) stay until those callers use write_block_in / read_block_slice.
- tests/test_fixtures.rs (BUG-31): safe fixture accessors not added; move_test (18), watchdir_test (8), rest of rename_test (24), file_test FFI helpers and copy/remove tests keep their unsafe.
- watchdir_inotify.rs bufferevent/inotify FFI (15 unsafe) stay until the net/event units.
