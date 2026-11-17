# tools/difftest/cpp/build.sh
lines: 24 | unsafe: 0

## BUG?
- tools/difftest/cpp/build.sh:21 — `driver.cc` is compiled without `-DNDEBUG`, while `build_lib.sh` line 12 and the `variant-json.cc` compile at line 17 use it; the flag sets differ from the reference build (low confidence, possible assert-behavior divergence).
- tools/difftest/cpp/build.sh:21 — `$EXTRA_OBJ` and `$OUT` are expanded unquoted in the compile line; a path containing spaces would be word-split (low).

## UNSAFE
- none

## RUSTIFY
- tools/difftest/cpp/build.sh:10-11 — about 30 hard-coded `-I`/`-isystem` paths and a long `DEFS` string typed by hand; a build.rs or CMake target would hold the list once.
- tools/difftest/cpp/build.sh:21-23 — one long compile-and-link command with the library list written out inline; a build script with a typed library list would replace it.

## DRY / YAGNI / KISS
- tools/difftest/cpp/build.sh:10-11 — `INC` and `DEFS` are byte-identical to tools/difftest/cpp/build_lib.sh:10-11.
- tools/difftest/cpp/build.sh:22-23 — the link-library list is repeated in tools/difftest/cpp/build_lib.sh:13-14 and 19-20 (three copies in total).

## COMPLEXITY
- none

## REWRITE?
no — this is the reference-build recipe for the C++ oracle; only consolidating the shared flags and link list is worthwhile.
