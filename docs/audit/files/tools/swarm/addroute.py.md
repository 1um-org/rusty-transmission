# tools/swarm/addroute.py
lines: 31 | unsafe: 0

## BUG?
- tools/swarm/addroute.py:28-31 — on -17 (EEXIST) the script still prints "default route via ... installed"; if a different default route already exists, the message reports a route that is not the one in place.
- tools/swarm/addroute.py:27 — `resp[16:20]` assumes a complete NLMSG_ERROR reply; a short or empty `resp` raises an unhandled struct.error instead of reaching the errno message at line 29.
- tools/swarm/addroute.py:17 — `socket.gethostbyname(host)` failure raises an unhandled gaierror traceback; the script never prints a clear error for an unresolvable host.

## UNSAFE
- none (stdlib socket and struct only; no ctypes).

## RUSTIFY
- tools/swarm/addroute.py:19-22 — rtmsg, rtattr and nlmsghdr are packed by hand with magic numbers (254, 3, 1, 8, 5); named constants next to each field would make the layout checkable. The stdlib has no netlink helper, so the hand packing stays.

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none (straight-line script with two branches).

## REWRITE?
no — 31 lines of direct netlink calls; the issues are error-reporting only.
