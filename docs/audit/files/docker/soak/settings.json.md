# docker/soak/settings.json
lines: 67 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- docker/soak/settings.json:1-67 — near-identical to docker/swarm/settings.json; they differ only at L25-26 (peer limits 240/60 vs 200/50) and L29 (pex-enabled true vs false).

## COMPLEXITY
- none

## REWRITE?
no — Static JSON settings; the duplication is the only issue.
