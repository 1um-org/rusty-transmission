# docker/dev/Dockerfile
lines: 29 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- docker/dev/Dockerfile:4-9,12-14,25-27 — three separate `apt-get update ... rm -rf /var/lib/apt/lists/*` layers could be one RUN.
- docker/dev/Dockerfile:11-14 — locale-generation block is duplicated in docker/reference/Dockerfile:28-31.

## COMPLEXITY
- none

## REWRITE?
no — Plain dev image definition; only the repeated apt layers are cosmetic.
