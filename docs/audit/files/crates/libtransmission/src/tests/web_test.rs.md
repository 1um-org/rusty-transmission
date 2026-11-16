# crates/libtransmission/src/tests/web_test.rs
lines: 209 | unsafe: 1

## BUG?
- crates/libtransmission/src/tests/web_test.rs:84 — if `func` panics before `promise.set_value()`, the helper thread dies unsignalled, so the watchdog waits the full StuckBudget (line 89) and aborts with a "did not finish" message instead of surfacing the panic as upstream's std::thread would (terminate at once).

## UNSAFE
- crates/libtransmission/src/tests/web_test.rs:83 — removable-with-refactor (`std::thread::scope` plus a channel with `recv_timeout`) — the raw `n_done` pointer and the `AssertSend` handoff (lines 78-82) exist only to lend a stack counter to a 'static thread; a scoped thread borrows it safely, and the parent keeps the timeout abort, so the deref goes away (the `Func` bound loses its `'static`).

## RUSTIFY
- crates/libtransmission/src/tests/web_test.rs:135,162 — the loop body is a manual `let mut i` counter with `while` and `wrapping_add` (lines 135-144 and 162-171); `for _ in 0..WebTest::Reps` is the idiomatic form.
- crates/libtransmission/src/tests/web_test.rs:66-85 — the hand-built promise/future pair plus `AssertSend` wrapper is a C++ promise idiom; a scoped thread with a channel is the Rust form (same refactor as the UNSAFE item).

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/web_test.rs:42,50,63 — `Reps`, `StuckBudget` and `runWithinBudget` sit in three separate `impl WebTest` blocks; one block is enough.
- crates/libtransmission/src/tests/web_test.rs:135-144,162-171 — the two identical create-in-a-loop bodies could share one helper taking the per-iteration operation.
- crates/libtransmission/src/tests/web_test.rs:208,209 — TEST-ONLY: `tr_web__Mediator__Default` (unit struct implementing the mediator trait) is used only by the tests in this file.

## COMPLEXITY
- none

## REWRITE?
no — The test translation is faithful and small; its only structural problems are the raw-pointer thread handoff and the manual loops, which are local fixes.
