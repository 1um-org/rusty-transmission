# crates/libtransmission/src/tr_assert.rs
lines: 98 | unsafe: 0

## BUG?
- crates/libtransmission/src/tr_assert.rs:18 — assertions are gated on `#[cfg(debug_assertions)]`, while the upstream gate at :11 is `!defined(NDEBUG) || defined(TR_FORCE_ASSERTIONS)`; the `TR_FORCE_ASSERTIONS` opt-in has no Rust equivalent, so assertions cannot be forced on in release builds.
- crates/libtransmission/src/tr_assert.rs:35 and :58 — the debug `TR_ASSERT_MSG` arm accepts exactly `($x:expr, $message:expr)` while the release arm accepts `($x:expr, $($args:tt)*)`; a call with extra arguments compiles in release but fails in debug.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/tr_assert.rs:24-62 — C-style uppercase macro names (`TR_ASSERT!`, `TR_ASSERT_MSG!`); the std `debug_assert!` family is the idiomatic check, though the file/line/abort reporting would need to be kept.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tr_assert.rs:24-62 — each macro is defined twice under opposite `#[cfg]` gates with duplicated `#[macro_export]`; a single macro branching on `cfg!(debug_assertions)` would remove the duplicated boilerplate.
- crates/libtransmission/src/tr_assert.rs:18-19 — `use crate::tr_macros::*;` is gated on debug and only needed by the debug build; harmless but worth a note.

## COMPLEXITY
- none (single `if` in each macro; `tr_assert_report` is straight-line).

## REWRITE?
no — the file is 98 lines of macro plumbing that matches the C++ intent; only the gate and the `TR_ASSERT_MSG` arm signature need alignment.
