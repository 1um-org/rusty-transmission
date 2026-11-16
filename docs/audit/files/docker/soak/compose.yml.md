# docker/soak/compose.yml
lines: 119 | unsafe: 0

## BUG?
- docker/soak/compose.yml:39,48,54,74,98 — `${DAEMON_TIMEOUT}`, `${SAMPLER_TIMEOUT}` and `${SOAK_TIMEOUT}` have no default; an unset value yields an empty argument to `timeout` and the container fails at start.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- docker/soak/compose.yml:48-49,54-55,60-61,66-67 — the four daemon services repeat the same environment and volume lists; the volume list could be an anchor.
- docker/soak/compose.yml:69-92 — the four sampler services repeat the same entrypoint shape; could be a template anchor.

## COMPLEXITY
- none

## REWRITE?
no — Declarative compose file; only repetition and missing defaults to tidy.
