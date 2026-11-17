# tools/diskcompat/compare.py
lines: 495 | unsafe: 0

## BUG?
- tools/diskcompat/compare.py:297,380 — `a == b + 1` and `cb.get(k) + 2` raise TypeError when the key is absent from the "before" stats, so the stats check aborts the whole report instead of recording a FAIL row.
- tools/diskcompat/compare.py:404 — the label says peer_port is ignored, but diff_views (lines 262-269) only drops NORMALISE keys and VOLATILE_ALWAYS (lines 251-256), which do not contain peer_port; a strict session_get compare of two random-port daemons will report it as a difference.
- tools/diskcompat/compare.py:315-316 — `prep_view(...).d["result"].d["torrents"]` raises KeyError when a torrent_get response lacks `torrents`; only a missing views.json is guarded (lines 311-313), so one malformed view kills the report.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/diskcompat/compare.py:355-358,372-373,382 — the view_pair/stats call sets are repeated for each stage (B, C, cold cases); a helper taking the stage pair would remove the copies.
- tools/diskcompat/compare.py:353-354,370-371,392-394 — hand-built tree records duplicate what compare_trees (lines 204-218) already builds; the cold1 block at 388-394 re-implements compare_trees for one file.
- tools/diskcompat/compare.py:292-306 and 377-381 — the stats expectation logic (session_count +1 / +2, seconds_active >=) is written twice; one parameterised helper covers both.
- tools/diskcompat/compare.py:212-214 — data mode hashes both files inline, duplicating the sha256 use in the non-data path; minor.
- tools/diskcompat/compare.py:127-128 — `common` is computed at 127 and the key-order comparison at 128 recomputes the same filtered list; minor.
- tools/diskcompat/compare.py:224-226 — IdLegacy is a one-method shim whose canon returns its input; kept as the Differ interface, but it adds indirection.

## COMPLEXITY
- main, lines 321-425: about 45 branch points (if/for/conditional expressions), nesting depth 4 (for, if, for, if).
- write_report, lines 436-491: about 12 branch points, nesting depth 3.
- dwalk, lines 113-147: about 14 branch points, nesting depth 3.
- cmp_file, lines 157-192: about 10 branch points, nested try.

## REWRITE?
no — the comparison logic is sound; the issues are the duplicated stage blocks in main and the few unguarded lookups above.
