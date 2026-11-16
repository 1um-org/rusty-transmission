# crates/libtransmission/src/tests/timer_test.rs
lines: 674 | unsafe: 13

## BUG?
- crates/libtransmission/src/tests/timer_test.rs:181,217,253,301,352,408,464,539,590,641 — the boxed callbacks hold raw pointers to test locals (`called`, `n_calls`) that are declared after `timer`, so they drop first; this is sound only if the timer's drop cancels pending events before returning.

## UNSAFE
- crates/libtransmission/src/tests/timer_test.rs:48 — FFI-required — `event_base_new()` is the libevent C constructor.
- crates/libtransmission/src/tests/timer_test.rs:181,217,253,301,352,408,464,539,590,641 — removable-with-refactor (share `called`/`n_calls` with the callback as `Rc<Cell<bool>>` / `Rc<Cell<usize>>` instead of raw `*mut` to test locals) — raw-pointer writes exist only to mutate state from a `'static` boxed closure.
- crates/libtransmission/src/tests/timer_test.rs:368,424 — removable-with-refactor (pass `&mut timer` into the `test` closure as an argument, or share it via `Rc<RefCell<Option<Box<dyn Timer>>>>`) — raw `*mut` to the `timer` local is only needed because the closure captures it.

## RUSTIFY
- crates/libtransmission/src/tests/timer_test.rs:81,192,228,270,320,370,426,483,503 — `waitFor__3` carries a C++ overload-resolution suffix; expose a single `waitFor` with a default-timeout variant.
- crates/libtransmission/src/tests/timer_test.rs:58,137 — a null pointer wrapped in `evhelpers::evbase_unique_ptr` is used as the "no base" sentinel; `Option<evbase_unique_ptr>` expresses that directly.
- crates/libtransmission/src/tests/timer_test.rs:187,223,262,310,312,473,475,495,546,597,648 — `const` names are CamelCase (`Interval`, `DesiredLoops`) carried over from `static constexpr`; Rust consts use SCREAMING_SNAKE_CASE.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/timer_test.rs:42,55,68,78,91,110,120 — every method sits in its own `impl TimerTest {}` block, a translation artifact; one impl block suffices.
- crates/libtransmission/src/tests/timer_test.rs:68,78,91,110,120 — TEST-ONLY: `AsMSec`, `sleepMsec`, `expectTime`, `expectInterval`, `currentTime` are fixture helpers with no production caller; kept, not removed.
- crates/libtransmission/src/tests/timer_test.rs:154,166,202,238,286,337,393,449,524,575,626 — the identical "make timer, EXPECT_TRUE(is_some)" prologue is repeated in 11 tests; one helper covers it.
- crates/libtransmission/src/tests/timer_test.rs:178,214,250,298,349,405,461,536,587,638 — each test re-implements the same counter-callback setup (flag/counter, raw pointer, `move` closure, `set_callback`); one shared helper returning the shared cell removes this and the raw pointers.
- crates/libtransmission/src/tests/timer_test.rs:361,417 — the `test` closure is duplicated verbatim between the two DISABLED restart tests.

## COMPLEXITY
- none

## REWRITE?
no — the file is a faithful, flat translation; the fixes are local (shared callback cell, shared prologue, one impl block).
