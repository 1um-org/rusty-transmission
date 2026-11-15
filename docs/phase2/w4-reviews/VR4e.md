# VR4e verification: RF4e-1 fixes for R4e-1, R4e-2, R4e-3 (commit 3f9c859)

Scope: crates/libtransmission/src/peer_mgr_wishlist.rs, crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs, DEVIATIONS.md, as left by RF4e-1 (report RF4e-1-applied.md). COORD accepted: C1 (DEV .102 transmute stands), C2 (peer_has_piece predicate cannot reach the Wishlist), F-5 (cosmetic).

## Verdicts

- crates/libtransmission/src/peer_mgr_wishlist.rs: **SIGN-OFF.** R4e-1 items 1-4 applied as ruled. DEV .100/.103 withdrawn (WITHDRAWN rows, no tags in source). Dead `null, null_mut` import removed. DEV .101 names only torrent and peer_common. DEV .110 added for `idx_c: usize` and tagged at line 827. No new finding.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs: **SIGN-OFF with one cosmetic residual** (stale DEV locators, below).

## Checks

- D-093 (a): .100/.103 withdrawn, no tag remains in either source file.
- D-093 (b): 32 tests create one `&raw mut mediator` and pass `unsafe { &mut *mediator_ptr }` to `Wishlist::new`. Later mediator access goes through `med = unsafe { &*mediator_ptr }`. `grep` finds 0 plain-field writes through `med` or `mediator`. `is_sequential_download_` and `sequential_download_from_piece_` are `Cell`, written with `.set()`. The mock's `parent_` SAFETY notes match the code.
- D-093 (c): tags. All 35 `let mut get_spans` closures carry a `deviation` tag within 3 lines above (33 new/renumbered plus .100/.101). All 56 `as usize` sites carry .700. `.701` (4), `.702`, `.703`, `.704`, `.710`-`.716`, `.720` (3) are present. `DEV` ids are unique (no duplicate in DEVIATIONS.md).
- Test fidelity: TEST_F 41 upstream / 41 Rust (code lines, mirror `//|` excluded). EXPECT_EQ 160/160, EXPECT_NE 8/8, EXPECT_TRUE 4/4, EXPECT_FALSE 2/2, ASSERT_EQ 2/2. Nothing weakened.
- SAFETY: count-unsafe reports 79 unsafe / 79 SAFETY (test) and 14 unsafe / 15 SAFETY (module), no MISSING.
- No new finding from the fixes.

## Residuals

1. **Cosmetic (F-4 not complete).** DEVIATIONS.md locators are still stale for the test DEVs .200-.205, .300 (cites 2449, tags at 2478/2480), .400-.406, .500-.506, .600-.605, .701 (cites 4391, tags at 4477/4586/4693/4794) and .710-.716. Off by 2 to 100 lines. Tags are present and correct, so this is a bookkeeping fix only. RF4e-1 claimed "every locator refreshed"; that is not accurate for these ids.
2. **Note (unverified).** The raw-pointer pattern in the 32 tests (one `&mut` to the Wishlist, then shared `med` reads and Cell writes) is not checked under Miri. It is consistent with D-075(e) on paper. A Miri run of the wishlist tests would settle the Stacked Borrows question; not run here.
3. Accepted COORD: C1, C2, F-5 (see RF4e-1-applied.md); C3, C4 notes only.

## Evidence

- CI: `CI PASSED` (ci-logs/ci-run-p2w4-4e-final.log). count-unsafe TOTAL unsafe=1923 SAFETY=1919.
- count-stubs: 5 stub files, 311 forward-stub items (unchanged scope).
- cargo test --workspace: 511 passed, 0 failed, 9 ignored (ci-logs/cargo-test-p2w4-4e-final.log).
- pass-compare over the same 33 ported upstream files as RF4e-1: 334 expected / 334 passed / 0 failed / 0 missing / 7 extra. Identical to the RF4e-1 log (ci-logs/pass-compare-p2w4-4e-final.log). peer-mgr-wishlist-test.cc 41/41.
- line-check: `OK crates/libtransmission/src/peer_mgr_wishlist.rs (2 sections, 740 lines)`, `OK crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs (1 sections, 2625 lines)`; exit 0.
