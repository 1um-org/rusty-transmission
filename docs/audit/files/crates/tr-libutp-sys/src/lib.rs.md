# crates/tr-libutp-sys/src/lib.rs
lines: 13 | unsafe: 0

## BUG?
- none — the hand-declared length 3 matches utp.h:60-62 and utp_api.cpp:51-55, and the test's index UTP_ETIMEDOUT (2) is in range.

## UNSAFE
- crates/tr-libutp-sys/src/lib.rs:11-13 — FFI-required — hand-declared `extern` static whose length the compiler cannot check against the C definition.

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none

## REWRITE?
no — the hand-written extern is the documented workaround (R-P3, D-080).
