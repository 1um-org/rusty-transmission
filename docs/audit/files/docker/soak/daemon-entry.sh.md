# docker/soak/daemon-entry.sh
lines: 16 | unsafe: 0

## BUG?
- docker/soak/daemon-entry.sh:16 — the fallback `${DAEMON_TIMEOUT:-30000}` is 30000 seconds (about 8.3 h), an odd default for a safety net; scripts/soak.sh:20 always sets DAEMON_TIMEOUT, so the fallback only matters when the compose file is run by hand.
- docker/soak/daemon-entry.sh:16 — `--log-level=info` is hard-coded, while the swarm and u11 entry scripts take the level from an env var.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none

## REWRITE?
no — Small entry script; the open questions are the timeout unit and the hard-coded log level.
