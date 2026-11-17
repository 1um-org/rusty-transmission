# tools/swarm/webseed.py
lines: 149 | unsafe: 0

## BUG?
- tools/swarm/webseed.py:121-126 — the send loop `while left > 0` never ends if `f.read` returns b"" (file truncated after the size check at L82); the thread spins forever holding the socket, and `Payload.build` (tools/swarm/swarm.py:265) rewrites these files during a run.
- tools/swarm/webseed.py:118 and 82 — `open(full)` and `os.path.getsize(full)` can raise FileNotFoundError after the `isfile` check at L77; only BrokenPipe/ConnectionReset are caught (L129), so the handler dies and the client gets no response.
- tools/swarm/webseed.py:63-64 — `int(v)` / `float(v)` on a malformed `/_admin/set` value raises ValueError with no reply; earlier keys are already applied and CONFIG is written without LOCK. L64 also accepts arbitrary keys into CONFIG.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/swarm/webseed.py:100-104 — the 416 branch hand-writes the headers that `send_plain` (L43-49) already produces; MISC `bad_range` is bumped in two places (L89, L99).

## COMPLEXITY
- tools/swarm/webseed.py:54 `Handler.do_GET` — about 20 branches, nesting up to 5 (if / if / while / try / with).

## REWRITE?
no — a small lab file-server; the fixes are local (guard the read loop against b"", catch OSError on open, validate admin values).
