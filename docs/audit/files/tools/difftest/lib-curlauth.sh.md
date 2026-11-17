# tools/difftest/lib-curlauth.sh
lines: 27 | unsafe: 0

## BUG?
- tools/difftest/lib-curlauth.sh:13 — the stub server is started and then only `sleep 1` is waited on; a failed bind at L11 is not detected, and the `transmission-remote` call at L14 then runs against nothing or a stale server.
- tools/difftest/lib-curlauth.sh:21-26 — the probe writes and runs fixed `/tmp/u9a-curlauth.c` and `/tmp/u9a-curlauth`; two concurrent runs overwrite each other's source and binary.
- tools/difftest/lib-curlauth.sh:26-27 — the `cc ... && /tmp/u9a-curlauth > c-value.txt` result is never checked; if `cc` fails, the script still prints `done` and exits 0, and the missing CURLAUTH_ANY value surfaces only later.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/difftest/lib-curlauth.sh:10-19 — the start/sleep/kill/wait loop repeats the server block in tools/difftest/lib-remote.sh:5-9 and 142-143.

## COMPLEXITY
- none (single flat loop, one conditional at L26).

## REWRITE?
no — a short shell driver; fix the unchecked probe result and the fixed temp paths in place.
