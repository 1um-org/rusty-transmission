# crates/tr-libnatpmp-sys/build.rs
lines: 61 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- crates/tr-libnatpmp-sys/build.rs:21-22,41-42 — `ENABLE_STRNATPMPERR` and `NATPMP_STATICLIB` are defined twice (cc defines and clang args); derive both from one list.

## COMPLEXITY
- none

## REWRITE?
no — a faithful port of upstream's CMake target.
