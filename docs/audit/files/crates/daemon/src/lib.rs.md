# crates/daemon/src/lib.rs
lines: 34 | unsafe: 0

## BUG?
- crates/daemon/src/lib.rs:34 — `pub mod daemon_posix;` is compiled unconditionally, but the module calls `libc::signalfd` (daemon_posix.rs:146) with no cfg gate, so this crate root assumes a signalfd-capable target.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- crates/daemon/src/lib.rs:3 — crate-wide `dead_code`, `unused_variables` and `unused_imports` allows hide unused items from the compiler, which defeats dead-code review.
- crates/daemon/src/lib.rs:25 — `unsafe_op_in_unsafe_fn` is allowed crate-wide, which hides missing `unsafe` blocks inside `unsafe fn` bodies.

## COMPLEXITY
- none

## REWRITE?
no — a 34-line crate root; only the blanket lint allows need trimming.
