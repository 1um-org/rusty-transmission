# scripts/difftest-peer.sh
lines: 78 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- scripts/difftest-peer.sh:57 — the batch-size function is stored as a string and re-expanded at L61-65 and L69-74; the mode list is split twice (L63, L71).
- scripts/difftest-peer.sh:7-32 — argument parsing duplicates scripts/difftest-lib.sh:14-21 and scripts/difftest-parsers.sh:17-24.

## COMPLEXITY
- scripts/difftest-peer.sh:21-32 — argument `case` loop with 7 arms; no nesting.

## REWRITE?
no — Orchestration script; repeated boilerplate is the only item.
