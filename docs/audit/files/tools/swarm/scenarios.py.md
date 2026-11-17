# tools/swarm/scenarios.py
lines: 115 | unsafe: 0

## BUG?
- tools/swarm/scenarios.py:42 — `payloads or DEFAULT_PAYLOADS` treats an explicitly passed empty list as "all defaults", so a caller asking for zero payloads silently runs the full default set.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/swarm/scenarios.py:78-95 — `limit-rs-seed`, `limit-ref-seed`, `limit-rs-rs` and `limit-rs-rs-light` repeat the same `matrix(...)` call with only the daemon names and the `light` flag changed; a small helper would shorten them. The scenarios themselves stay (narrowing tests are not removed).
- tools/swarm/scenarios.py:110-112 — `tracker-smoke-utp` is `tracker-smoke` with `utp=True`; a shared helper would avoid the repeated payload list.

## COMPLEXITY
- none (`matrix` has one loop and depth 2).

## REWRITE?
no — a flat catalogue of scenario definitions over one `matrix` helper; only minor duplication.
