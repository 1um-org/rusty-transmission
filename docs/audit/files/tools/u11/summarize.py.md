# tools/u11/summarize.py
lines: 56 | unsafe: 0

## BUG?
- tools/u11/summarize.py:15-16 — `except Exception: continue` swallows every error from `load()`, including parse errors and truncated logs, so a broken project silently drops out of the table.
- tools/u11/summarize.py:35 — `load()` is called here without a try, so a missing u11x1, u11x2 or u11x5 driver log raises FileNotFoundError and the Mann-Whitney section crashes.

## UNSAFE
- none

## RUSTIFY
- tools/u11/summarize.py:8, 53 — log files are read with `open(...).read()` and never closed explicitly; a `with` block is the idiomatic form.
- tools/u11/summarize.py:4-5 — `os` is imported twice (`import os` on line 4 and again on line 5 as part of the import list).

## DRY / YAGNI / KISS
- tools/u11/summarize.py:6, 41 — `root` is computed twice with the same expression.
- tools/u11/summarize.py:9, 54 — both places parse the RUN-OK and STALL lines from the driver logs with near-identical regexes; one loader would serve both.
- tools/u11/summarize.py:9 — the second return value (the STALL count) is never used by its callers at lines 15 and 35 (YAGNI).
- tools/u11/summarize.py:28 — `for k in range(i,j): ranks.setdefault(allv[k][0],0)` has no effect and is dead code.

## COMPLEXITY
- none (`mwu()` has about 5 branches, maximum nesting depth 2)

## REWRITE?
no — a 56-line report script; fix the two bugs and remove the duplication in place.
