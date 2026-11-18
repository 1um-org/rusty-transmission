# BUG-38 (B31-PM): peer_msgs slice callers

Fix and tests are in commit e18a07c3 (fixer note: docs/audit/batches/B31/BUG-38-fixer-note.md).

## What changed
- peer_msgs.rs: payload paths use the slice API (add_slice, as_slice, to_slice, reserve_slice) instead of the raw add/data/to_buf/reserve_space calls.
- tests/peer_msgs_test.rs: two entry-point tests (bitfield payload, piece payload) through the real dispatcher.

## Records
- DECISIONS.md: D-3720.
- DEVIATIONS.md: no row (no behaviour change, no anchor moved).
- UPSTREAM_BUGS.md: no.

## Tests
- Before: ci-logs/gr-B31-BUG-38-before.log (2 passed on the base code).
- After: ci-logs/gr-B31-BUG-38-after.log (pass).
- Lib filters bug38, peer_msgs, webseed, cache: pass.

## Unsafe
- peer_msgs.rs 94 to 92; webseed.rs 92 (unchanged); tests/peer_msgs_test.rs 15 (unchanged).

## Deferred
- Raw tr_buffer API (add, reserve_space, data, to_buf) is removed by the later tr_buffer unit (BW).
