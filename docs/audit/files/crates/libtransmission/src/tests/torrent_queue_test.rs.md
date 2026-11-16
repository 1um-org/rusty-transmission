# crates/libtransmission/src/tests/torrent_queue_test.rs
lines: 341 | unsafe: 3

## BUG?
- crates/libtransmission/src/tests/torrent_queue_test.rs:322 — `let _ = tr_file_read(...)` discards the read error, so a failed read only surfaces as a content mismatch at :325.
- crates/libtransmission/src/tests/torrent_queue_test.rs:175 — `owned.drain(1..3)` frees two torrents while the `torrents_` map (filled at :156, :228, :307) still holds raw pointers to them; a later mediator lookup for those ids would be a use-after-free (latent, not exercised here).
- crates/libtransmission/src/tests/torrent_queue_test.rs:54 — `(*self.test_)` dereferences the raw back-pointer that only `mediator_init` (:113-115) sets (default null at :122); a test that builds the queue without calling it would null-deref.

## UNSAFE
- crates/libtransmission/src/tests/torrent_queue_test.rs:54,64 — removable-with-refactor (mediator holds the filename data by value, or borrows the fixture map, so there is no back-pointer to `TorrentQueueTest`) — raw `test_` back-pointer.
- crates/libtransmission/src/tests/torrent_queue_test.rs:68 — removable-with-refactor (store each torrent's store filename in the map at insert time, or hold `&tr_torrent` instead of `*const`) — raw `*const tr_torrent` from the map.

## RUSTIFY
- crates/libtransmission/src/tests/torrent_queue_test.rs:80,81,108 — the mock mediator holds `*const TorrentQueueTest` and the fixture holds `*const tr_torrent` in `torrents_`; owned or borrowed Rust types would remove both raw pointers.
- crates/libtransmission/src/tests/torrent_queue_test.rs:113-115 — `mediator_init` exists only because the fixture moves after `__new()` (deviation note at :112); constructing the mediator in place removes the two-phase init.
- crates/libtransmission/src/tests/torrent_queue_test.rs:164,178,236,244,264,335 — `for i in 0..owned.len()` with `owned[i]` indexing; `for (i, t) in owned.iter().enumerate()` is idiomatic.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/torrent_queue_test.rs:141,213,292 — the 20-line fixture-load loop (path, parse, push, init_id, map insert, queue add) is copied verbatim in three tests; extract one helper.
- crates/libtransmission/src/tests/torrent_queue_test.rs:143,215,294 — `tr_pathbuf::new__2((LIBTRANSMISSION_TEST_ASSETS_DIR.as_bytes(), &b'/', name))` is repeated three times.
- crates/libtransmission/src/tests/torrent_queue_test.rs:164,178,236,264 — the `EXPECT_EQ!(i, queue.get_pos(owned[i].id()))` check loop is repeated four times.
- crates/libtransmission/src/tests/torrent_queue_test.rs:97 — `TorFilenames` duplicates the same four filenames as crates/libtransmission/src/tests/torrent_test.rs:37; share one constant.
- crates/libtransmission/src/tests/torrent_queue_test.rs:80 — TEST-ONLY: `TorrentQueueTest__MockMediator` has no production caller.
- crates/libtransmission/src/tests/torrent_queue_test.rs:106 — TEST-ONLY: `TorrentQueueTest` fixture struct has no production caller.
- crates/libtransmission/src/tests/torrent_queue_test.rs:113 — TEST-ONLY: `mediator_init` is a test-only helper.

## COMPLEXITY
- none

## REWRITE?
yes — the raw back-pointer mediator, the two-phase `mediator_init`, and the raw-pointer map are the source of all three unsafe blocks and the init-order hazard; owning the torrents inside the fixture removes them.
