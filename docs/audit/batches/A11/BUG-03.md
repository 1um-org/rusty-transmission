# A11 BUG-03: peer_mgr provenance (D-1702)

## What changed
- peer_mgr.rs:2183-2243 tr_swarm::new returns the Box::into_raw pointer (no from_raw re-box); port getter captures session (peer_mgr.658).
- peer_mgr.rs:2450 add_peer closure captures session (659).
- peer_mgr.rs:~3655-3705 tr_peerMgr::new returns the into_raw pointer; tr_peerMgrNew returns it directly (661).
- peer_mgr.rs:4711 caller stores the swarm pointer directly (660).
- peer_mgr_wishlist.rs:166-180 Wishlist holds Option<NonNull<Impl>>, freed in Drop (111); Impl::new returns NonNull (no from_raw) at ~1160.
- peer_mgr_wishlist.rs:387 mediator() helper, replacing about 12 inline raw derefs (112).
- peer_mgr_wishlist.rs:532-538 empty unrequested set not unwrapped (113).
- tests/peer_mgr_wishlist_test.rs:4780 new test. The existing tests already derive the mediator view and the wishlist pointer from one raw pointer (no change needed).

## Tests
- requestOverFullyRequestedPieceDoesNotUnwrapEmptySet: FAILED before (panic at peer_mgr_wishlist.rs:517 unwrap), ok after.
- Module: `cargo test -p libtransmission --lib peer_mgr`: 42 passed (see ci-logs/gr-A11-BUG-03-after.log).

## Evidence
- ci-logs/gr-A11-BUG-03-before.log, ci-logs/gr-A11-BUG-03-after.log, ci-logs/a11-BUG-03-clippy.log, ci-logs/a11-BUG-03-fmt.log

## Unsafe counts
- peer_mgr.rs: 263 before, 262 after (per-module count falls).
- peer_mgr_wishlist.rs: 14 before, 5 after (mediator() helper and single NonNull).

## Miri (COORD gate, not run by worker)
- Provenance parts (Box::into_raw once, NonNull, explicit drop, no re-box, session capture) are Miri-only: gate `MIRI_ONLY=PeerMgrWishlistTest MIRI_TIMEOUT=3000 peer_mgr_wishlist_test` (SB+TB).
- The native GR test covers the empty-unwrap panic only.
