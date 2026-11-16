# docker/swarm/daemon-entry.sh
lines: 11 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- docker/swarm/daemon-entry.sh:1-11 — near-identical to docker/swarm/daemon-entry.u8.sh; the u8 script adds only the override merge block.

## COMPLEXITY
- none

## REWRITE?
no — Eleven-line entry script; fine as is apart from the duplicate with the u8 variant.
