# tools/swarm/tracker.py
lines: 348 | unsafe: 0

## BUG?
- tools/swarm/tracker.py:114-115 — `ip in ALLOW` then `ALLOW[ip]` are read without LOCK, while the admin handler at L222 calls `ALLOW.clear()` outside LOCK; a concurrent `/admin/set?allow=` between the two lines raises KeyError and that announce gets no reply.
- tools/swarm/tracker.py:215-217 and 220-225 — `int(v)` / `float(v)` on a malformed admin value raises ValueError with no handler; keys earlier in the same request are already applied (partial update) and the client gets no response.
- tools/swarm/tracker.py:248-252 — port and counters are accepted without range checks; a port above 65535 is stored at L105 and later makes `struct.pack(">H", port)` at L167 raise `struct.error`, which `except OSError` (L168) does not catch, so every compact announce for that swarm that returns this peer gets no reply.
- tools/swarm/tracker.py:168-169 — `except OSError: pass` silently drops non-IPv4 peers from compact replies, so those peers are never reported to clients.
- tools/swarm/tracker.py:318-322 — a UDP scrape with zero info-hashes goes through `do_scrape`, which treats an empty list as "all swarms" (L130-131); BEP 15 expects no entries, so the reply diverges from the spec.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/swarm/tracker.py:187-191 and 270-274 — the "count error, log, send error reply" sequence is duplicated between the HTTP `fail` and the UDP `error` methods.
- tools/swarm/tracker.py:58-72 — `bencode` is reimplemented in tools/swarm/dhtlab.py:70-82 (separate containers, so duplication is tolerated; note only).

## COMPLEXITY
- tools/swarm/tracker.py:276 `UdpHandler.handle` — about 16 branches, nesting 3 (action dispatch, connection-id check, IPv4 decode).
- tools/swarm/tracker.py:193 `Handler.do_GET` — about 12 branches, nesting 3 (path dispatch, admin key loop, allow parse).
- tools/swarm/tracker.py:230 `Handler.announce` — about 9 branches.

## REWRITE?
no — a small, single-purpose test tracker; the fixes above are local (validate inputs, take LOCK around ALLOW reads, catch admin parse errors).
