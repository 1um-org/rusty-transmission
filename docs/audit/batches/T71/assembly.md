# T71 assembly task (COORD 71 rulings applied)

Inputs: parts/g1.md .. parts/g8.md, parts/wishlist.md (same dir). Worktree: /Users/amartins/Desktop/1um/rusty-transmission/target/wt/T71 (branch T71). BASE tag port-1to1-baseline (31c323be), HEAD port 17f79ca0.

## COORD rulings (apply them; they override the part files)
- D-7700: g3 A#1 file_test.rs FileTest.fileTruncate: sub b -> sub d (the closed-descriptor scenario is no longer exercised; cite D-1650, DISKIO-B17). A dropped scenario is d even when a row exists.
- D-7701: g4 rpc_test.rs idAsync, tagAsyncLegacy, NotificationAsync: C -> A sub a (unbounded future.get() -> recv_timeout(60 s) is a bound added, a strengthening, not a finding). g4 totals become U 69 / C 57 / A 6.
- D-7702: g1 reading accepted: any changed EXPECT/ASSERT line, even one where only the access path changed, is A.a (conservative). The handshake send-loop assert counts as b on its BUG-06 DECISIONS.md row (find the exact D- id with grep and cite it).
- D-7703: g6 bitfield_test.rs Bitfield.bitwiseAnd stays c (a stricter assert with no row; the user's rule is about unrecorded changes in either direction).
- D-7704: observation, not a test finding: RW-14 (75849437) removed the upstream `//|` C++ comment lines from the baseline file peer_mgr_wishlist_test.rs (parts/wishlist.md). Under D-695 the original line above belongs to the 1:1 form; the OWNER decides whether PORT-02 or a new HK item restores them.

## Totals (COORD-computed; check them against the parts and state any difference)
Tests at BASE: 752 = g1 42 + g2 69 + g3 105 + g4 132 + g5 113 + g6 175 + g7 73 (incl. tools/rpcdiff/selftest.py 13) + wishlist 41 + the 2 shim/global.rs tests (g8).
U 458 / C 234 / A 58 / R 2 (both also C or A, so overlap) / X 2. V66 counted 776 G0 names: the difference is macro-generated instances (INSTANTIATE/TEST_P cases) and binary-level naming; say so in one line.
Findings: c 1 (bitfield bitwiseAnd), d 2 (fileTruncate; wishlist run_n 1000 -> 3 under Miri only, D-6530), X 2 (global.rs, g8 drafts a deviation row for each), R 2 (no action: assertions kept). Total findings: 5 (c+d 3, X 2).

## Output 1: docs/audit/batches/T71/test-audit.md
Sections: `## Scope` (refs, method, workers' part files by path, rulings D-7700..D-7704) ; `## Counts per file and class` (one row per file from every part's Counts table, with g4 and g3 adjusted per the rulings, then a total row) ; `## A hunks by sub-class` (counts a/b/c/d per part, then a total) ; `## Findings (c, d)` (full list: file:line HEAD (BASE), test, commit, sub, old -> new, row id) ; `## Removed and renamed (item 4)` (the 4 tests from g8: what each asserted, does the behaviour still exist, proposal; copy the draft deviation text) ; `## Observations` (D-7704; g8 side note on stale "stays a shim::Global" comments at tests/dht_test.rs:962 and :1337; bc9a760f is the removal commit on port, 82379136 an orphan copy).

## Output 2: HK-20 entry in docs/audit/PLAN-units-hk.md
Insert after the HK-19 section (before `### UNS-00`), same style as HK-18/HK-19 (read them). Title `### HK-20 Baseline test audit, tag port-1to1-baseline vs port (D-698)`. Bullets: What, Where (test-audit.md), Status: audit done in T71 (D-7705); restores and fixes are code units. Then sub-items HK-20a.. one per finding group, each with its file, the proposed action and its holder from /Users/amartins/Desktop/1um/rusty-transmission/handover/schedule-3.md ("File holders" lines ~73-76 and the cell lines ~185-195; a file no one holds: "free"):
- HK-20a shim/global.rs tests (2 X): deviation rows (drafts in test-audit.md), or restore against the successor if g8 says possible. Holder of the successor files.
- HK-20b file_test.rs fileTruncate closed-fd scenario (d): restore the closed-descriptor case without the fd-reuse race, or a deviation row. Holder of tests/file_test.rs.
- HK-20c peer_mgr_wishlist_test.rs Miri run_n 3 (d, D-6530): keep with a deviation row naming it, or restore 1000 under Miri if time allows. Holder.
- HK-20d bitfield_test.rs bitwiseAnd (c): a record row for the stricter assert, or revert to the baseline line. Holder (A63 holds tests/bitfield_test.rs per schedule-3).
- HK-20e (observation D-7704) wishlist `//|` lines: OWNER ruling.
Touch only the lines you add; do not edit other units' lines.

## Output 3: DECISIONS.md
Append, at the end of the file in the worktree, one line each for D-7700..D-7705 in the style of the D-76xx lines (`- D-77xx (audit, 2026-11-19, COORD 71): **summary.** detail`). D-7705 = HK-20 audit result: the totals, findings 5, file path, HK-20a..e added.

## Rules
Write only those three files. No commit (the COORD commits). No co-author line or Anthropic signature anywhere. Never push, no force, no hard reset, no deletes, no locks. A permission denial is reported, never worked around. Report max 5 lines: status, files, totals as written, any count difference you found against the parts.
