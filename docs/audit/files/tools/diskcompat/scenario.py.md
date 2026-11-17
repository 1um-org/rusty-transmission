# tools/diskcompat/scenario.py
lines: 225 | unsafe: 0

## BUG?
- tools/diskcompat/scenario.py:221 — `return 0` is returned even when rpc.call recorded failures (lines 217-220 only print them), so the wrapper sees success for a failed populate or views run.
- tools/diskcompat/scenario.py:154-155 — when torrent_add fails, ids.get returns None and the following torrent_set calls are sent with `ids: [None]`; combined with line 221 the run continues and reports success.
- tools/diskcompat/scenario.py:72 and 207 — the Daemon created with `timeout=60` in Rpc.__init__ is discarded at line 207 (`rpc.dm = dm`, built at line 202 with the default timeout), so the intended 60 s timeout never applies.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/diskcompat/scenario.py:118-119 and 186-187 — the same session_set loop is written twice (SESSION_NONDEFAULT and SESSION_LAST); a helper `set_session(dict)` keeps the required order.
- tools/diskcompat/scenario.py:70-96 — Rpc.call repeats the 409 session-id handshake also present in tools/realtorrent/rt_driver.py:97-116 and tools/realtorrent/smoke_http.py:61-86.
- tools/diskcompat/scenario.py:150-151 — the duplicate torrent_add is a second, differently shaped call beside the add() helper at 123-128; kept on purpose, noted only.

## COMPLEXITY
- populate, lines 116-190: about 6 branch points and a 75-line body of sequential calls; low cyclomatic complexity, long.
- main, lines 193-221: about 8 branch points, nesting depth 2.

## REWRITE?
no — a linear scenario script; fix the exit status and the None-id propagation, nothing structural.
