# tools/difftest/gen_lib_cases.py
lines: 400 | unsafe: 0

## BUG?
- tools/difftest/gen_lib_cases.py:139 — `return [...][:max(n, len(cases))]` never truncates, because the bound is always at least `len(cases)`; the `--count` value is ignored for the clients corpus.
- tools/difftest/gen_lib_cases.py:161 — same no-op slice `[:max(n, len(cases))]` in `gen_addr`, so `--count` is ignored for the addr corpus.
- tools/difftest/gen_lib_cases.py:98 — if the clients source file cannot be read, the function silently falls back to a hard-coded 11-prefix list instead of failing, so the clients corpus can quietly differ from upstream.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/difftest/gen_lib_cases.py:8 — `import math` is never used.
- tools/difftest/gen_lib_cases.py:116-120 — five near-identical `cases.append((pad(...), 80))` lines differ only in their byte pattern; a small helper or loop would cover them.

## COMPLEXITY
- tools/difftest/gen_lib_cases.py:60-91 — `gen_values`: four nested loops (base, e, mult, d) plus a range check and a sampling loop, roughly 8 branches.

## REWRITE?
no — the generators are plain deterministic Python; only the no-op slices (lines 139, 161) need a fix.
