# tools/difftest/lib-remote.sh
lines: 146 | unsafe: 0

## BUG?
- tools/difftest/lib-remote.sh:4-5 — `BIN=$1` and `OUT=$2` are not validated; an empty BIN makes every `run` call target `/transmission-remote`, which fails with rc=127 for every case, and the script still reaches `echo done` (L146).
- tools/difftest/lib-remote.sh:14-16 — the stub server is started in the background and `sleep 1` is the only readiness wait; if the port is still held or the stub is slow, the first `run` calls hit nothing and no error is recorded.
- tools/difftest/lib-remote.sh:142-143 — the server is killed and waited after the loop, but a bind failure at L14 is never detected, so a port collision produces outputs that look valid but were not produced by the stub.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/difftest/lib-remote.sh:13 — the per-profile N values (10, 18, 12) duplicate tools/difftest/remote_stub.py:178 and must be kept in sync by hand.
- tools/difftest/lib-remote.sh:5-9,142-143 — the start/sleep/kill/wait server block is repeated in tools/difftest/lib-curlauth.sh:11-17 and in both repro scripts.
- tools/difftest/lib-remote.sh:30-137 — about 130 near-identical `run` lines; the id-based cases (L40-49) show the pattern, and the fixed list could be grouped into arrays, though the explicit list is the test's readable record.

## COMPLEXITY
- tools/difftest/lib-remote.sh:12-145 — outer profile loop with an inner id loop (L40); about 3 control-flow points, nesting depth 2; low.

## REWRITE?
no — a flat shell driver; fix the unchecked inputs and the readiness wait in place.
