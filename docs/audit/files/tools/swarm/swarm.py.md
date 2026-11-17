# tools/swarm/swarm.py
lines: 584 | unsafe: 0

## BUG?
- tools/swarm/swarm.py:499-500 — the seeder speed limit set at L409-410 is reset only inside `if not keep:` (L494), so with `keep=True` the limit stays on the seeder and leaks into later rounds of the scenario.
- tools/swarm/swarm.py:477 — `seen[d.name].get(s.ip, {})` uses `s.ip`, which is None unless `resolve()` ran (only `Swarm.wait_ready`, L343, calls it); the lookup then silently reports 0 bytes and no check fails.
- tools/swarm/swarm.py:459-463 — `d.get(...)` can return None (torrent vanished); L462-463 then index `t[...]` and raise an unhelpful TypeError instead of the intended check message.
- tools/swarm/swarm.py:287 — `open(self.torrent_path, "rb").read()` never closes the handle (leaked file object).

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/swarm/swarm.py:429,448-449 — `last_progress` is written on every poll but never read to decide anything (no stall check); it is dead bookkeeping.
- tools/swarm/swarm.py:259-260 — `Payload.rel_paths` has no caller anywhere in tools/ or docker/; it is dead code.
- tools/swarm/swarm.py:193 and 502-506 — the "remove directory or file" idiom is repeated (and duplicated in tools/swarm/scen_u7.py:254); one helper would serve both.

## COMPLEXITY
- tools/swarm/swarm.py:387 `transfer` — about 45 branches, nesting up to 5 (for / try / while / for / if); the single largest function in the file.
- tools/swarm/swarm.py:551 `main` — about 10 branches, nesting 3.

## REWRITE?
no — the driver is a working test tool; only `transfer()` would benefit from being split into install, poll, verify and cleanup helpers.
