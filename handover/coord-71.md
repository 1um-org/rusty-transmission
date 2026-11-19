# COORD 71 handover (docs cell T71, HK-20 baseline test audit, 2026-11-19; D-7700..D-7705)

## State
Read-only audit of every test at tag `port-1to1-baseline` (31c323be) against `port` (17f79ca0). Result in `docs/audit/batches/T71/test-audit.md`; worker part files in `docs/audit/batches/T71/parts/` (g1..g8, wishlist); brief and rulings in `brief.md`, `assembly.md` beside them. No cargo or docker run; no code touched.

## Done
- 752 baseline tests: U 458, C 234, A 58, R 2 (overlap with C/A), X 2. V66's 776 counts macro instances and binary names.
- Findings 5: c 1 (bitfield_test bitwiseAnd, stricter assert with no row), d 2 (file_test fileTruncate closed-fd scenario dropped, D-1650; wishlist `run_n` 3 under Miri, D-6530), X 2 (shim/global.rs tests, D-6240; g8 proposes deviation rows, restore impossible: UnsafeGlobal gone, one test asserted unsound behaviour).
- peer_mgr_wishlist_test.rs full review (opus): 41 tests, all 176 baseline expectations still asserted; the 3824 deleted lines are `//|` C++ comments and observer forwarders removed by RW-14 (75849437).
- Renamed pair (curl link, gzip split): every assertion kept, no action.
- HK-20 + HK-20a..e in `docs/audit/PLAN-units-hk.md`; D-7700..D-7705 in DECISIONS.md.

## Next / for the OWNER
- Rule on HK-20e (D-7704): RW-14 removed the `//|` upstream lines from a baseline test file; under D-695 does PORT-02 or a new item restore them?
- HK-20a deviation rows (drafts in test-audit.md), HK-20b/c/d are code or record units; bitfield_test.rs is held by A63.
- Commit id: bc9a760f is the global.rs removal on port; 82379136 (cited in D-6240) is an orphan copy.
- Stale comments "stays a shim::Global" at tests/dht_test.rs:962 and :1337.

## Gotchas
- Classification reading (D-7702): any changed assert line is A.a even when only the access path changed; a stricter reading would move many g1 tests to C.
- Helper scripts by workers live in docs/audit/batches/T71/ (g4-extract.py, g6-map.py, wishlist-split.py, wishlist-norm.py); read-only git tools only.
- Disk: 78 GiB free at start; worktree target/wt/T71 (docs only, no build dir) removed and branch T71 deleted after landing.
