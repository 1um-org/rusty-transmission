# crates/libtransmission/src/tests/torrent_test.rs
lines: 277 | unsafe: 18

## BUG?
- crates/libtransmission/src/tests/torrent_test.rs:60 — `torrentInitFromFile` results are stored without a null check (same at :108, :197, :245), unlike :147; the derefs at :70, :118, :207, :255 are UB if the call returned null.
- crates/libtransmission/src/tests/torrent_test.rs:88 — expected positions are declared `[i32; 4]` (:50, :98, :187, :235) and cast `as usize` before comparing to unsigned queue positions (also :136, :225, :273); harmless with the current non-negative values, but a mistyped negative would compare as usize::MAX instead of failing on a type error.

## UNSAFE
- crates/libtransmission/src/tests/torrent_test.rs:70,87,118,135,207,224,255,272 — removable-with-refactor (`torrentInitFromFile` returns a borrowed torrent wrapper with a safe `queue_position()`) — raw `*mut tr_torrent` dereferenced for each read.
- crates/libtransmission/src/tests/torrent_test.rs:74,122,211,259 — removable-with-refactor (same wrapper with a safe `id()`) — raw dereference to read the id.
- crates/libtransmission/src/tests/torrent_test.rs:152,156,163,167,174,178 — removable-with-refactor (same wrapper exposing safe `bandwidth().are_parent_limits_honored`) — raw dereference repeated six times with identical SAFETY comments.

## RUSTIFY
- crates/libtransmission/src/tests/torrent_test.rs:54,60,102,108,191,197,239,245 — `std::transform` is emulated by filling a null-initialised raw-pointer array in an index loop; `TorFilenames.map(|f| this.torrentInitFromFile(f))` builds it directly.
- crates/libtransmission/src/tests/torrent_test.rs:67,84,115,132,204,221,252,269 — C++ for loops are translated to `{ let mut i ...; while i < ...; i = i.wrapping_add(1) }`; `for (i, &t) in torrents.iter().enumerate()` removes the manual counter, and `wrapping_add` on a bounded index is unnecessary (also :75, :123, :212, :260).
- crates/libtransmission/src/tests/torrent_test.rs:80,128,217,265 — the queue-move FFI calls take a raw pointer and a separate length; a slice-taking safe wrapper would remove the paired raw arguments.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/torrent_test.rs:67-77,84-90,115-125,132-138,204-214,221-227,252-262,269-275 — eight near-identical pre/post queue-position check loops across four tests; one helper `assert_queue_positions(&torrents, &expected)` would replace them.
- crates/libtransmission/src/tests/torrent_test.rs:60,108,197,245 — the identical create-four-torrents setup is repeated four times.
- crates/libtransmission/src/tests/torrent_test.rs:51,99,188,236 — `let ctor = tr_ctor::new(this.session_);` is never read in any of the four tests (YAGNI); confirm `tr_ctor` has no Drop side effect before removing it.
- crates/libtransmission/src/tests/torrent_test.rs:152,156,163,167,174,178 — three up/down honored-limit pairs are repeated in one test; a `honored(tor, dir)` helper would remove the duplication.
- crates/libtransmission/src/tests/torrent_test.rs:37 — TEST-ONLY: `TorFilenames` has no production caller (duplicated in crates/libtransmission/src/tests/torrent_queue_test.rs:97).
- crates/libtransmission/src/tests/torrent_test.rs:25 — TEST-ONLY: `pub type TorrentTest = SessionTest;` has no production caller.

## COMPLEXITY
- none

## REWRITE?
yes — 18 raw-pointer dereferences and four copy-pasted check loops collapse once torrents are handed out as a safe borrowed wrapper, with behavior unchanged.
