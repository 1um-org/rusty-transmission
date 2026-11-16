# scripts/count-stubs.sh
lines: 14 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- scripts/count-stubs.sh:12 — the crates walk (find, sort, target exclusion) duplicates the walk in scripts/count-unsafe.sh:13-17.

## COMPLEXITY
- none

## REWRITE?
no — Small report script; exit 0 is documented (L3-4).
