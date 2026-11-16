# scripts/difftest-lib.sh
lines: 67 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- scripts/difftest-lib.sh:7-24 — argument parsing and root/ref/dev setup duplicate scripts/difftest-parsers.sh:10-30 and scripts/difftest-peer.sh:10-39.
- scripts/difftest-lib.sh:45-57 — the C++ and Rust per-mode loops are written inline with escaped `\$` inside double-quoted docker commands; a helper script would be simpler.

## COMPLEXITY
- none

## REWRITE?
no — Orchestration script; the duplicated boilerplate across the three difftest scripts is the item to tidy.
