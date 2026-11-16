# scripts/smoke-webui.sh
lines: 84 | unsafe: 0

## BUG?
- scripts/smoke-webui.sh:20-21 — `timeout 3000 cargo build ... || true` swallows build failures; the binary check at L25 then passes on stale binaries, so the smoke test can exercise an old build.
- scripts/smoke-webui.sh:27 — the `mktemp -d` directory and the daemon are not cleaned up on an early exit (no trap).
- scripts/smoke-webui.sh:74 — `$out` is interpolated into a single-quoted `bash -c` string, so output containing an apostrophe breaks the check.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none

## REWRITE?
no — Linear smoke script; the swallowed build failure is the item to fix.
