# crates/tr-wildmat-sys/build.rs
lines: 40 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- crates/tr-wildmat-sys/build.rs:12,22 — `sources` and `headers` are single-element arrays fed through loops that build a one-line wrapper; direct calls would do (KISS).
- crates/tr-wildmat-sys/build.rs:12-20 — the compile loop repeats crates/tr-libb64-sys/build.rs:12-20 and the skeleton in crates/tr-dht-sys/build.rs; a shared helper would dedupe it, optional.

## COMPLEXITY
- none

## REWRITE?
no — minimal build script for one C file.
