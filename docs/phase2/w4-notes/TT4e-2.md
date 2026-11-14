# TT4e-2 notes: test translation of peer-mgr-wishlist-test.cc lines 455-879

Part: `crates/libtransmission/parts/peer_mgr_wishlist_test.cc.02.rs.part` (continues part 01; starts at the TEST_F at upstream 455, ends with the blank `//|` before the TEST_F at upstream 880). Verified: `line-check` on parts 01+02 + scaffold tail (upstream 880-end) → `OK (1 sections, 2625 lines)`. Cargo not run.

## Counts (upstream 455-879 vs part, source level)

| | TEST_F | EXPECT_* | ASSERT_* |
|---|---|---|---|
| upstream 455-879 | 7 | 33 | 0 |
| part | 7 | 33 | 0 |

(Part grep counts are 2x for TEST_F/EXPECT_ because each C++ line is kept as a `//|` comment.)

TEST_F in range: `doesNotRequestTooManyBlocks` (455), `prefersHighPriorityPieces` (487), `prefersNearlyCompletePieces` (537), `prefersRarerPieces` (612), `peerDisconnectDecrementsReplication` (675), `gotBadPieceResetsPiece` (747), `gotBitfieldIncrementsReplication` (806). Pass-list names: `PeerMgrWishlistTest_<name>`.

## Gaps
- 10 × `[gap: structured binding over a struct (tr_block_span_t); fields bound by name]` (same tag as part 01 and peer_msgs.rs:1354). 8 range-for `for (auto const& [begin, end] : spans)` (one per loop) plus 1 `auto const& [begin, end] = mediator.block_span_[piece]` in prefersNearlyCompletePieces (upstream 546-ish, the `get_spans` lambda), plus 1 more in the same test's second loop. Kind: structured binding.
- `auto const [spans, bad_piece] = get_spans(...)` (std::pair) is a tuple pattern, not a gap (R4.11).

## Deviations (DEVIATIONS.md, appended)
- peer_mgr_wishlist_test.200..205 (compile): `get_spans` lambdas capture `this` and reborrow it, so they are FnMut and bound with `let mut` where upstream is `auto const` (R4.10). One per test: 200 (part line 61, upstream 489), 201 (143, 538), 202 (276, 614), 203 (383, 676), 204 (504, 749), 205 (600, 808).

## Decisions
- `static constexpr auto NumWanted = 10U;` (local literal) → `const NumWanted: usize = 10;` (type from its use as `next`'s `n_wanted: usize`).
- `static constexpr auto MissingBlockCount = std::array{10U,20U,100U}` → `const MissingBlockCount: [u32; 3]`. Its `static_assert` in the lambda → `const _: () = assert!(MissingBlockCount.len() == 3);` (R4.20).
- Unsigned `-`, `+`, `*` are `wrapping_*` (R4.18.3). Mixed-width operands cast with `as` to usize (R4.18.5): `set_span`/`count__2` take `usize`, span fields are `tr_block_index_t = u32`.
- `tr_bitfield::set(0)` → `set(0, true)` (C++ default argument written out, R4.12). `set_span(a, b)` → `set_span(a, b, true)`.
- `tr_rand_int(3U)` → `tr_rand_int(3u32)` (T is generic; the suffix avoids an i32 fallback that fails the bound).
- `std::pair{a, b}` → tuple `(a, b)` (R4.11).
- `peer_disconnect_.emit(nullptr, have, tr_bitfield{300})` → the temporary's address is taken inline (`&tr_bitfield::new(300) as *const tr_bitfield`), alive until the end of the emit statement.
- Observer Args follow the T4e-1 table; `emit` takes a tuple.

## Problems found in part 01 (not changed here, for the orchestrator)
- Part 01 `requested.set_span(begin, end, true);` (the sequentialDownload tests, around upstream 336-400) passes `tr_block_index_t` (u32) where `set_span` takes `usize`. Needs `begin as usize, end as usize`. Same applies to the `tr_block_span_t` fields in part 01's `set_span` call sites. Not caught by line-check (it is a type error, not a line error).
- Part 01's `auto const get_spans` lambdas are not present, so DEV 100/101 are the only lambda deviations there; no change needed.

## Signatures other parts use
- `PeerMgrWishlistTest__MockMediator::new(this)`, `Wishlist::new(&mut mediator).next(n, &mut PeerMgrWishlistTest::PeerHasAllPieces)`, `wishlist.next(...)` on a named `let mut wishlist = Wishlist::new(&mut mediator);`, fixture observables `this.<name>_.emit((…tuple…))`.
