# tools/swarm/scen_u7.py
lines: 955 | unsafe: 0

## BUG?
- tools/swarm/scen_u7.py:89-92 — the info-hash is computed from a fresh bencode re-encoding of the decoded info dict (sorted keys, :92), not from the original info bytes; the assert at :91 compares the re-encoding with itself, so a .torrent with non-canonical key order gets a wrong `ih`.
- tools/swarm/scen_u7.py:233 — `len(names) if names is self.seeders else len(names)` has identical arms; the intended distinction in the tracker wait is lost.
- tools/swarm/scen_u7.py:254 — `shutil.rmtree` / `os.remove` on `os.path.join(d.dl, self.p.top)` with no guard; an empty or "." `p.top` makes the target the whole download directory, which is then deleted.
- tools/swarm/scen_u7.py:380-381 — `except Exception: pass` drops a failure to reset the seeder upload limit, so a seeder can stay throttled and skew later rounds without any report.
- tools/swarm/scen_u7.py:883 — `ctx.t0 = now()` is overwritten by `xfer` at :297 after `pre_leech` returns, so the assignment has no effect.
- tools/swarm/scen_u7.py:903-904 — `except Exception: pass` in the `dht_round` finally hides failures to disable DHT on the daemons.
- tools/swarm/scen_u7.py:940-943 — `pre` reads the loop variable `S` without default-argument binding (unlike `post` at :945); correct only because `xfer` calls it synchronously in the same iteration.
- tools/swarm/scen_u7.py:953-954 — in the `finally` of `u7_dht_daemons_only`, `session_set` has no try; an exception there replaces the original error, unlike the guarded version at :900-904.

## UNSAFE
- none

## RUSTIFY
- tools/swarm/scen_u7.py:28-64 — hand-rolled bencode/bdecode over untyped dict/list values, parsed by byte indexing; a typed metainfo structure or a bencode crate would replace it.
- tools/swarm/scen_u7.py:280, 315-326, 444, 502, 519 — `expect` ("complete"/"none"/"maybe") and `initiator` ("leecher"/"seeder") are strings compared at many sites; an enum would make the invalid values unrepresentable.
- tools/swarm/scen_u7.py:105-129 — payload catalogue is a global dict of lambdas keyed by string; a typed table would replace the string lookup at :135.

## DRY / YAGNI / KISS
- tools/swarm/scen_u7.py:23 — `SOURCES` is defined and never used in this file (dead constant).
- tools/swarm/scen_u7.py:52-64 — `bencode` duplicates tools/swarm/ut_udp.py:120-129.
- tools/swarm/scen_u7.py:425, 430, 435, 440 — the same four-payload list is repeated in four magnet scenarios.
- tools/swarm/scen_u7.py:665, 670, 675, 680 — the same four-tracker list is repeated in four tracker scenarios.
- tools/swarm/scen_u7.py:788 and 807 — the identical `ws_mixed` label string is duplicated.
- tools/swarm/scen_u7.py:406, 542, 620, 785, 804, 814 — `sw.baseline(utp=False)` setup is repeated in each matrix function.

## COMPLEXITY
- tools/swarm/scen_u7.py:280-384 — `xfer`, about 28 branches, nesting depth 4-5 (while, for, if); the largest function.
- tools/swarm/scen_u7.py:444-481 — `run_cells`, nested closure plus thread fan-out, about 8 branches.
- tools/swarm/scen_u7.py:523-538 — `enc_post`, about 6 branches.
- tools/swarm/scen_u7.py:599-616 — `tr_post`, about 5 branches.
- tools/swarm/scen_u7.py:756-777 — `ws_round.post`, about 6 branches.

## REWRITE?
no — a scenario catalogue; `xfer` could be split into helpers, but the file does not need a rewrite.
