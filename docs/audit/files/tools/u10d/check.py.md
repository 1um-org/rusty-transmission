# tools/u10d/check.py
lines: 14 | unsafe: 0

## BUG?
- tools/u10d/check.py:6 — `line.split()` must yield exactly six fields; a short or extra-field line raises an unhandled ValueError and aborts the whole check instead of being reported.
- tools/u10d/check.py:13-14 — with empty stdin the script prints `checked 0 cases, 0 mismatches` and exits 0, so a failed `u10d-wide emit` pipeline passes the check.
- tools/u10d/check.py:8 — `pow(base, exp, mod)` raises ValueError when `mod` is 0, so an emitted case with a zero modulus crashes the check.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/u10d/check.py:6 — `b` and `e` are unpacked and never used (YAGNI).

## COMPLEXITY
- none

## REWRITE?
no — a 14-line checker; fix the three items in place.
