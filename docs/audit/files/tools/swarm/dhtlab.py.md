# tools/swarm/dhtlab.py
lines: 215 | unsafe: 0

## BUG?
- tools/swarm/dhtlab.py:126-127 — `a = msg.get(b"a", {})` is used as a dict without a type check; if the packet's `a` is a bencoded string or list, `a.get` raises AttributeError outside any try, and `run()` (L184) has no try around `handle()`, so the lab's main loop exits and all virtual DHT nodes stop.
- tools/swarm/dhtlab.py:163 and 166-167 — `port = a.get(b"port", addr[1])` is not validated; a bytes or out-of-range value is stored (L166), then `struct.pack(">H", port)` at L147 or the `%d` format at L167 raises (struct.error / TypeError) and the same uncaught path kills run(), as in L126 above.
- tools/swarm/dhtlab.py:65-67 — the string length `n = int(b[i:j])` is not checked for negative values; a negative length returns an index below `i`, so the cursor moves backwards inside list and dict parsing (L54-63) with no guard.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/swarm/dhtlab.py:70-82 — `bencode` duplicates tools/swarm/tracker.py:58-72 (separate processes; note only).

## COMPLEXITY
- tools/swarm/dhtlab.py:116 `Lab.handle` — about 18 branches, nesting 3 (decode try, query dispatch, token check, announce store).
- tools/swarm/dhtlab.py:46 `bdecode` — about 8 branches, recursive.

## REWRITE?
no — a small lab stub; the fixes are local (wrap `handle()` in a try in `run()`, validate `a`, `port` and string lengths).
