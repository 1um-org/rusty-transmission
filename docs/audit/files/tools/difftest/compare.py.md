# tools/difftest/compare.py
lines: 141 | unsafe: 0

## BUG?
- tools/difftest/compare.py:63 — `rb['ERRMSG'][0]` raises KeyError when only ERRMSG differs and the Rust record has no ERRMSG field, aborting the whole comparison.
- tools/difftest/compare.py:64-65 — `rb['ERRCODE'][0]` raises KeyError when both sides are ERR and the Rust record lacks ERRCODE.
- tools/difftest/compare.py:91 — `sys.argv.index('--examples') + 1` raises IndexError when `--examples` is the last argument with no value.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/difftest/compare.py:74,76,130,132 — input files are reopened (without closing) to measure and print sizes instead of being read once; line 74 reads the whole file for every sort key.
- tools/difftest/compare.py:60 and :79 — the same field-difference test `ra.get(k) != (rb or {}).get(k)` is written twice.

## COMPLEXITY
- tools/difftest/compare.py:40-87 — `compare_variant`: nested loops and conditionals up to depth 4 with about 8 branches.
- tools/difftest/compare.py:90-136 — `main`: about 6 branches, including the debug-profile section.

## REWRITE?
no — the comparison is correct for the normal case; fix the three KeyError/IndexError guards and the re-reads in place.
