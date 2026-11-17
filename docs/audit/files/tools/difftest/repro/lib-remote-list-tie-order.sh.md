# tools/difftest/repro/lib-remote-list-tie-order.sh
lines: 9 | unsafe: 0

## BUG?
- tools/difftest/repro/lib-remote-list-tie-order.sh:5 — the stub is started on fixed port 19290 with a relative script path; if the port is taken, or the script is run from a directory other than the repo root, the `-l` run at L8 talks to the wrong server or fails, and the C++/Rust diff is meaningless.
- tools/difftest/repro/lib-remote-list-tie-order.sh:9 — `kill $srv` is not followed by `wait`, so the stub may still hold the port when the script returns.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none (straight-line script).

## REWRITE?
no — a 9-line repro; fix the port and wait handling in place if the repro is reused.
