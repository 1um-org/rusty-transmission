# UNS-13c (D-3231) fixer note: cache, watchdir, disk tests

## What changed
- cache.rs: no stored pointer in the new API. `write_contiguous`, `flush_span`, `flush_biggest`, `cache_trim(_for)`, `set_limit`, `flush_file`, `flush_torrent` take `&tr_torrents`; new `write_block_in(&mut self, &tr_torrents, ..)` and `read_block_slice(&mut self, &tr_torrents, tor, loc, &mut [u8])` (anchor cache.005). Block joins use `extend_from_slice` (no `copy_n`/pointer walk); cached reads use `copy_from_slice`.
- session.rs (cache call sites only): `set_limit`, `flush_torrent`, `flush_file` pass `&self.torrents_` / `&(*session).torrents_`.
- inout.rs `recalculate_hash`: calls `read_block_slice` on the boxed cache with the registry field (no raw Cache pointer).
- watchdir.rs: `info` is a local copy of the Copy `Pending` (written back before the retry timer restart); the raw `*mut` is gone. New default trait method `Watchdir::set_retry_duration` (anchor watchdir.006).
- watchdir_inotify.rs: `tr_strerror` calls replaced by `errno_message` (std `io::Error`, " (os error N)" cut so the text is identical); `inotify_event` struct literal instead of `zeroed()`.
- Tests: cache_test/cache_session_thread_test/move_test use `write_block_in`, `read_block_slice`, `set_limit`/`flush_torrent` with the registry; open_files_test `sess()` and rename_test `torr()/torr_mut()` accessors (one unsafe each); file_test `fs::set_permissions` (PermissionsExt), `fs::metadata` for permissions, `os::unix::fs::symlink`, `fs::hard_link`; watchdir_test uses `set_retry_duration` and `base_watchdir_of` is gone (the layout cast was already removed by BUG-38).
- cargo fmt also reformatted tests/bug38c_regress.rs (import order, from commit "BUG-38c").

## Tests (same assertions)
- `cache watchdir open_files rename move file copy remove` lib filters: before 126 passed / 0 failed / 2 ignored (ci-logs/gr-C26-UNS-13c-before.log), after 126 passed / 0 failed / 2 ignored (ci-logs/gr-C26-UNS-13c-after.log).
- clippy -p libtransmission --all-targets -D warnings: clean; line-check on every changed file with `//@ upstream:` OK; devcheck 0 findings.

## Unsafe (scripts/count-unsafe.sh), start of C26-CACHE -> now
- cache.rs 11 -> 9; inout.rs 5 -> 3; watchdir.rs 1 -> 0; watchdir_inotify.rs 21 -> 15; session.rs 328 -> 328.
- tests: open_files_test 30 -> 1; rename_test 41 -> 24; file_test 14 -> 11; cache_session_thread_test 6 -> 7 (registry reference); move_test 18, watchdir_test 8, cache_test 6 unchanged; bug38c_regress 0 -> 1 (new).
- TOTAL 3617 -> 3559.

## DEFERRED
- peer_msgs.rs:4003 (`write_block`) and :4536 (raw `Cache::read_block`), webseed.rs:1011 (`write_block`) are forbidden files: the raw entry points `write_block` / `read_block` and the stored `torrents_` pointer stay (2 unsafe in cache.rs) until those callers pass `&session.torrents_` to `write_block_in` / `read_block_slice`; then drop them and the `Cache::new(&mut tr_torrents)` field.
- tests/test_fixtures.rs (BUG-31): safe fixture accessors (`SessionTest::session()`, torrent accessors) not added; rename_test/open_files_test use test-local one-place accessors instead. move_test (18), watchdir_test (8), rest of rename_test (24), file_test path/FFI helpers, copy_test, remove_test still hold the raw-pointer and C-string unsafe that need those accessors or `&CStr` signatures.
- watchdir_inotify.rs: bufferevent/inotify FFI calls (15) stay; the libevent callbacks need the wrapper work of the later net/event units.

## Suggested record rows (paperwork)
- DEV cache.005: text now says `read_block_slice(&mut self, &tr_torrents, tor, loc, &mut [u8])` and `write_block_in`; the raw `read_block`/`write_block` remain for peer_msgs/webseed.
- DEV cache.004: the stored `torrents_` is kept only for the raw entry points.
- DEV watchdir.003 (local copy, no raw `*mut`), watchdir.006 (trait gains `set_retry_duration`), watchdir_inotify.001/.002/.004/.006 (errno text through `io::Error`), watchdir_test.002 (helper removed, trait method used), file_test (std symlink/hard_link/permissions).
