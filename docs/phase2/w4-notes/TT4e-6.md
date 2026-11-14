# TT4e-6 notes: test translation of peer-mgr-wishlist-test.cc lines 2246-2625 (end of file)

Part: `crates/libtransmission/parts/peer_mgr_wishlist_test.cc.06.rs.part` (last part; upstream 2246 TEST_F through the closing `}` at 2625, no trailing blank `//|`). Verified: `line-check --upstream upstream` on parts 01-04 + scaffold lines for upstream 1789-2245 + part 06 → `OK (1 sections, 2625 lines)`. Cargo not run.

## Counts (upstream 2246-2625 vs part, source level)

| | TEST_F | EXPECT_* | ASSERT_* |
|---|---|---|---|
| upstream 2246-2625 | 6 | 19 | 0 |
| part | 6 | 19 | 0 |

TEST_F in range: `unalignedTorrentPreviouslyCompletedPieceCorrupted` (2246), `unalignedTorrentPartiallyWanted` (2335), `unalignedTorrentDeselectedPiece` (2388), `unalignedTorrentDeselected2ConsecutivePieces` (2448), `unalignedTorrentSelectedPiece` (2511), `unalignedTorrentSelected2ConsecutivePieces` (2568). Pass-list names: `PeerMgrWishlistTest_<name>`.

## Gaps
- 8 x `[gap: structured binding over a struct (tr_block_span_t); fields bound by name]`. 6 are range-for `for (auto const& [begin, end] : spans)` (one per test); 2 are `for (auto [block, end] = mediator.block_span_[k]; ...)` in `unalignedTorrentPreviouslyCompletedPieceCorrupted` (k=1, k=2), translated as `let tr_block_span_t { begin: mut block, end } = ...` (the `mut` is needed because `block` is incremented). Kind: structured binding (same as T4e-1/2/4).

## Deviations (DEVIATIONS.md, appended)
- peer_mgr_wishlist_test.600-605 (compile): one `get_spans` closure per test, capturing `this` and reborrowing it per call, so FnMut and `let mut` where upstream is `auto const` (R4.10). 600 (assembled line 3661, upstream 2248), 601 (3812, 2337), 602 (3899, 2390), 603 (3998, 2450), 604 (4102, 2513), 605 (4195, 2570).

## Translation choices (no DEV, rule-mandated or established form)
- `tr_block_span_t` fields (`tr_block_index_t` = u32) passed to `set_span(usize, usize, true)` with `as usize` casts (R4.18.5). Part 04 and part 02 omit the cast (TT4e-2 flagged it in part 01); this part casts. Orchestrator may want the same in those parts.
- `files_wanted_changed_.emit(nullptr, std::data(X), std::size(X), b)` → `(null_mut(), X.as_ptr(), X.len() as tr_file_index_t, b)`; `&Deselected` → `&Deselected as *const tr_file_index_t`.
- `for (auto const idx : X)` over a `std::array` → `for idx in X.iter()`; the set `insert` takes `*idx`, `remove` takes `idx` (a `&T`).
- `set.erase(k)` → `borrow_mut().remove(&k)`. `map[k]` read in a structured binding → `borrow()[&k]`.
- `static auto constexpr NumRuns` → `const NumRuns: i32 = 1000;`, `int run` loop → `while` with `run += 1` (form of TT4e-4).

## Names other parts must provide
- `PeerMgrWishlistTest__MockMediator::new(this)`, `Wishlist::new(&mut mediator)`, `Wishlist::next(&mut self, usize, &mut dyn FnMut(tr_piece_index_t) -> bool)`, `PeerMgrWishlistTest::PeerHasAllPieces` (assoc fn), `null_mut()`, fixture observables `this.<name>_.emit((...tuple...))` per T4e-1 table.
- `tr_bitfield::new`, `set_span(usize, usize, bool)`, `count()`, `count__2(usize, usize)`, `has_all()`.
