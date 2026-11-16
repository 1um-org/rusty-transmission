# docker/swarm/compose.u8.yml
lines: 32 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- docker/swarm/compose.u8.yml:13-26 — the same `daemon-entry.u8.sh` bind mount is repeated four times; could live once in `x-u8`.
- docker/swarm/compose.u8.yml:27-32 — driver mounts the same named volumes again at /cfg/<daemon>, while docker/swarm/compose.yml:121-124 already mounts them at /cfgs/<daemon> (two paths for one volume).

## COMPLEXITY
- none

## REWRITE?
no — Compose override; the duplicate mount paths are worth a look, otherwise fine.
