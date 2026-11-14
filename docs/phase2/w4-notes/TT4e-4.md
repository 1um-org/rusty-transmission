# TT4e-4 notes: test translation of peer-mgr-wishlist-test.cc lines 1328-1788

Part: `crates/libtransmission/parts/peer_mgr_wishlist_test.cc.04.rs.part` (upstream 1328 TEST_F through the blank `//|` at 1788). Verified: `line-check` on part 01 + scaffold 455-1327 + part 04 + scaffold 1789-end → `OK (1 sections, 2625 lines)`. Cargo not run.

## Counts (upstream 1328-1788 vs part)

| | TEST_F | EXPECT_* | ASSERT_* |
|---|---|---|---|
| upstream 1328-1788 | 8 | 36 | 0 |
| part | 8 | 36 | 0 |

TEST_F in range: `sentCancelResetsBlocks` (1328), `doesNotRequestBlockAfterBlockCompleted`, `doesNotRequestPieceAfterPieceCompleted`, `settingPriorityResortsCandidates`, `settingSequentialDownloadResortsCandidates`, `sequentialDownloadFromPieceResortsCandidates`, `setFileWantedUpdatesCandidateListAdd`, `setFileWantedUpdatesCandidateListAddHad` (1730). Pass-list names: `PeerMgrWishlistTest_<name>`.

## Gaps
- 9 × `[gap: structured binding over a struct (tr_block_span_t); fields bound by name]`. 8 are range-for `for (auto const& [begin, end] : spans)`; 1 is `for (auto [block, end] = mediator.block_span_[0]; ...)` in `doesNotRequestPieceAfterPieceCompleted`. Kind: structured binding (same as T4e-1, peer_msgs.rs:1354).

## Deviations (DEVIATIONS.md, appended)
- peer_mgr_wishlist_test.400-406 (compile): `get_spans` closure captures `this` and reborrows it per call, so it is FnMut and bound `let mut` where upstream is `auto const`. One row per closure: 400 (upstream 1330), 401 (1393), 402 (1491), 403 (1545), 404 (1614), 405 (1676), 406 (1732). Same rule as DEV 100/101 (R4.10).

## Names other parts must provide (cross-part, resolved by name)
- Module: `Wishlist::new(&mut dyn Wishlist__Mediator) -> Self`, `Wishlist::next(&mut self, usize, &mut dyn FnMut(tr_piece_index_t) -> bool) -> Vec<tr_block_span_t>`, observer emit args per T4e-1 table (`(*mut tr_torrent, *const tr_file_index_t, tr_file_index_t, bool)` for files_wanted_changed_, etc.).
- `TR_PRI_HIGH` (constant of `tr_priority_t`; no Rust definition exists in `crates/` yet, only a `//|` comment in file_piece_map.rs).
- `null()` (const-pointer null, used for `*const tr_file_index_t` / `*const` args of `files_wanted_changed_` and `priority_changed_`). Not imported by part 01; the test module needs `std::ptr::{null, null_mut}` in scope, or the orchestrator's header must provide them.
- `tr_bitfield`: `new(usize)`, `set(usize, bool)`, `set_span(usize, usize, bool)`, `count()`, `count__2(usize, usize)`, `test(usize)` (bitfield.rs). Part passes `tr_block_index_t` / `tr_block_span_t` fields (u32) directly to these usize params, same as part 01; a cast or a type fix is needed when assembled. Not flagged as a gap.
- `tr_rand_int(250)` generic over `tr_rand_int__Impl`; literal infers `u32`.

## Rulebook problems
- Same as TT4e-1: no rule for `map[k]` read-and-insert inside `&self` (used `RefCell` `borrow_mut().insert`). Index reads use `borrow()[&k]`.
- `std::pair{a, std::move(b)}` mapped to a tuple `(a, b)` (no rule row; behaviour identical).
