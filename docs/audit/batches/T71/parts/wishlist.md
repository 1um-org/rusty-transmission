# T71 part: peer_mgr_wishlist_test.rs (HK-20)

## Scope
- File: `crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs` (no rename; `git log --follow port-1to1-baseline..port` lists 6 commits: f7532766, b0cbd151, cf57b788, 3539e074, 75849437, ec3902e4). BASE = `port-1to1-baseline` (31c323be), HEAD = `port` (17f79ca0). numstat 589+/3824-: almost all of the deletion is the `//|` upstream C++ comment lines and the 15 observe_* forwarders (RW-14, 75849437).
- Method: each BASE `TEST_F!` body (comment lines stripped) and HEAD body were normalized (`set_spans` expanded to the BASE `block_span_.insert` lines, `make_mediator()` = `MockMediator::new(this)`, `mut`/`&` dropped, `while run < NumRuns` = `run_n(||`) and diffed line by line (scripts `wishlist-split.py`, `wishlist-norm.py` in this folder). Every remaining diff line was read by hand; loop placement, `get_spans`/`next` arguments (n_wanted) and every EXPECT/ASSERT line (incl. continuation lines) were checked. The `on_*` methods on HEAD were checked against the BASE observer closures in `peer_mgr_wishlist.rs` (BASE 1130-1144): each on_* calls the same handler the BASE observer called; the BASE observers already ignored the args HEAD no longer passes (files list, priority, bool, from-piece).
- Tests at BASE: 41 `TEST_F!(PeerMgrWishlistTest, …)` (176 EXPECT/ASSERT lines). HEAD: the same 41 plus 2 added (see Notes).

## Counts
| file | tests at BASE | U | C | A | R | X |
|---|---|---|---|---|---|---|
| tests/peer_mgr_wishlist_test.rs | 41 | 0 | 41 | 0 | 0 | 0 |
| **total** | 41 | 0 | 41 | 0 | 0 | 0 |

Fixture row (counted apart): C plus one A hunk (#1, cfg(miri) only).

## A hunks
| # | file:HEAD line (BASE line) | test | commit | sub | old -> new (short) | row id or "none" |
|---|---|---|---|---|---|---|
| 1 | peer_mgr_wishlist_test.rs:101-110 (BASE `const NumRuns: i32 = 1000` in each of 35 tests, e.g. 834) | fixture (`run_n`, used by the 35 tests that loop) | 75849437 | d | repeat count 1000 -> 3 under `#[cfg(miri)]` only; non-Miri builds still 1000, same checks per repeat | D-6530 |

## Findings
1. (d, Miri-only) `run_n` repeats 3 times instead of 1000 under `cfg(miri)` (HEAD 101-110; BASE `NumRuns = 1000`, e.g. line 834). The normal cargo/ASan/CI runs still do 1000 repeats with identical asserts. Recorded in D-6530 (reason: Miri timeout). No other c or d finding; no R, no X.

## Per-test expectation map
Expectations = EXPECT_*/ASSERT_* statements at BASE (loop bodies count once). "Still asserted" = same statement, same expected value/compared quantity, same inputs, same loop placement at HEAD.

| test | BASE lines | HEAD lines | expectations at BASE | still asserted | verdict |
|---|---|---|---|---|---|
| doesNotRequestPiecesThatAreNotWanted | 565-599 | 133-144 | 3 | 3 | C (all kept) |
| doesNotRequestPiecesThatClientHas | 603-647 | 145-160 | 3 | 3 | C (all kept) |
| onlyRequestBlocksThePeerHas | 651-714 | 161-184 | 4 | 4 | C (all kept) |
| doesNotRequestSameBlockTwice | 718-782 | 185-205 | 3 | 3 | C (all kept) |
| sequentialDownload | 786-892 | 206-243 | 8 | 8 | C (all kept) |
| sequentialDownloadFromPiece | 896-984 | 244-273 | 5 | 5 | C (all kept) |
| doesNotRequestTooManyBlocks | 988-1038 | 274-292 | 1 | 1 | C (all kept) |
| prefersHighPriorityPieces | 1043-1121 | 294-320 | 4 | 4 | C (all kept) |
| prefersNearlyCompletePieces | 1126-1255 | 322-369 | 7 | 7 | C (all kept) |
| prefersRarerPieces | 1260-1363 | 371-407 | 7 | 7 | C (all kept) |
| peerDisconnectDecrementsReplication | 1368-1490 | 409-448 | 6 | 6 | C (all kept) |
| gotBadPieceResetsPiece | 1495-1592 | 450-480 | 2 | 2 | C (all kept) |
| gotBitfieldIncrementsReplication | 1597-1716 | 482-519 | 6 | 6 | C (all kept) |
| sentRequestsResortsPiece | 1720-1835 | 520-557 | 6 | 6 | C (all kept) |
| gotBlockResortsPiece | 1840-1955 | 559-596 | 6 | 6 | C (all kept) |
| gotHaveIncrementsReplication | 1960-2078 | 598-635 | 6 | 6 | C (all kept) |
| gotChokeResetsRequestedBlocks | 2083-2178 | 637-667 | 4 | 4 | C (all kept) |
| gotHaveAllDoesNotAffectOrder | 2183-2302 | 669-707 | 7 | 7 | C (all kept) |
| gotRejectResetsBlock | 2307-2414 | 709-745 | 3 | 3 | C (all kept) |
| gotRejectResortsPiece | 2419-2504 | 747-775 | 2 | 2 | C (all kept) |
| sentCancelResetsBlocks | 2508-2615 | 776-812 | 3 | 3 | C (all kept) |
| doesNotRequestBlockAfterBlockCompleted | 2619-2704 | 813-839 | 3 | 3 | C (all kept) |
| doesNotRequestPieceAfterPieceCompleted | 2708-2789 | 840-868 | 3 | 3 | C (all kept) |
| settingPriorityResortsCandidates | 2793-2883 | 869-897 | 4 | 4 | C (all kept) |
| settingSequentialDownloadResortsCandidates | 2887-3004 | 898-937 | 8 | 8 | C (all kept) |
| sequentialDownloadFromPieceResortsCandidates | 3008-3111 | 938-970 | 5 | 5 | C (all kept) |
| setFileWantedUpdatesCandidateListAdd | 3115-3209 | 971-1000 | 5 | 5 | C (all kept) |
| setFileWantedUpdatesCandidateListAddHad | 3213-3312 | 1001-1032 | 5 | 5 | C (all kept) |
| setFileWantedUpdatesCandidateListRemove | 3316-3413 | 1033-1064 | 5 | 5 | C (all kept) |
| unalignedTorrent | 3418-3507 | 1066-1091 | 2 | 2 | C (all kept) |
| unalignedTorrentPartiallyCompletedPiece | 3512-3632 | 1093-1133 | 9 | 9 | C (all kept) |
| unalignedTorrentPartiallyCompleted | 3637-3731 | 1135-1164 | 3 | 3 | C (all kept) |
| unalignedTorrentGotBadPiece | 3736-3851 | 1166-1203 | 3 | 3 | C (all kept) |
| unalignedTorrentGotBadPieceSurroundingCompleted | 3856-3977 | 1205-1246 | 3 | 3 | C (all kept) |
| unalignedTorrentGot2ConsectutiveBadPieces | 3982-4119 | 1248-1294 | 3 | 3 | C (all kept) |
| unalignedTorrentPreviouslyCompletedPieceCorrupted | 4123-4274 | 1295-1346 | 3 | 3 | C (all kept) |
| unalignedTorrentPartiallyWanted | 4279-4366 | 1348-1373 | 4 | 4 | C (all kept) |
| unalignedTorrentDeselectedPiece | 4371-4470 | 1375-1405 | 4 | 4 | C (all kept) |
| unalignedTorrentDeselected2ConsecutivePieces | 4475-4579 | 1407-1439 | 4 | 4 | C (all kept) |
| unalignedTorrentSelectedPiece | 4584-4677 | 1441-1468 | 2 | 2 | C (all kept) |
| unalignedTorrentSelected2ConsecutivePieces | 4682-4778 | 1470-1498 | 2 | 2 | C (all kept) |
| fixture (MockMediator, PeerHasAllPieces, fixture struct) | 40-563 | 21-131 | 0 | 0 | C: mediator logic identical (same 9 query fns, same defaults); `parent` ref and 15 observe_* forwarders removed (wiring only, D-6530); `get_spans`/`set_spans`/`make_mediator` are pure call-form helpers; Miri repeat count = A hunk #1 |
| **total** | | | 176 | 176 | |

## Notes
- D-6530 says "42 wishlist test names and 182 assertion lines identical": BASE has 41 wishlist tests / 176 assert lines; HEAD 42 + 1 = 182 lines because of 2 tests added after BASE (`requestOverFullyRequestedPieceDoesNotUnwrapEmptySet`, f7532766 BUG-03, HEAD 1501; `SessionTest::a11_bug02_known_peer_from_count_after_prune`, b0cbd151 BUG-02, HEAD 1517). The record's numbers count those additions, not BASE.
- cf57b788, 3539e074, ec3902e4 touched only the added SessionTest (call form: `&raw`, slices, `swarm_ptr()`); no BASE test was touched by them.
- Behavioural equivalence of the HEAD `on_*` handlers to the BASE observer bodies is production-code scope (RW-14 review), not re-verified here beyond the handler mapping.
