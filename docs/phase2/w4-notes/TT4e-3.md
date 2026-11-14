# TT4e-3 notes: test translation of peer-mgr-wishlist-test.cc lines 880-1327

Part: `crates/libtransmission/parts/peer_mgr_wishlist_test.cc.03.rs.part` (7 TEST_F: sentRequestsResortsPiece (880), gotBlockResortsPiece, gotHaveIncrementsReplication, gotChokeResetsRequestedBlocks, gotHaveAllDoesNotAffectOrder, gotRejectResetsBlock, gotRejectResortsPiece (1278)). Ends before sentCancelResetsBlocks (1328, TT4e-4 range).

Verified: `line-check` on part 01 + scaffold 455-879 + part 03 + scaffold 1328-end → `OK (1 sections, 2625 lines)`. Cargo not run.

## Counts (upstream 880-1327 vs part)

| | TEST_F | EXPECT_* | ASSERT_* | range-for |
|---|---|---|---|---|
| upstream | 7 | 34 | 0 | 11 |
| part | 7 | 34 | 0 | 11 |

Pass-list names: `PeerMgrWishlistTest_<name>`.

## Gaps
- 11 × `[gap: structured binding over a struct (tr_block_span_t); fields bound by name]` (same as TT4e-1).
- `auto const [spans, expected] = get_spans(...)` (std::pair) is translated as a tuple pattern, no gap.

## Deviations (DEV range 300-349)
- peer_mgr_wishlist_test.300 (compile): in gotRejectResortsPiece, the read `mediator.block_span_[random_piece].begin` ran while `Wishlist` held `&mut mediator`. The read (and the `tr_rand_int(2)` that feeds it) is hoisted above `Wishlist::new`. Part line 692-695, upstream 1304. Entry appended to DEVIATIONS.md (not committed, see below).

## Integer casts (not tagged)
- `tr_block_span_t` fields and `tr_block_index_t` are u32; `tr_bitfield::set_span`, `set`, `test` take usize. Part 03 casts with `as usize` at those calls (`set_span(begin as usize, end as usize, true)`, `set(block as usize, true)`, `test(i as usize)`). Part 01 (TT4e-1) calls `requested.set_span(begin, end, true)` with u32 args and has the same mismatch at part lines 694, 758 and in the other TT4e-1 bitfield calls; it will not compile as written. Suggest the same cast fix there.

## Rulebook problems
- Mutable/borrow: no rule for reading a RefCell-held mock field while a `Wishlist` created from `&mut mediator` is still alive (E0502). Suggest a rule line (or R4.13 note) that such reads must precede the borrow.

## Other notes
- `DEVIATIONS.md` already had uncommitted lines from other in-flight tasks (peer_mgr_wishlist_test.405/406). Only the DEV 300 line was appended by this task. The file was not committed by TT4e-3 to avoid committing those lines.
