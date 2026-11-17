# A11 BUG-02: peer_mgr counters and narrowing (D-1703)

## What changed (crates/libtransmission/src/peer_mgr.rs)
- N_KNOWN_CONNECTABLE: AtomicUsize replaces the UnsafeGlobal (add, remove, read sites; 4 unsafe blocks gone).
- known_peer_from_count increments in the add path use saturating_add (peer_mgr.rs ~2462, ~3223).
- Availability count clamped with min(i8::MAX) (peer_mgr.rs ~4745).
- tr_peerMgrPeerStats: lock taken before the peer snapshot (peer_mgr.662).
- Connectable-pool prune: known_peer_from_count recomputed from the pruned pool (peer_mgr.663).

## Tests
- No native regression test. The availability clamp needs more than 127 peers with a piece, the recompute needs a pool over max, the lock order is not observable single-threaded. No test was invented.
- Module run: `cargo test -p libtransmission --lib peer_mgr`: 42 passed (ci-logs/gr-A11-BUG-02-after.log). There is no before log: no test to fail.
- The unit doc docs/audit/batches/A11/BUG-02.md named in the brief did not exist on the base; this file is new.

## Evidence
- ci-logs/gr-A11-BUG-02-after.log, ci-logs/a11-BUG-02-clippy.log, ci-logs/a11-BUG-02-fmt.log

## Unsafe counts
- peer_mgr.rs: 262 before this unit, 259 after (down).

## Regression test (added after the fix)
- `SessionTest_a11_bug02_known_peer_from_count_after_prune` in tests/peer_mgr_wishlist_test.rs: 45 peers from 3 sources, peer_limit 5 (max 15), `peer_info_pulse`; total `known_peer_from_count` must be 15 afterwards. Fails on 429b5fe^ (counts stay 45), passes on head.
- The i8 availability clamp needs 128 live peer objects (not single-threaded testable here); lock order needs no test.
- Evidence: ci-logs/gr-A11-BUG-02-before.log (FAILED), ci-logs/gr-A11-BUG-02-after.log (ok); `peer_mgr` tests 43 passed; clippy, fmt, devcheck clean (ci-logs/a11-BUG-02t-*).
