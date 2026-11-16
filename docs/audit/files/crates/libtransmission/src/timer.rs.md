# crates/libtransmission/src/timer.rs
lines: 165 | unsafe: 0

## BUG?
- crates/libtransmission/src/timer.rs:115 — `callback.unwrap()` defers the null check to fire time, so a None C-style callback passes `set_callback__2` (line 113) and panics only when the timer fires; upstream takes a non-null `CStyleCallback` by type.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/timer.rs:86 — `Option<fn(*mut c_void)>` plus a raw `void*` user_data is the C-style callback pair; the boxed `FnMut` already accepted by `set_callback` (line 95) makes this pair unnecessary (removable-with-refactor, once the C-style overload is dropped).
- crates/libtransmission/src/timer.rs:150,153,158 — `TimerMaker::create` returns `Option<Box<dyn Timer>>` and the two wrappers `unwrap()` it; returning `Box<dyn Timer>` directly removes the unwraps and the implied null case.

## DRY / YAGNI / KISS
- crates/libtransmission/src/timer.rs:99,100 — `interval()` and `is_repeating()` have no caller in production or tests (only the impl in timer_ev.rs:220 defines them), so they are unused trait methods.
- crates/libtransmission/src/timer.rs:86,113,156 — the C-style overloads (`Timer__CStyleCallback`, `set_callback__2`, `create__3`) have no caller outside this file, so they are unused.
- crates/libtransmission/src/timer.rs:101,113,151 — overload-suffix names (`start__2`, `set_callback__2`, `create__2`, `create__3`) are translation artifacts; distinct names would read more plainly.

## COMPLEXITY
- none

## REWRITE?
no — This is a small trait mirror of the C++ interface and already uses boxed closures; the only real issues are the nullable C-style path and the unused overloads.
