# tools/difftest/lib-programs.sh
lines: 94 | unsafe: 0

## BUG?
- tools/difftest/lib-programs.sh:17 — `for d in $ASSETS` word-splits an unquoted variable, so any asset path containing a space (for example under a `$W` checkout location with spaces) is split into two non-existent directories and silently skipped.
- tools/difftest/lib-programs.sh:18 — `for f in "$d"/*.torrent` has no nullglob guard; a directory with no `.torrent` files passes the literal pattern to transmission-show, which records a spurious error case.
- tools/difftest/lib-programs.sh:59 — `run_create with-date` omits `--anonymize`, so the created torrent embeds the creation date and its bytes are time-dependent; a byte comparison of `with-date.torrent` between the C++ and Rust outputs can differ run to run.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/difftest/lib-programs.sh:36-40 and 65-70 — `run_create` and `run_edit` are two near-identical wrappers (redirect, capture rc) that differ only in the binary and the arguments; one helper would do.
- tools/difftest/lib-programs.sh:12,71-72 — asset paths are built twice (`$W/upstream/tests/utils/assets` and `$W/upstream/tests/libtransmission/assets`) in different variables.
- tools/difftest/lib-programs.sh:19 — the `i` counter (L19,27,31) only feeds one echo line; it is not needed for correctness.

## COMPLEXITY
- tools/difftest/lib-programs.sh:15-30 — three nested loops (asset dir, torrent, mode) with one conditional tag mapping (L23); about 3 control-flow points, nesting depth 3; low.

## REWRITE?
no — a flat differential driver; fix the word-splitting and glob handling in place.
