# docker/reference/Dockerfile.dockerignore
lines: 5 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- docker/reference/Dockerfile.dockerignore:3 — `upstream/.git` is redundant with `**/.git` on L4.

## COMPLEXITY
- none

## REWRITE?
no — Tiny allow-list; only the redundant line noted above.
