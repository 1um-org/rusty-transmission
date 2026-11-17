# tools/difftest/repro/lib-remote-zero-length-file.sh
lines: 9 | unsafe: 0

## BUG?
- tools/difftest/repro/lib-remote-zero-length-file.sh:5 — the stub is started on fixed port 19291 with a relative script path and no bind or path check; a port collision or a run from outside the repo root makes the `-t 1 -f` run at L8 hit the wrong server or fail silently.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none (straight-line script).

## REWRITE?
no — a 9-line repro; the `-t 1` target matches the edge profile's first torrent (remote_stub.py:21-22), so the logic is consistent with the stub.
