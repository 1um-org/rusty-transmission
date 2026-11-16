# docker/reference/Dockerfile
lines: 31 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- docker/reference/Dockerfile:28-31 — locale-generation block duplicates docker/dev/Dockerfile:11-14.

## COMPLEXITY
- none

## REWRITE?
no — Straight cmake build of the oracle; nothing to simplify beyond the duplicated locale layer.
