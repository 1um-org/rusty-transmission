# BUG-38 (B31-PM) fixer note: peer_msgs.rs callers move to the slice API

## Changed
- peer_msgs.rs: `add_param` for `&[u8]` and `Vec<u8>` use `add_slice` (was `add(ptr, len)`); Bitfield payload read via `as_slice()` (was `data()`); both Piece paths use `to_slice` into a `&mut [u8]` sub-slice (was `to_buf` with a raw pointer, which also drops one `unsafe` block); the payload read loop uses `reserve_slice` (was `reserve_space` plus an unsafe `slice_from_raw_parts_mut`). `//|` mirror lines unchanged.
- webseed.rs: nothing left to move for tr_buffer. C26 already moved `to_slice`/`add_slice`; its only remaining raw call is the cache `write_block`, which is UNS-13c (see UNS-13c-fixer-note.md).
- tests/peer_msgs_test.rs (not in the PM block, the module's own test file): two entry-point tests added.
- Not touched on purpose: tr_buffer.rs, handshake.rs, peer_io.rs (a later unit closes the raw API). `tr_bitfield::set_raw` still takes a raw pointer (bitfield.rs is not in the PM block); the Bitfield site passes `bytes.as_ptr(), bytes.len()` of the payload slice.

## Evidence
- GR (behavioural, characterization; the raw API still exists in tr_buffer.rs so a type-level GR is impossible here): `tests::peer_msgs_test::SessionTest_bug38_entry_bitfield_payload_slice_path` and `..._piece_payload_slice_path` feed wire bytes through the real dispatcher (bitfield; a whole block; two half blocks at offsets 0/8192). Before (ci-logs/gr-B31-BUG-38-before.log, base code): 2 passed. After (ci-logs/gr-B31-BUG-38-after.log): pass. They pin that the slice path gives the same result as the raw one.
- Module tests: lib filters bug38, peer_msgs, webseed, cache all pass.

## Unsafe (grep -c unsafe, base -> now)
peer_msgs.rs 94 -> see below, webseed.rs 92 -> 92, tests/peer_msgs_test.rs 15 -> 15.

## Behaviour changes / records
None. No DEV row, no UPSTREAM_BUGS entry.

## DEFERRED
None for BUG-38. Dropping the raw `add`/`reserve_space`/`data`/`to_buf` is the later tr_buffer unit.
