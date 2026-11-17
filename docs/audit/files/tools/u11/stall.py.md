# tools/u11/stall.py
lines: 365 | unsafe: 0

## BUG?
- tools/u11/stall.py:107-111 — `maxgap` is only updated when progress changes, so the no-progress gap that ends with the run's completion (break at line 102) is never counted in the RUN-OK `maxgap` figure.
- tools/u11/stall.py:164-166 — `t = d.get(ih)` may return None, and `t["corrupt_ever"]` then raises TypeError before the torrent is removed at line 171, leaving it on the leecher.
- tools/u11/stall.py:186 — the chaos RNG is seeded with `int(time.time())`, so the sequence of chaos actions is not reproducible between runs.
- tools/u11/stall.py:247-249 — if `sd.action` at line 249 (or the sleep) fails after the stop at line 247, the seeder's torrent stays stopped for the rest of the run; there is no try/finally.
- tools/u11/stall.py:273-275 — the same stop/start gap: a failure between the stop and start leaves the seeder's torrent stopped.
- tools/u11/stall.py:277-279 — `sd.remove(ih, False)` followed by `sd.add(...)` (line 279) leaves the seeder without the torrent if the add fails, and the returned ih is discarded.
- tools/u11/stall.py:292-299 — if an action fails after `d.add` (line 292), the side torrent is never removed from the leecher, so it keeps consuming bandwidth and distorts later measurements.

## UNSAFE
- none

## RUSTIFY
- tools/u11/stall.py:33-40, 178-179 — module-level mutable globals (CNT, SEEDERS, LEECH, PAY, NOISE, SAMPLES, PAY_IH, DEADLINE, stop, lock) are shared by the worker threads; a context object passed to the workers would be clearer.
- tools/u11/stall.py:119, 150, 156, 159 — `json.dump(..., open(..., "w"))` opens files without a `with` block, so they close only when the reference drops.

## DRY / YAGNI / KISS
- tools/u11/stall.py:119, 150, 156, 159 — the same `json.dump(stall_info, open("/out/%s-stall-%s-%d.json" ...))` line appears four times; a `save_stall()` helper would replace all four.
- tools/u11/stall.py:116-117, 128-130, 153-154, 191-192, 195-196, 198-199 — the `with lock: CNT[...] += 1` pattern repeats six times; a `bump(key)` helper would replace them.
- tools/u11/stall.py:85 — `wall0` is assigned and never used (YAGNI).
- tools/u11/stall.py:95 — `run_log_off` is assigned and never used (YAGNI).

## COMPLEXITY
- tools/u11/stall.py:83 — `one_run()` has roughly 25 branches, with nesting depth 5 at lines 143-149 (inside 126-150, inside the loop at 96).
- tools/u11/stall.py:304 — `main()` has roughly 14 branches, mostly the chaos-thread selection (lines 340-350).

## REWRITE?
no — a reproducer driver whose logic is sound in intent; fix the listed bugs and dedupe in place rather than rewrite.
