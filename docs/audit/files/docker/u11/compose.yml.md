# docker/u11/compose.yml
lines: 100 | unsafe: 0

## BUG?
- docker/u11/compose.yml:7 — `cap_add: [NET_ADMIN]` sits in x-common, so tracker and driver (L17, L53) also get NET_ADMIN although only the daemons run addroute.py.
- docker/u11/compose.yml:28,33,38,42,46,50,80,81 — `${LOGS}`, `${RS_BIN}` and `${OUT}` have no default; an empty value gives an invalid bind-mount spec (`:/rt:ro`).

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- docker/u11/compose.yml:28-50 — the three volume entries (u11, u11s/settings.json, u11s/addroute.py) are repeated on all six daemon services; an anchor would remove them.
- docker/u11/compose.yml:41,45,49 — the environment lines of rsl2-rsl4 repeat rsl1's (L37) exactly.

## COMPLEXITY
- none

## REWRITE?
no — Declarative compose file; least-privilege cap_add placement and repetition are the only items.
