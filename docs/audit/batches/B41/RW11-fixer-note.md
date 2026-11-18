# RW-11 fixer note (cell B41, branch B41-RW11, base port 0629ecfd)

## What changed
- `crates/libtransmission/src/cache.rs` rewritten: `Cache { blocks: BTreeMap<(TorId, Block), Vec<u8>>, max_blocks, stats: CacheStats }`; spans found by walking a key `range`; methods `write`, `read`, `flush_torrent_in`, `flush_file_in`, `set_limit_in` return `Result<(), i32>` (errno). `Cache__CacheBlock`, `Cache__Blocks`, `Cache__CIter`, `Cache__Key`, `Cache__CompareCacheBlockByKey` removed (no users outside cache.rs). New `CacheStats`, `Cache::stats/len/is_empty`.
- Callers compile UNCHANGED: thin i32 adapters keep `write_block_in`, `read_block_slice`, `flush_file`, `flush_torrent`, `set_limit`, `discard_torrent`, `Cache::new(_torrents, ..)` (unused param stays), `Cache__BlockData`, `Cache__Memory`.
- Marker is now `//@ rewritten-from:` (cache.h and cache.cc), `//|` lines dropped. **last-1to1 = 0629ecfd.**
- Behaviour kept: write ordering (longest span first, first of equals), single write per span, `disk_writes` stats, write-through at limit 0 (no disk_writes count, as before), orphan span dropped with log and Ok (BUG-35, cache.007), failed flush keeps blocks, cache.008/009 semantics.
- `tests/cache_test.rs`: new test `SessionTest_cacheRewriteMatchesOldImplementation` plus test-only `mod oracle` = verbatim copy of the 0629ecfd implementation (`OldCache`, `new` drops the unused registry arg). Same 600-step scripted sequence (writes in runs, orphan writes, reads, flush_file/torrent, limit changes incl. 0) through both; asserts equal result codes and read data per step, equal files on disk, equal stats (disk_writes, disk_write_bytes, cache_writes, cache_write_bytes). Existing tests unchanged (no call shape changed).

## Evidence
- ci-logs/ut-B41-RW11-before.log / -after.log: `cargo test -p libtransmission --lib cache` 19 -> 20 passed; `--lib inout` 1 -> 1; `--doc cache` 3 -> 3. cache_test 4->5 tests, cache_session_thread_test 1->1.
- cargo check --workspace --all-targets, clippy -D warnings, fmt --check: all rc 0.
- unsafe (`grep -c unsafe cache.rs`): before 4, after 1 (one `unsafe` block in `torrent_of`, deref of the registry's raw pointer; the registry `tr_torrents::get` is track C's).

## Behaviour changes needing DEV rows
none. Anchors cache.001-009 are kept at the corresponding new lines; DEV rows' line numbers are stale (paperwork worker to update).

## DEFERRED
- session.rs: `Cache::new` unused torrents param (cache.004), unchanged.
- session.rs/inout.rs/peer_msgs.rs/webseed.rs/move_test.rs could call the Result API (`write`, `read`, `flush_*_in`) instead of the i32 adapters.
- `torrents.rs`: a safe `get -> Option<&mut tr_torrent>` would remove the last unsafe.
