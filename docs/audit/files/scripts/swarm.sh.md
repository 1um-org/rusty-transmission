# scripts/swarm.sh
lines: 96 | unsafe: 0

## BUG?
- scripts/swarm.sh:93-96 — the RESULT status line is printed but never parsed; pass or fail is decided only by the driver exit code (L80, L92), so a driver that exits 0 after reporting `status=FAIL` passes.
- scripts/swarm.sh:89-92 — the missing-RESULT check runs only when rc is non-zero; a zero-exit run with no RESULT line is accepted.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- scripts/swarm.sh:30,35 — the compose command array is built twice (once at top level, again in set_compose).
- scripts/swarm.sh:82,86 — the same five-service list is written twice.

## COMPLEXITY
- scripts/swarm.sh:55-95 — per-scenario loop, about 8 branch points, nesting depth 3.

## REWRITE?
no — Shell orchestrator; the result-parsing gap is the real item.
