# tools/realtorrent/smoke_http.py
lines: 101 | unsafe: 0

## BUG?
- tools/realtorrent/smoke_http.py:23-26 — get catches only urllib HTTPError; a URLError or timeout (daemon not up yet) escapes cmd_webui (called at lines 38 and 50) as a traceback, so the expected "FAIL <msg>" line is never printed.
- tools/realtorrent/smoke_http.py:70-77 — cmd_rpc does not catch connection errors around urlopen, so an unreachable daemon exits with a traceback and no `HTTP <code>` line; callers cannot tell "down" from "wrong status".
- tools/realtorrent/smoke_http.py:80-85 — a 200 response whose body is not JSON raises at json.loads (line 80) with a traceback instead of returning 1 with a message.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/realtorrent/smoke_http.py:61-77 — the 409 session-id handshake repeats tools/realtorrent/rt_driver.py:97-116 and tools/diskcompat/scenario.py:70-96.
- tools/realtorrent/smoke_http.py:21-26 — `get` is a second urllib wrapper beside rt_driver.py:132-134 (http_get), which lacks the HTTPError handling; one shared helper would do.
- tools/realtorrent/smoke_http.py:41-45 and 53-57 — the try/read reference file/ok() pattern is written twice; a helper covers both.

## COMPLEXITY
- cmd_rpc, lines 61-86: about 9 branch points, nesting depth 3 (for, try/except, if).
- cmd_webui, lines 29-58: about 6 branch points, nesting depth 2.

## REWRITE?
no — small probe script; add the error handling above and share the handshake helper.
