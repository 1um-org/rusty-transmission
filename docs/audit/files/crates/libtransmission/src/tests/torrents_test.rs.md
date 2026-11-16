# crates/libtransmission/src/tests/torrents_test.rs
lines: 567 | unsafe: 17

## BUG?
- none

## UNSAFE
- crates/libtransmission/src/tests/torrents_test.rs:325 — FFI-required — walks the C-style `tr_log_message` linked list returned by `tr_logGetQueue()` via its raw `next` pointer.
- crates/libtransmission/src/tests/torrents_test.rs:369,382,386,440,443,503,519,525,534,541,546 — removable-with-refactor (have `tr_torrents` or a test helper hand out `&tr_torrent` / take the id from the owning `Box`, so `init_id`, `info_hash`, `magnet` and `id` need no raw deref) — each block dereferences a `*mut tr_torrent` that the test owns in `owned`; the SAFETY comments only restate that ownership.

## RUSTIFY
- crates/libtransmission/src/tests/torrents_test.rs:319-326 — manual `while walk != null_mut()` pointer chase to count queue nodes; a single helper iterator over the list would make the count self-evident.
- crates/libtransmission/src/tests/torrents_test.rs:514-528 — manual `for i in 0..4` index loop over `torrents_v` and `TimeRemoved`; `zip` over both slices removes the index arithmetic.
- crates/libtransmission/src/tests/torrents_test.rs:531-546 — `let mut remove = Vec::new()` followed by repeated reassignment; a `let remove = vec![...]` per assertion is the idiomatic form.
- crates/libtransmission/src/tests/torrents_test.rs:345,354,499 — C++ `unique_ptr` owner plus raw observer pointer (`as_mut()` coerced to `*mut`); holding indices into `owned` would avoid raw pointers in the test body.
- crates/libtransmission/src/tests/torrents_test.rs:427,490 — `tr_pathbuf::new__2((…, &b'/', name))` is a C++ overload mangled to a `__2` suffix; a plain join or a single `new` taking `AsRef<[u8]>` parts reads better.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/torrents_test.rs:60-311 — about 50 identical `expected_log_size += 1;` lines, each after one call; a helper or a macro wrapping each call would remove the repetition.
- crates/libtransmission/src/tests/torrents_test.rs:405-408,469-472 — the same 4-entry `Filenames` array is duplicated in `rangedLoop` and `removedSince`, and the path construction at 426-427 and 489-490 is identical; hoist both to module level.
- crates/libtransmission/src/tests/torrents_test.rs:423-447,486-506 — the parse, `owned.push`, `init_id` setup loop is duplicated in `rangedLoop` and `removedSince` (and partly in `simpleTests` at 347-367); one helper covers all three.
- crates/libtransmission/src/tests/torrents_test.rs:349,391 — `tm.parse_torrent_file(TorrentFile...)` is repeated verbatim; the second parse could reuse one helper call.
- crates/libtransmission/src/tests/torrents_test.rs:41,553 — `TorrentsTest` and `TorrentsPieceSpanTest` are one-line type aliases of fixtures, adding indirection without changing anything.

## COMPLEXITY
- none

## REWRITE?
no — a mechanical test port; the real cleanups are a raw-deref helper, a shared setup helper and collapsing the repeated log-count lines, none of which needs a rewrite.
