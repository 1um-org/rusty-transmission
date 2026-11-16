# crates/utils/src/lib.rs
lines: 38 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- crates/utils/src/lib.rs:4-5,13 — crate-wide `dead_code`, `unused_variables`, `unused_imports` and `unused_unsafe` allows suppress the unused-code warnings this audit relies on, so unused items in `utils` compile silently.
- crates/utils/src/lib.rs:24 — `#![allow(clippy::all, clippy::pedantic, clippy::nursery)]` blanket-silences every clippy lint for the crate.
- crates/utils/src/lib.rs:31,33,35,37 — four identical `#[cfg_attr(rustfmt, rustfmt::skip)]` attributes on one-line `mod` declarations have no effect on a single-line item.

## COMPLEXITY
- none

## REWRITE?
no — a 38-line crate root with only module declarations and lint attributes; the only cleanup is the blanket lint allows.
