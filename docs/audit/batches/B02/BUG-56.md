# B02 BUG-56: swarm lab servers (HK12-B1..B6)

Worktree: target/wt/B02-BUG-56 (branch B02-BUG-56 from port ec145a3). Worker: track A, unit-level checks only (D-626).

## Changes (file:line, after edit)
- HK12-B1 `tools/swarm/dhtlab.py:~127` (non-dict `a` rejected), `:~145` (port check), `:~190` (`run()` wraps `handle`, counts `handler_error`), COUNT key `handler_error` at `:33-34`.
- HK12-B2 `tools/swarm/dhtlab.py:~65` (`n < 0 or j+1+n > len(b)` raises ValueError).
- HK12-B3 `tools/swarm/tracker.py:~221-226` (new map built locally, `ALLOW.clear()/update()` under `LOCK`).
- HK12-B4 `tools/swarm/ut_udp.py` `MODE_KINDS` and `ap.error` after `parse_args`.
- HK12-B5 `tools/swarm/ut_udp.py` `start_dead_tracker()` / `DEAD_TRACKER` (module reference kept).
- HK12-B6 `tools/swarm/webseed.py:~121` (`if not chunk: log short read; break`).

## Evidence (acceptance, host python3 3.14.4; checks in scratchpad, not committed)
- Before (base): `ci-logs/gr-B02-BUG-56-before.log`. b1: lab thread dies with AttributeError, ping gets NO REPLY. b2: `bdecode(b'l-3:e')` hangs (TimeoutError after 3 s). b4: `slow-conect:5` passes, reaches `/etc/hosts` write. b5: dead-tracker port is FREE right after the bare expression. b6: handler spins, 1000 of 5000 bytes, no log line.
- After: `ci-logs/gr-B02-BUG-56-after.log`. b1: bad packets do not kill the thread, ping `b'r'`, get_peers `b'r'`. b2: `ValueError: bad string length` at once. b4: `rc=2`, "unknown --mode". b5: port HELD (`Address already in use`). b6: `short read: sent 1000 of 5000` logged, handler returns.
- b3 (race): NOT reproduced in either state (0 handler errors in about 3000 to 5500 announces with a toggling allow list). The fix is by inspection (the read at the filter and the rebuild now happen under `LOCK`); no deterministic check was found.
- `python3 -m py_compile` on dhtlab.py, tracker.py, ut_udp.py, webseed.py: OK.
- devcheck: `python3 -I tools/devcheck/devcheck.py .` reports findings 1495 (all `e-locator`), identical on base ec145a3 (checked with stash). Pre-existing; fixed by BUG-59 (HK12-B23 splitlines). Log: `ci-logs/devcheck-B02-BUG-56.log`.

## Batch gates named by this unit (run by the COORD for the batch, not by the worker; D-626)
Form: `PROJ=swA scripts/swarm.sh <SCENARIO>` (one fresh stack per scenario; log `ci-logs/swarm-p4-<scenario>.log`). Run in this order:
- `PROJ=swA scripts/swarm.sh u7-dht-rs-to-ref u7-dht-ref-to-rs` (HK12-B1, B2: dhtlab.py)
- `PROJ=swA scripts/swarm.sh u7-dht-ref-to-ref u7-dht-rs-to-rs` (the two DHT controls)
- `PROJ=swA scripts/swarm.sh u7-trk-rs-to-ref u7-trk-ref-to-rs u7-trk-ref-to-ref u7-trk-rs-to-rs` (HK12-B3: tracker.py `/admin/set`)
- `PROJ=swA scripts/swarm.sh tracker-smoke tracker-smoke-utp` (tracker.py)
- webseed (HK12-B6): `PROJ=swA scripts/swarm.sh u7-ws-rs u7-ws-ref` (web seed; the short-read path only runs if the served file shrinks, so this is a regression run, not a proof)
- UT (HK12-B4, B5): `PROJ=swA tools/swarm/ut_udp.sh normal` (both kinds ref and rs; logs `ci-logs/ut-udp-normal-ref.log`, `ci-logs/ut-udp-normal-rs.log`). Needs docker; not run by the worker.
- Worker-side only (done): `python3 -m py_compile` on the 4 files; before/after checks above.

## Record rows added
- DECISIONS.md D-1411. No DEVIATIONS, UPSTREAM_BUGS or LEDGER rows (scripts only, D-1406).
