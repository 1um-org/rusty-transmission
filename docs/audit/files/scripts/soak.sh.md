# scripts/soak.sh
lines: 145 | unsafe: 0

## BUG?
- scripts/soak.sh:45 — `mkdir ... .keep` followed by `rm -rf` leaves no effect and the result is unchecked; the line reads as a writability probe but does not test anything.
- scripts/soak.sh:50,54,58,60 — uses BSD-only `date -r`, `stat -f` and `shasum`, so the script does not run on Linux hosts.
- scripts/soak.sh:20 — always sets DAEMON_TIMEOUT in seconds, so the `${DAEMON_TIMEOUT:-30000}` fallback in docker/soak/daemon-entry.sh:16 is never used when started through this script.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- scripts/soak.sh:16 — `SVCS` is assigned and never used.
- scripts/soak.sh:127-129 — container names are repeated from docker/soak/compose.yml container_name entries.

## COMPLEXITY
- scripts/soak.sh:25-71 — `cmd_start`, about 8 branch points, nesting depth 2.

## REWRITE?
no — Shell orchestrator; remove the dead variable and the no-op probe, and decide whether macOS-only tooling is intended.
