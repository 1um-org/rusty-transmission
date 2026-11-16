# crates/tr-libb64-sys/build.rs
lines: 49 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- crates/tr-libb64-sys/build.rs:12-20 — the compile loop and per-file rerun-if-changed match crates/tr-wildmat-sys/build.rs:12-20 and the skeleton in crates/tr-dht-sys/build.rs; a shared helper would dedupe it, optional.

## COMPLEXITY
- none

## REWRITE?
no — minimal build script mirroring upstream's CMake source list.
