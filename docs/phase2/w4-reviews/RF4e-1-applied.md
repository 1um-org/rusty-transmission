# RF4e-1 applied (review-fix for R4e-1, R4e-2, R4e-3; rulings D-093)

Files: crates/libtransmission/src/peer_mgr_wishlist.rs, crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs, DEVIATIONS.md.
Result: CI PASSED (ci-logs/ci-run-p2w4-RF4e-1.log); cargo test --workspace 511 passed / 0 failed / 9 ignored; pass-compare 334/334/0/0 (extra 7 as before); line-check OK on both files.

## R4e-1 (module)
1. DEV .103 tag/entry (translation error, infinite loop): applied. Tag removed, entry now WITHDRAWN (D-093 a). Correction: `piece++` restored to once per iteration after the if chain, as upstream.
2. DEV .100 tag/entry (restored closing braces): applied. Tag removed, entry WITHDRAWN; same correction record.
3. Dead `null, null_mut` import and DEV .101 text: applied (import deleted; .101 now names only torrent and peer_common).
4. `idx_c: usize` type change: applied as new DEV peer_mgr_wishlist.110 (index into a Vec; reverting to tr_piece_index_t would need a cast at each indexing).
COORD C1 (transmute vs `as`, DEV .102): not applied, not verified without a compiler experiment; D-093 does not rule on it, DEV .102 kept. C2 (`&mut self` across peer_has_piece in next): not applied, the callback is a plain predicate that cannot reach the Wishlist; no ruling. C3, C4: notes only.

## R4e-2 (test, first half)
F-1 `let mut get_spans` untagged: applied. Tags .200-.205 added at the closures; seven closures with no DEV got new ids .710-.716 (upstream lines 882, 950, 1018, 1089, 1146, 1217, 1280).
F-2 PeerHasAllPieces / IsPieceOne: applied, tags .703/.704 added. Their category `lint` is not one of the four allowed values, changed to `compile`.
F-3 `.700` casts: applied, every `as usize` site tagged (.700, 62 sites in file); `len() as tr_*_index_t` sites tagged under new DEV .720 (3 sites); `as tr_piece_index_t` file-index casts stay .701 (4 sites).
F-4 locators/counts: applied. Every DEV for these files re-keyed to the current tag lines; parts/*.part paths (.300, .500-.506) replaced by the .rs file; .700 count updated; .702 text now lists `Cell`.
F-5 (hoisted rand, DEV .300): not applied, cosmetic note only, DEV .300 already covers it.
F-6 (parent_ aliasing, COORD): applied (D-093 b): all 15 `parent_` SAFETY notes now say it is used only as a place expression to one observable field during Wishlist construction, with no `&mut` to the whole fixture.
F-7, F-8: no finding.

## R4e-3 (test, second half)
1. Plain-field writes to the mediator while the Wishlist holds a pointer (wrong-behaviour): applied. `is_sequential_download_` and `sequential_download_from_piece_` are now `Cell`, read with `.get()`, written with `.set()`. In all 32 tests that keep a Wishlist and touch the mediator afterwards, the test creates one raw pointer `mediator_ptr = &raw mut mediator`, passes `&mut *mediator_ptr` to `Wishlist::new`, and afterwards reaches the mediator only via a shared `med` derived from that pointer (D-070..D-072 pattern, D-075(e)); SAFETY notes added. Use of `unsafe` is limited to two lines per test, each with a SAFETY note (count-unsafe clean).
2. Seven untagged closures (3225..3855): applied, tags .500-.506.
3. 13 untagged `set_span` casts plus others: applied (see R4e-2 F-3).
4. Stale locators: applied (see R4e-2 F-4).
COORD-1: handled with item 1. COORD-2: re-keyed.

## DEV ids
Withdrawn: peer_mgr_wishlist.100, .103. New: peer_mgr_wishlist.110; peer_mgr_wishlist_test.710-.716, .720. Changed: .101, .702, .703, .704, .700, .701 text/category; all locators refreshed.

Counts: findings applied 17 (R4e-1: 4, R4e-2: 6 incl. F-6, R4e-3: 4, plus COORD-1/2 folded in), not applied 3 COORD/cosmetic (C1, C2, F-5), notes-only C3, C4, F-7, F-8.
