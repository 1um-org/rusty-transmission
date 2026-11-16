# docker/swarm/compose.yml
lines: 141 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- docker/swarm/compose.yml:49-82 — ref1, ref2, rs1, rs2 each repeat the same three bind mounts (settings.json, daemon-entry.sh, addroute.py); an anchor would remove 12 lines.
- docker/swarm/compose.yml:121-124 — driver mounts each daemon's /cfg a second time at /cfgs/<daemon> (see docker/swarm/compose.u8.yml:27-32).

## COMPLEXITY
- none

## REWRITE?
no — Declarative compose file; repetition only.
