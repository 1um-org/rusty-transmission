# tools/u10c/measure.py
lines: 88 | unsafe: 0

## BUG?
- tools/u10c/measure.py:19-22 — the `docker exec` return code is never checked, so a missing container gives empty stdout and `out.split("@@\n")[:4]` fails to unpack at line 22 with a ValueError.
- tools/u10c/measure.py:58-64 — with SECS=0 and no `--cmd`, neither break condition can fire, so the sampling loop never ends.
- tools/u10c/measure.py:67-71 — when the workload is still running at the end of a timed window, lines 68-69 neither wait for nor kill the subprocess, and its output is dropped.
- tools/u10c/measure.py:84 — the JSON write to the relative path `target/u10c/data/` raises FileNotFoundError if the directory is missing or the cwd differs, after the table has already been printed.

## UNSAFE
- none

## RUSTIFY
- tools/u10c/measure.py:84 — the file is written with `open(...).write(...)` and never closed explicitly; a `with` block is the idiomatic form.
- tools/u10c/measure.py:29-30 — `/proc` stat fields are picked by magic offsets (`f[11]`, `f[12]`); a named unpack would document which fields they are.

## DRY / YAGNI / KISS
- tools/u10c/measure.py:54, 60 — `{d: read(d) for d in D}` is repeated; a single helper would serve both.
- tools/u10c/measure.py:15 — `HZ = 100` is hard-coded and never checked against the kernel's clock-tick rate.

## COMPLEXITY
- tools/u10c/measure.py:40 — `main()` has roughly 12 branches, nesting depth 3 around the sampling loop (lines 58-64).

## REWRITE?
no — a small host-side meter; fix the bugs in place.
