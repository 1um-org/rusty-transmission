# tools/difftest/compare_lib.py
lines: 321 | unsafe: 0

## BUG?
- tools/difftest/compare_lib.py:37-38 — `classify` labels any pct/values record pair containing nan/NaN as the explained `fmt-nan` class without checking the rest of the value, so a second difference in the same record is hidden.
- tools/difftest/compare_lib.py:39-41 — the clients branch classifies by the input prefix only (`case_hex.startswith(...)`) and never looks at the outputs, so every differing record for an M/Q/-WT peer id is filed under the explained `clients-equal_range` class and excluded from UNCLASSIFIED.
- tools/difftest/compare_lib.py:60 — `read_cases` returns `[]` when the cases file is missing (see `read_cases` at line 60), so a mode with no corpus is reported as 0 cases instead of as an error.
- tools/difftest/compare_lib.py:297-299 — the guard tests `fa` (the `.log`) but then reads `prog-ref/curlauth/<mode>.out` and `prog-rs/curlauth/<mode>.out`; a `.log` without its `.out` raises FileNotFoundError and the script exits before writing LOGFILE (line 321).

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/difftest/compare_lib.py:203-222 and :240-267 — `compare_tree` and `remote_compare` repeat the same normalise-and-compare logic over two directory trees.
- tools/difftest/compare_lib.py:192 — `open(path, "rb").read()` is never closed; use a `with` block.

## COMPLEXITY
- tools/difftest/compare_lib.py:240-267 — `remote_compare`: nested loops over stems and extensions with about 5 branches and depth 3.
- tools/difftest/compare_lib.py:80-310 — the module-level body mixes about ten report sections in one scope instead of functions, which makes each section's branching hard to follow.

## REWRITE?
no — it is a reporting script whose logic is correct apart from the masking classifier and the unguarded read; fix those in place.
