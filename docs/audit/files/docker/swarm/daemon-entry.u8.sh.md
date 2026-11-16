# docker/swarm/daemon-entry.u8.sh
lines: 18 | unsafe: 0

## BUG?
- docker/swarm/daemon-entry.u8.sh:8 — `cp /swarm/settings.json /cfg/settings.json` runs unconditionally, so any settings the daemon saved (e.g. via RPC) are discarded on every container restart (restart: always in u8-watch); the header at L4 only promises that the overrides persist.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- docker/swarm/daemon-entry.u8.sh:6-8,17-18 — duplicates docker/swarm/daemon-entry.sh wholesale; one script with an `if [ -f /cfg/u8-overrides.json ]` block would do.

## COMPLEXITY
- none

## REWRITE?
no — Short script; the unconditional copy is the only logic point to confirm with the u8-watch scenario.
