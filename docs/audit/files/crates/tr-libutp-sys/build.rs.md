# crates/tr-libutp-sys/build.rs
lines: 83 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- crates/tr-libutp-sys/build.rs:32-35,51 — the platform define (`WIN32` or `POSIX`) is chosen twice, once for cc and once for the bindgen clang arg; derive both from one value.

## COMPLEXITY
- none

## REWRITE?
no — a faithful port of upstream's CMake target with C++17 sources.
