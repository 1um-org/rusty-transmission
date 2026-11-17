# tools/swarm/ut_udp.py
lines: 240 | unsafe: 0

## BUG?
- tools/swarm/ut_udp.py:64 — the mode string is not validated: a typo such as `slow-conect:5` gives kind matching no branch and silently runs as `normal`, so a wrong scenario reports as a normal-path result.
- tools/swarm/ut_udp.py:176 — `socket.socket(...).bind(("127.0.0.2", 6969))` drops the only reference at once, so CPython closes the socket and the "dead" tracker port is no longer held; the comment claims it is bound and silent, but datagrams to it now get ICMP port-unreachable instead.
- tools/swarm/ut_udp.py:192-197 — the RPC readiness loop swallows every exception and falls through after 60 tries without error; a daemon that never starts only shows up later as a failure at :200.
- tools/swarm/ut_udp.py:200-202 — `torrent-add` result is not checked against `result == "success"`; a failed add raises KeyError/TypeError at :202 and the run ends without a report.

## UNSAFE
- none

## RUSTIFY
- tools/swarm/ut_udp.py:40-42 — module-level globals `T0`, `EVENTS`, `LOCK` shared by `ev()`; pass a logger/collector value instead.
- tools/swarm/ut_udp.py:64-65, 88, 93, 98, 103, 108, 110, 114 — mode is a string split into kind and float arg, compared by string at each use; an enum with a typed argument would replace the repeated string compares.

## DRY / YAGNI / KISS
- tools/swarm/ut_udp.py:104 — `struct.pack(">II", 3, tid)` is built in both arms of the conditional; one error-reply builder would do.
- tools/swarm/ut_udp.py:120-129 — `bencode` is duplicated in tools/swarm/scen_u7.py:52-64 (same logic, sorted keys).

## COMPLEXITY
- tools/swarm/ut_udp.py:79-116 — `Tracker.run`, about 14 branches, nesting depth 4.
- tools/swarm/ut_udp.py:158-236 — `main`, about 10 branches, nesting depth 3.

## REWRITE?
no — a 240-line probe script; the items above are local fixes.
