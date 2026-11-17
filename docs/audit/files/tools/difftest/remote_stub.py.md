# tools/difftest/remote_stub.py
lines: 244 | unsafe: 0

## BUG?
- tools/difftest/remote_stub.py:199-202 — the bare `except Exception` turns a malformed request body into `req = {}`, so the stub answers as if the request were valid and the test cannot see the client's malformed-JSON error.
- tools/difftest/remote_stub.py:232-233 — a method not handled by the if/elif chain (L206-232) falls through with `out = {}` and is answered with `"result": "success"`; an unimplemented RPC looks like a success.
- tools/difftest/remote_stub.py:215 — when `ids` is a string such as `recently-active`, the stub returns every torrent instead of the selector's result; the canned answer diverges from upstream RPC semantics without any signal.

## UNSAFE
- none

## RUSTIFY
- tools/difftest/remote_stub.py:14,25,49,57,62,166 — a module-level `random.Random` is consumed across builders (torrent generation, SESSION update), so output depends on call order; pass an explicit RNG instance into the builders.
- tools/difftest/remote_stub.py:206-232 — the method dispatch is an if/elif chain over string names; a dict of handler functions is the idiomatic form.
- tools/difftest/remote_stub.py:12-13 — `sys.argv` is indexed with no argument-count check, and `log = open(logfile, "w")` is a module-level handle never closed.
- tools/difftest/remote_stub.py:14 — `{"typical": 1, ...}[profile]` raises a bare KeyError on an unknown profile; argparse with `choices` gives a usage error.

## DRY / YAGNI / KISS
- tools/difftest/remote_stub.py:19-63 — five near-identical `if profile == ...: return [...][i % len]` helpers (sizes_for, ratio_for, eta_for, speed_for, pct_for) repeat the same pattern; a table keyed by profile would remove the repetition.
- tools/difftest/remote_stub.py:71 — `n` is assigned and never used.
- tools/difftest/remote_stub.py:133 — the dict key `"recheckProgress"` is repeated (also at L113); the duplicate is harmless now but a later edit can make the two values diverge.
- tools/difftest/remote_stub.py:178 — `COUNT` (10/18/12 per profile) duplicates the hard-coded N values in tools/difftest/lib-remote.sh:13; the two must be kept in sync by hand.

## COMPLEXITY
- tools/difftest/remote_stub.py:do_POST (L188-241) — about 11 branch points (session check, JSON try/except, if/elif chain of 9 methods, the ids selector, `tag` check), nesting depth 3.
- tools/difftest/remote_stub.py:torrent (L70-150) — one long dict literal with about 6 conditional expressions and no nested control flow; long but flat.

## REWRITE?
no — a flat test fixture; the bare except, the silent success fall-through and the duplicate key are fixed in place.
