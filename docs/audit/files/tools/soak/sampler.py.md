# tools/soak/sampler.py
lines: 126 | unsafe: 0

## BUG?
- tools/soak/sampler.py:118 — the `SAMPLE-NOW` mtime is snapshotted after `sample(rpc)` (L113), so a trigger the driver writes while a sample is in progress is never seen; the pre-shutdown sample then waits for the next period, while driver.py:761-762 sleeps only 8 s before `session_close`, so the final sample can land after the daemon exits.
- tools/soak/sampler.py:81-83 — if `fcntl.flock` fails, the `except OSError: pass` continues unlocked; two samplers that both observe `st_size == 0` at L84 can each write the header at L85, duplicating the header row in `samples.csv`.

## UNSAFE
- none

## RUSTIFY
- tools/soak/sampler.py:32, 36-37, 65, 93-94 — missing values use sentinels (`return 0` for "no pid", `-1` for unreadable stats, `[0, "", "", ...]` for RPC failure, `pid else (-1, -1, -1, -1, -1.0)`); `Optional` values with an explicit `None` would be clearer.
- tools/soak/sampler.py:71-74 — the sample row is a positional list of nine RPC values whose order must match the `HEADER` string at L19; a dict or named tuple would tie each value to its column.

## DRY / YAGNI / KISS
- tools/soak/sampler.py:19 and 71-74 — the column order is stated twice (the HEADER string and the list built in `rpc_stats`), with no check that they agree.
- tools/soak/sampler.py:112, 117-121 — the `/soak/DONE` and `/soak/SAMPLE-NOW` paths are repeated string literals that are also written by driver.py; a shared constant would prevent drift.

## COMPLEXITY
- none

## REWRITE?
no — a small, correct-looking sidecar; the trigger-snapshot race and the header-lock fallback can be fixed in place.
