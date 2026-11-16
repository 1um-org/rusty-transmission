# scripts/asan-leaks.py
lines: 80 | unsafe: 0

## BUG?
- scripts/asan-leaks.py:52 — `and False` makes the `intentional-static` branch unreachable, so that class is never reported.
- scripts/asan-leaks.py:66 — `open(p, errors='replace').read()` leaves file handles open until exit (minor).

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- scripts/asan-leaks.py:11 — regex `FR` is defined and never used.
- scripts/asan-leaks.py:52-53 — dead branch (see BUG? above); remove or implement.

## COMPLEXITY
- scripts/asan-leaks.py:45-63 — `classify`, about 9 branch points, nesting depth 2.

## REWRITE?
no — Small offline report tool; only the dead branch and unused regex to clean up.
