# scripts/real-torrent.sh
lines: 298 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- scripts/real-torrent.sh:202-204 — the reference seeder start (mkdir cfg, copy settings, exec transmission-daemon) repeats scripts/real-torrent.sh:265-267 for the leecher run; one helper would do.
- scripts/real-torrent.sh:200,248-249 — settings generation via host_py is written twice in the same pattern.

## COMPLEXITY
- scripts/real-torrent.sh:244-284 — `run_impl`, about 8 branch points, nesting depth 2.

## REWRITE?
no — Long but linear acceptance script with consistent cleanup and verdict handling.
