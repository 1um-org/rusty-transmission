# scripts/docker-smoke.sh
lines: 351 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- scripts/docker-smoke.sh:214 — `bounded()` duplicates scripts/docker-ci.sh:27; scripts/docker-smoke.sh:274 inlines the same perl alarm instead of calling it.
- scripts/docker-smoke.sh:148-150,175-178,226-228,240-242,299-302,332-334 — the "run detached, wait_healthy, logs_tail, fail or die" sequence is repeated six times; one helper would do.

## COMPLEXITY
- none

## REWRITE?
no — Long linear CI script; the repeated container start-and-wait block is the only structural item.
