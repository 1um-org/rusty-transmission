# crates/libtransmission/src/lib.rs
lines: 538 | unsafe: 0

## BUG?
- crates/libtransmission/src/lib.rs:28 — Crate-wide `#![allow(unused_must_use)]` silences the compiler warning for ignored `Result`/`#[must_use]` values in every module, so a dropped error compiles silently.
- crates/libtransmission/src/lib.rs:26 — Crate-wide `#![allow(unsafe_op_in_unsafe_fn)]` hides the requirement to wrap unsafe operations in explicit `unsafe` blocks inside `unsafe fn` bodies.

## UNSAFE
- none (the only `unsafe` tokens are lint names inside `allow(...)` at lines 14 and 26; there are no unsafe blocks, fns or impls).

## RUSTIFY
- none

## DRY / YAGNI / KISS
- crates/libtransmission/src/lib.rs:41-524 — Each of the ~90 module declarations repeats the same 4-line attribute stack (`allow(clippy::deprecated_cfg_attr)`, `cfg_attr(rustfmt, rustfmt::skip)`, `macro_use`); the stack is emitted by tools/gen-mods/gen_mods.py, so any cleanup belongs in the generator, not this file.
- crates/libtransmission/src/lib.rs:4-10 — Blanket `allow(dead_code, unused_variables, unused_imports, ...)` disables dead-code detection for the whole crate, which is why unused production code cannot be flagged by the compiler.
- crates/libtransmission/src/lib.rs:529 — `pub mod macro_probe_a;` is declared in the production module list; TEST-ONLY: its only caller is crates/libtransmission/src/tests/shim_demo.rs:108 (a macro-ordering probe). Not removed now; for the final dead-code unit.
- crates/libtransmission/src/lib.rs:534 — `pub mod macro_probe_b;` is declared in the production module list; TEST-ONLY: it exists only as the `#[macro_export]` partner of macro_probe_a (see crates/libtransmission/src/tests/shim_demo.rs:107-108). Not removed now; for the final dead-code unit.

## COMPLEXITY
- none (no function bodies in this file)

## REWRITE?
no — this is a generated module list and crate lint header; the only fixes are the lint-allow review at lines 26 and 28 and the generator-level attribute dedupe.
