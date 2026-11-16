# scripts/dev.sh
lines: 21 | unsafe: 0

## BUG?
- scripts/dev.sh:15-21 — the container runs as root (no `--user`), so files written into the bind-mounted repo (target/, ci-logs/) are root-owned on Linux hosts.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none

## REWRITE?
no — Thin docker run wrapper; the root-ownership point is the only item.
