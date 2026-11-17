# tools/difftest/curlauth_server.py
lines: 56 | unsafe: 0

## BUG?
- tools/difftest/curlauth_server.py:24 — `auth.split()[0]` raises IndexError when the Authorization header is non-empty but whitespace-only (truthy, but `split()` returns an empty list); the handler dies without writing a response.
- tools/difftest/curlauth_server.py:9-10,28-29 — MODE and the other argv values are not validated; an unknown MODE raises KeyError on the first request (L29), after the port is already bound, so the caller only sees a dropped connection.
- tools/difftest/curlauth_server.py:28 — a Basic or Digest scheme is accepted without checking the credentials, so a client sending a wrong `user:pass` still gets 200; the test only checks the scheme name, not the auth itself.

## UNSAFE
- none

## RUSTIFY
- tools/difftest/curlauth_server.py:28-29 — the mode string is rebuilt into a dict of booleans on every request; parsing MODE once at startup into a small set of cases is the idiomatic form.
- tools/difftest/curlauth_server.py:10 — `log = open(logfile, "w")` is a module-level handle that is never closed.

## DRY / YAGNI / KISS
- tools/difftest/curlauth_server.py:38-40 and 49-51 — the `Content-Length` / `end_headers()` / `wfile.write` sequence is written twice; one helper for the response would remove it.
- tools/difftest/curlauth_server.py:32-37 — three separate `if mode in ...` blocks build the WWW-Authenticate headers; one mapping from mode to challenge list would be simpler.

## COMPLEXITY
- tools/difftest/curlauth_server.py:_handle (L19-51) — about 8 branch points, nesting depth 2; low.

## REWRITE?
no — a small stand-in server; the IndexError on whitespace-only auth and the unchecked MODE are fixed in place.
