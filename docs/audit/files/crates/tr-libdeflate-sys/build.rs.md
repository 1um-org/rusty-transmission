# crates/tr-libdeflate-sys/build.rs
lines: 76 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- crates/tr-libdeflate-sys/build.rs:66 — TEST-ONLY: `libdeflate_crc32` is allowlisted only for the smoke test (comment at line 65), and only crates/tr-libdeflate-sys/tests/link.rs calls it.

## COMPLEXITY
- none

## REWRITE?
no — the source list mirrors upstream's CMake LIB_SOURCES.
