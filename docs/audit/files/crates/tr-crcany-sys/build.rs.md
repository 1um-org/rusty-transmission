# crates/tr-crcany-sys/build.rs
lines: 40 | unsafe: 0

## BUG?
- crates/tr-crcany-sys/build.rs:27 — the wrapper header is built by quoting the absolute path inside `#include "..."`, which breaks if the path contains a double quote or a backslash; ordinary macOS and Linux paths are unaffected.

## UNSAFE
- none

## RUSTIFY
- crates/tr-crcany-sys/build.rs:26-28 — `format!` plus `push_str` builds the wrapper with a temporary allocation per header; `writeln!` into the `String` is the idiomatic form.

## DRY / YAGNI / KISS
- crates/tr-crcany-sys/build.rs:12-19,22-28 — `sources` and `headers` are one-element arrays walked by loops; a direct call is simpler until a second file is added.

## COMPLEXITY
- none

## REWRITE?
no — a 40-line build script with a single C source and one bindgen call.
