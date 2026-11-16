# scripts/upstream-watch.py
lines: 488 | unsafe: 0

## BUG?
- scripts/upstream-watch.py:190-191 — `//|` markers are recorded for whichever section `cur` points to, even after that section's code has ended (no end is set until the next `//@ upstream:` marker), so stray `//|` lines later in the file inflate that section's marker count and feed the hunk mapping.
- scripts/upstream-watch.py:248-251 — `md_cell` escapes `|` before truncating to 80 characters, so the cut can leave a lone backslash before the `...` suffix (harmless in a table, but the escaped text no longer matches the limit).
- scripts/upstream-watch.py:433 — notes are written into a Markdown table cell without escaping `|`; a note containing a pipe would break the row.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- scripts/upstream-watch.py:220-235 — `hunk_range_old` and `hunk_range_new` are identical apart from the field names; one helper taking (start, count) would do.
- scripts/upstream-watch.py:257-484 — `main()` builds the record list, the hunk mapping, the Markdown, the CSV and the summary in one function; the Markdown and CSV writers could be separate functions.

## COMPLEXITY
- scripts/upstream-watch.py:257-484 — `main`, about 35 branch points (for/if chains over records, rows and sections), nesting depth 3.
- scripts/upstream-watch.py:125-160 — `parse_hunks`, about 8 branch points, nesting depth 3.
- scripts/upstream-watch.py:83-97 — `classify`, about 6 branch points.

## REWRITE?
no — Stdlib-only tool that works; split `main` into helpers and fix the marker attribution at L190-191.
