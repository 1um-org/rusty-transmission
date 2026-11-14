# TT4e-1 notes: test translation of peer-mgr-wishlist-test.cc lines 1-454

Part: `crates/libtransmission/parts/peer_mgr_wishlist_test.cc.01.rs.part` (part 01, holds the `//@` line; ends with the blank `//|` before the TEST_F at upstream 455). Reassembled target: `crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs`. Verified: `line-check` on part + scaffold tail (upstream 456-end) → `OK (1 sections, 2625 lines)`. Cargo not run.

## Counts (upstream 1-454 vs part, source level)

| | TEST_F | EXPECT_* | ASSERT_* |
|---|---|---|---|
| upstream 1-454 | 6 | 24 | 2 |
| part | 6 | 24 | 2 |

TEST_F in range: `doesNotRequestPiecesThatAreNotWanted` (203), `doesNotRequestPiecesThatClientHas` (227), `onlyRequestBlocksThePeerHas` (257), `doesNotRequestSameBlockTwice` (297), `sequentialDownload` (336), `sequentialDownloadFromPiece` (400). Pass-list names: `PeerMgrWishlistTest_<name>`.

## Gaps
- 5 × `[gap: structured binding over a struct (tr_block_span_t); fields bound by name]` (range-for `for (auto const& [begin, end] : spans)`; same tag as peer_msgs.rs:1354). Kind: structured binding.

## Deviations (DEVIATIONS.md, appended)
- peer_mgr_wishlist_test.100 (compile): `get_spans` in `sequentialDownload` is `let mut` (FnMut: it reborrows the captured `this`), upstream `auto const`. Part line 777, upstream 338.
- peer_mgr_wishlist_test.101 (compile): same for `sequentialDownloadFromPiece`. Part line 887, upstream 402.
- peer_mgr_wishlist_test.102 (compile): MockMediator's `mutable` maps are `RefCell<BTreeMap/BTreeSet>` (R4.13 mutable rule). Tag above the struct, part line 371, upstream 26 (`mutable` fields, `peer-mgr-wishlist-test.cc:26-32`).

## Decisions (authoritative for TT4e-2..6 and for the module translator)

Module names, from `upstream/libtransmission/peer-mgr-wishlist.h`:
- Trait `Wishlist__Mediator` (interface `Wishlist::Mediator`, R4.5). Const methods take `&self`, observe methods take `&mut self`. Methods (24): `client_has_block(&self, block: tr_block_index_t) -> bool`, `client_has_piece(&self, piece) -> bool`, `client_wants_piece(&self, piece) -> bool`, `is_sequential_download(&self) -> bool`, `sequential_download_from_piece(&self) -> tr_piece_index_t`, `count_piece_replication(&self, piece) -> usize`, `block_span(&self, piece) -> tr_block_span_t`, `piece_count(&self) -> tr_piece_index_t`, `priority(&self, piece) -> tr_priority_t`, and `observe_<name>(&mut self, observer: SimpleObservable__Observer<ARGS>) -> ObserverTag` for each of the 15 observers (`files_wanted_changed`, `peer_disconnect`, `got_bad_piece`, `got_bitfield`, `got_block`, `got_choke`, `got_have`, `got_have_all`, `got_reject`, `piece_completed`, `priority_changed`, `sent_cancel`, `sent_request`, `sequential_download_changed`, `sequential_download_from_piece_changed`). ARGS as in the table below.
- `Wishlist::new(mediator: &mut dyn Wishlist__Mediator) -> Self` (the only ctor). `next(&mut self, n_wanted_blocks: usize, peer_has_piece: &mut dyn FnMut(tr_piece_index_t) -> bool) -> Vec<tr_block_span_t>`. Callers: `Wishlist::new(&mut mediator).next(n, &mut PeerMgrWishlistTest::PeerHasAllPieces)`; `let mut wishlist = Wishlist::new(&mut mediator);` for a named one.

Observer Args (`SimpleObservable<Args>` from observable.rs; `Args` is a tuple, one-element tuples keep the comma). Reference template args `tr_bitfield const&` become `*const tr_bitfield` (decision, no rule row; T4e-1 must match):
| observable | Args |
|---|---|
| files_wanted_changed_ | `(*mut tr_torrent, *const tr_file_index_t, tr_file_index_t, bool)` |
| peer_disconnect_ | `(*mut tr_torrent, *const tr_bitfield, *const tr_bitfield)` |
| got_bad_piece_, got_have_, piece_completed_, sequential_download_from_piece_changed_ | `(*mut tr_torrent, tr_piece_index_t)` |
| got_bitfield_, got_choke_ | `(*mut tr_torrent, *const tr_bitfield)` |
| got_block_ | `(*mut tr_torrent, tr_block_index_t)` |
| got_have_all_ | `(*mut tr_torrent,)` |
| got_reject_, sent_cancel_ | `(*mut tr_torrent, *mut tr_peer, tr_block_index_t)` |
| sent_request_ | `(*mut tr_torrent, *mut tr_peer, tr_block_span_t)` |
| priority_changed_ | `(*mut tr_torrent, *const tr_file_index_t, tr_file_index_t, tr_priority_t)` |
| sequential_download_changed_ | `(*mut tr_torrent, bool)` |

Fixture: `#[repr(C)] pub struct PeerMgrWishlistTest { pub base: TransmissionTest, pub(crate) <observable>_: SimpleObservable<ARGS>, … }` (15 observables in header order: files_wanted_changed_, peer_disconnect_, got_bad_piece_, got_bitfield_, got_block_, got_choke_, got_have_, got_have_all_, got_reject_, sent_cancel_, sent_request_, piece_completed_, priority_changed_, sequential_download_changed_, sequential_download_from_piece_changed_). Glue `impl Fixture` (`__new`, `SetUpTestSuite`, `SetUp`, `TearDown` delegating to `base`). Static member: `PeerMgrWishlistTest::PeerHasAllPieces: fn(tr_piece_index_t) -> bool` (assoc const, fn pointer).

Nested mediator: `PeerMgrWishlistTest__MockMediator` (`#[derive(Clone)]`, `parent_: *mut PeerMgrWishlistTest`, stored raw per R4.2.5). Constructor: `PeerMgrWishlistTest__MockMediator::new(parent: &mut PeerMgrWishlistTest) -> Self`. Its fields are `RefCell<BTreeMap/BTreeSet>` (`block_span_`, `piece_priority_`, `piece_replication_`, `active_request_count_`, `client_has_block_`, `client_has_piece_`, `client_wants_piece_`) plus plain `is_sequential_download_: bool`, `sequential_download_from_piece_: tr_piece_index_t`. Inherent methods with the trait names and signatures (override = inherent method + forwarding trait impl).

Test-body access (`TEST_F!(PeerMgrWishlistTest, name, |this| { … });`, `this: &mut PeerMgrWishlistTest`):
- Create mediator: `let mut mediator = PeerMgrWishlistTest__MockMediator::new(this);`
- Map set: `mediator.block_span_.borrow_mut().insert(0, tr_block_span_t { begin: 0, end: 100 });` (`{a, b}` aggregate → struct literal). Map/set write `[k] = v` / `insert(k)` → `.borrow_mut().insert(k, v)` / `.borrow_mut().insert(k)`.
- Map read in EXPECT: `mediator.block_span_.borrow()[&0].begin`.
- Plain field: `mediator.is_sequential_download_ = true;`.
- Emit on a fixture observable: `this.sent_request_.emit((null_mut(), null_mut(), tr_block_span_t { begin: 0, end: 10 }));` (tuple Args).
- Bitfield: `tr_bitfield::new(250)`, `set_span(b, e, true)` (C++ default arg written out), `count()`, `count__2(b, e)`.
- Range-for over spans: `for span in spans.iter() {` + the gap tag + `let tr_block_span_t { begin, end } = *span;`.
- Lambda `get_spans` capturing `this`: `let mut get_spans = |n_wanted: usize| { … return Wishlist::new(&mut mediator).next(…); };` (DEV 100/101).
- Local `static constexpr` lambda: `const IsPieceOne: fn(tr_piece_index_t) -> bool = |p| { … };`.

## Rulebook problems
- R4.13 `mutable` row: no rule for `map[k]` read-and-insert inside a `&self` method. Used `borrow_mut().entry(k).or_default()` / `or_insert_with(tr_block_span_t::new)` (tr_block_span_t has no `Default`). Suggest a rule line.
- R4.10 `auto const x = closure` capturing `&mut` through `this`: rule says `let`, but the closure is FnMut. Needed `let mut` with DEV compile. Suggest R4.16 note.
- R4.6/R4.2.5 observable Args with `const&` and one-element tuples: no rule row (decision above).
- `tr_priority_t` has no `pub type` in the crate tree at the time of writing (`grep -rn "pub type tr_priority_t" crates/` empty). Module side must provide it.
