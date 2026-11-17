# tools/swarm/scen_u8.py
lines: 1041 | unsafe: 0

## BUG?
- tools/swarm/scen_u8.py:956 — the blocklist URL is built from `socket.gethostbyname(socket.gethostname())`; in some containers the hostname resolves to 127.0.1.1, so the daemon under test fetches the list from loopback, and the check at line 978 fails for a reason unrelated to the implementation.
- tools/swarm/scen_u8.py:1031-1035 — the comment says an update that adds the peer while connected "drops the connection", but the step only records `size_after_second_update`; peer disconnection is never checked, so the scenario does not test what its comment claims.

## UNSAFE
- none

## RUSTIFY
- tools/swarm/scen_u8.py:959-965 — module-level mutable dict `_BL` is a global singleton for the HTTP server; passing it through the `sw` object would remove the hidden global state.
- tools/swarm/scen_u8.py:634 — `sorted(range(3), key=...)` indexes parallel lists; zipping labels with positions is the direct form.

## DRY / YAGNI / KISS
- tools/swarm/scen_u8.py:187 — `peer_leech(self, P, deadline=120, top=None, ren=())` never uses `top` or `ren`; drop them.
- tools/swarm/scen_u8.py:571 — `monitor(..., want_all_done=True)`: the parameter is never read.
- tools/swarm/scen_u8.py:378-380 — the `isinstance(e.err, dict)` guard is repeated three times in one expression; extract one helper.
- tools/swarm/scen_u8.py:450 — `piece = 262144` duplicates `piece_kib=256` in PAYLOADS (line 32); derive it from the payload.
- tools/swarm/scen_u8.py:290-291 — `t = c.wait_settled(d, ih)` is overwritten on the next line; the first assignment is unused.
- tools/swarm/scen_u8.py:511 — `f.startswith(ih[:16]) or ih[:16] in f`; the `startswith` is subsumed by `in`.
- tools/swarm/scen_u8.py:693 — `peers_connected` is fetched and never used.
- tools/swarm/scen_u8.py:780 — `_pd` is unpacked and never used.
- tools/swarm/scen_u8.py:316 — loop C/D calls `c.peer_seed(P, 1000)` each iteration, re-copying and re-adding the payload on the peer; seed once before the loop.
- tools/swarm/scen_u8.py:634 — `ordered_pos(d, ihs)` runs once per sort-key evaluation (three RPC round trips per element); compute it once.

## COMPLEXITY
- tools/swarm/scen_u8.py:501 `body_remove` — about 12 branches, nesting depth 3.
- tools/swarm/scen_u8.py:856 `body_watch` — about 12 branches, nesting depth 3 (for/if/try).
- tools/swarm/scen_u8.py:591 `body_queue` — about 10 branches across phases A to E.
- tools/swarm/scen_u8.py:209 `run_pair` — about 10 branches, try/finally inside a loop.
- tools/swarm/scen_u8.py:68 `verify_files` — about 8 branches.
- tools/swarm/scen_u8.py:962 `body_blocklist` — about 8 branches.
- tools/swarm/scen_u8.py:571 `monitor` — about 7 branches, nesting depth 3.

## REWRITE?
no — the Case / run_pair / body_* structure is sound for a scenario driver; the items above are local cleanups.
