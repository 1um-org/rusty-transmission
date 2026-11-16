# scripts/ci-inner.sh
lines: 72 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- scripts/ci-inner.sh:33-41 — translated-file discovery loop, about 3 branch points (find prune, grep, while).

## REWRITE?
no — Straight-line CI steps with `set -euo pipefail`; nothing to change.
