# tools/difftest/cpp/build_peer.sh
lines: 15 | unsafe: 0 (shell script; no raw-memory code)

## BUG?
- tools/difftest/cpp/build_peer.sh:12 — `$DEFS $INC` are deliberately unquoted for word splitting; any value containing whitespace would split silently. No current value does, so this is latent only.
- tools/difftest/cpp/build_peer.sh:12-14 — the link line does not check that `$B/libtransmission/libtransmission.a` and the third-party `.a` files exist before `c++` runs; a missing archive fails late with a linker error. `set -e` does catch it, so this is a diagnostics issue rather than a silent failure.

## UNSAFE
- none

## RUSTIFY
- tools/difftest/cpp/build_peer.sh:7-14 — hard-coded `/opt/...` paths and a hand-maintained list of `-I`, `-isystem` and `.a` archives; the reference build (U0) could export these from one place (a generated flags file or `pkg-config`-style file) and this script would read it.

## DRY / YAGNI / KISS
- tools/difftest/cpp/build_peer.sh:10-11 — the include and define list is a copy of the U0 reference recipe (the comment at L4 points at `scripts/difftest-peer.sh`); two copies can drift. One source of truth is better.
- tools/difftest/cpp/build_peer.sh:10 — `-I/opt/transmission-src` and `-isystem /opt/transmission-src/...` repeat the same prefix about eight times.
- tools/difftest/cpp/build_peer.sh:13-14 — `$B/third-party/...` archive paths repeat the `$B/third-party/<name>.bld/pfx/lib` pattern; a loop or variable per library would shorten it.

## COMPLEXITY
- none

## REWRITE?
no — a 15-line build script for one driver; keep it, and only de-duplicate the flag list if the U0 recipe is changed.
