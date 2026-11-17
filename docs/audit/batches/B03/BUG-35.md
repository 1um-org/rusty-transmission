# BUG-35: block cache correctness (DISKIO-B1, DISKIO-B2)

Status: fixed in audit (D-1209). Branch B03-BUG-35.

## What changed

- `crates/libtransmission/src/cache.rs` `read_block` (DISKIO-B1, DEV cache.006): a cache hit is served from `buf[block_offset..block_offset+len]` only when the whole request lies inside that cached block. Otherwise the cached blocks overlapping `[byte, byte+len)` are flushed (`flush_span` over the key range) before `tr_ioRead`.
- `cache.rs` `write_contiguous` (DISKIO-B2, DEV cache.007): a span whose torrent left the registry logs and returns 0 instead of EINVAL. The caller drops the span, so later trims no longer fail for other torrents.
- `cache.rs` new `Cache::discard_torrent` (DISKIO-B2, DEV cache.008): drops one torrent's cached blocks.
- `session.rs` `close_torrent_files` (DISKIO-B2, DEV session.459): a failed close-flush is logged and the torrent's blocks are discarded instead of dropping the result with `let _`.
- `crates/libtransmission/src/tests/cache_test.rs` (new) and one line in `tests/mod.rs`: four regression tests.
- `peer_msgs.rs:4408-4412` (the caller named in the unit) is unchanged: the fix is inside `read_block`.

## Trim errors reach the owner (DISKIO-B2, DEV cache.009)

- `cache.rs` `write_block` calls new `cache_trim_for(Some(tor_id))`; `flush_biggest(caller)` reads the span owner before the write. On error for a span owned by a different torrent it logs, calls `discard_torrent(owner)` (the failed `tr_ioWrite` already set the owner's local error and stopped it) and returns 0. An error for the writer's own torrent is returned as before. `set_limit` keeps `cache_trim()` (no caller, returns the error).

## Tests

- `SessionTest.cacheReadUnalignedWithinBlock`: read 1000 bytes at byte 100 of a cached block; expects bytes 100..1100.
- `SessionTest.cacheReadSpanningBlocks`: read 1000 bytes across the block 0/1 boundary; expects the concatenated bytes.
- `SessionTest.cacheTrimSurvivesMissingTorrent`: two blocks of an unregistered torrent id fill a 2-block cache; the next write for a live torrent must return 0 and its data must reach disk.
- `SessionTest.cacheTrimErrorGoesToOwningTorrent`: a torrent's path is broken (regular file in place of its directory), two of its blocks are cached, then a write for another torrent id trims the span; that write must return 0 (before: 20).

## Evidence

- Before (unmodified cache.rs and session.rs, new tests present): `ci-logs/gr-B03-BUG-35-before.log`. All three tests FAILED: spanning and unaligned read return wrong bytes (cache_test.rs:49 and :29); the missing-torrent test gets `22` (EINVAL) where `0` is expected (cache_test.rs:68).
- After: `ci-logs/gr-B03-BUG-35-after.log`: the three tests `... ok`; `cache` filter 10 passed, 0 failed.
- Module and gate results: `ci-logs/gr-B03-BUG-35-mods.log` (session_test, clippy -D warnings, fmt --check).
- devcheck on the worktree: `findings 0`.

Note: the logs gr-B03-BUG-35-before/after.log were re-created for the trim-owner test (before: cache_test.rs:101 left 0 right 20; after: cacheTrim* 2 ok, `cache` filter 11 passed, session_test 13 passed, clippy -D warnings and fmt --check rc 0: clippy-B03-BUG-35b.log, fmt-B03-BUG-35b.log); the earlier three-test evidence is in the commit history of this doc.

## Record rows

- DEV: cache.006, cache.007, cache.008, cache.009, session.459 (category p6-fix).
- UPSTREAM_BUGS.md `## Fixed in audit`: UB-cache-BUG-35 and UB-cache-BUG-35b.
- DECISIONS.md: D-1209.
