# tools/difftest/cpp/build_lib.sh
lines: 21 | unsafe: 0

## BUG?
- tools/difftest/cpp/build_lib.sh:18 — `-Wl,--allow-multiple-definition` on the `consts_session` link silently masks duplicate-symbol clashes between `consts_session.cc` and `libtransmission.a`, so the wrong definition could be chosen without an error.

## UNSAFE
- none

## RUSTIFY
- tools/difftest/cpp/build_lib.sh:12-14,18-20 — two long compile-and-link command lines with hand-typed library lists; a build.rs or CMake target would hold them once.

## DRY / YAGNI / KISS
- tools/difftest/cpp/build_lib.sh:10-11 — `INC` and `DEFS` are byte-identical to tools/difftest/cpp/build.sh:10-11 (DEFS differs only by the leading `-DNDEBUG` placement at line 12).
- tools/difftest/cpp/build_lib.sh:13-14 and 19-20 — the same library link list appears twice in this file and once in tools/difftest/cpp/build.sh:22-23.

## COMPLEXITY
- none

## REWRITE?
no — this is the reference-build recipe for the replaced-library driver; only the shared flags and link list need consolidating, and the `--allow-multiple-definition` flag should be dropped or justified.
