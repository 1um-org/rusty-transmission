# crates/libtransmission/src/bin/subprocess-test.rs
lines: 39 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- crates/libtransmission/src/bin/subprocess-test.rs:3-28 — 14 crate-root `#![allow(...)]` attributes (including `clippy::all`, `clippy::pedantic`, `unused_must_use`) apply to the whole binary, hiding warnings in the included test program as well as in this shim.
- crates/libtransmission/src/bin/subprocess-test.rs:32-33 — `#[allow(clippy::deprecated_cfg_attr)]` and `#[cfg_attr(rustfmt, rustfmt::skip)]` on the `mod` declaration may be unnecessary for a bare `#[path]` include.

## COMPLEXITY
- none

## REWRITE?
no — a 39-line entry shim that includes the test program and calls its `main`; nothing to rewrite here.
