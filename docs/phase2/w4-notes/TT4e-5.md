# TT4e-5 notes: test translation of peer-mgr-wishlist-test.cc lines 1789-2245

Part: `crates/libtransmission/parts/peer_mgr_wishlist_test.cc.05.rs.part` (holds the `//| TEST_F` at upstream 1789 through the blank `//|` after the `}` at 2245; the next TEST_F is at 2246, part 06). Verified: `line-check` on parts 01-04 + part 05 + scaffold tail (upstream 2246-end) → `OK (1 sections, 2625 lines)`. Cargo not run.

## Counts (upstream 1789-2245 vs part, source level)

| | TEST_F | EXPECT_* | ASSERT_* |
|---|---|---|---|
| upstream 1789-2245 | 7 | 28 | 0 |
| part | 7 | 28 | 0 |

TEST_F in range: `setFileWantedUpdatesCandidateListRemove` (1789), `unalignedTorrent` (1846), `unalignedTorrentPartiallyCompletedPiece` (1901), `unalignedTorrentPartiallyCompleted` (1972), `unalignedTorrentGotBadPiece` (2028), `unalignedTorrentGotBadPieceSurroundingCompleted` (2096), `unalignedTorrentGot2ConsectutiveBadPieces` (2166). Pass-list names: `PeerMgrWishlistTest_<name>`.

## Gaps
- 11 × `[gap: structured binding over a struct (tr_block_span_t); fields bound by name]`. 7 range-for `for (auto const& [begin, end] : spans)`; 4 `for (auto [block, end] = mediator.block_span_[N]; ...)` loops (struct copy, bound as `let tr_block_span_t { begin: mut block, end } = ...`). Kind: structured binding.
- `auto const spans = get_spans(...)` and `std::size(spans)` → `spans.len()` (no gap).

## Deviations (DEVIATIONS.md, appended)
- peer_mgr_wishlist_test.500..506 (compile): one `get_spans` lambda per test (captures `this`, FnMut → `let mut`, R4.10). Part lines 6, 102, 190, 309, 402, 516, 636; upstream 1791, 1848, 1903, 1974, 2030, 2098, 2168.

## Decisions
- Loops `for (tr_block_index_t block = a; block < b; ++block)` and the `auto block = mediator.block_span_[0].end - 10` loop → `{ let mut block: tr_block_index_t = …; while block < … { … block = block.wrapping_add(1); } }` (same form as TT4e-2/4). `end - 10` → `wrapping_sub(10)`, `end + 10` → `wrapping_add(10)`.
- Map reads in loop bounds: `mediator.block_span_.borrow()[&N].end`.
- `static auto constexpr NumRuns = 1000;` → `const NumRuns: i32 = 1000;`.
- `requested.set_span(begin, end)` in the spans loops → `set_span(begin as usize, end as usize, true)` (u32 span fields into usize, R4.18.5). Same type fix as the TT4e-2 note on part 01; part 04 still has the untyped `set_span(begin, end, true)` at its loop, which does not compile against `set_span(usize, usize, bool)`.
- `client_wants_piece_.erase(k)` → `.borrow_mut().remove(&k)`; `client_has_block_.erase(block)` → `.remove(&block)`.
- `EXPECT_TRUE/FALSE` → `EXPECT_TRUE!/EXPECT_FALSE!` (as in completion_test.rs).
- `sent_request_.emit(nullptr, nullptr, {0,134})` → `this.sent_request_.emit((null_mut(), null_mut(), tr_block_span_t { begin: 0, end: 134 }))`; `got_block_.emit(nullptr, block)` → `this.got_block_.emit((null_mut(), block))`. Emit calls inside the lambdas use `this.` as in parts 02-04.
- `wishlist.next(n_wanted, PeerHasAllPieces)` → `wishlist.next(n_wanted, &mut PeerMgrWishlistTest::PeerHasAllPieces)`.

## Problems for the orchestrator (not changed here)
- `let mut wishlist = Wishlist::new(&mut mediator);` is followed by direct mediator field access (`mediator.client_has_block_...`) while `wishlist` is alive. Same pattern as parts 02-04 (TT4e-2 precedent). Borrow-check conflict if `Wishlist` holds a `&mut` to the mediator; needs the module's `Wishlist` to store a raw pointer (R4.2.5) or a rule for this pattern.
- Part 04 `set_span(begin, end, true)` (see above).

## Signatures other parts use
- Fixture observables `this.<name>_.emit((…tuple…))`, `PeerMgrWishlistTest__MockMediator::new(this)`, `Wishlist::new(&mut mediator).next(n, &mut PeerMgrWishlistTest::PeerHasAllPieces)`.
