# docker/swarm/settings.json
lines: 67 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- docker/swarm/settings.json:1-67 — near-identical to docker/soak/settings.json; differs at L25-26 (peer limits 200/50) and L29 (pex-enabled false).

## COMPLEXITY
- none

## REWRITE?
no — Static JSON settings; duplication with the soak file is the only issue.
