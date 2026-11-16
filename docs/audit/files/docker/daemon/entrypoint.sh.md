# docker/daemon/entrypoint.sh
lines: 111 | unsafe: 0

## BUG?
- docker/daemon/entrypoint.sh:63-64 — `set_key` passes the raw value (including the RPC password written at L108) to jq as `--arg v`, so it is visible in the process argument list while jq runs.
- docker/daemon/entrypoint.sh:95-99 — type validation covers only boolean and number keys; array, object and null-typed keys skip the check, and a malformed value is written silently via the `fromjson` fallback at L62.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- docker/daemon/entrypoint.sh:82-101 — env-override `for` loop, about 7 branch points, nesting depth 3 (for, if/case, case).
- docker/daemon/entrypoint.sh:55-69 — `set_key`, about 4 branch points (case arms, two `||` error exits).

## REWRITE?
no — A shell entrypoint is the right tool here; only the argv exposure of secrets is worth fixing (e.g. pass values via stdin or an env var read by jq).
