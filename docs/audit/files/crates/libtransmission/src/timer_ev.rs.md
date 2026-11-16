# crates/libtransmission/src/timer_ev.rs
lines: 418 | unsafe: 8

## BUG?
- crates/libtransmission/src/timer_ev.rs:133 — the `event_new` result is never null-checked, so a failed allocation leaves `evtimer_` null and later `event_del`/`event_add`/`event_assign` dereference it (the C++ original at line 372 is equally unchecked).
- crates/libtransmission/src/timer_ev.rs:169 — the `event_del` return value is ignored, a lost error (the C++ original does the same).
- crates/libtransmission/src/timer_ev.rs:201,204 — the `event_add` return value is discarded, so `is_running_ = true` is set even when libevent failed to register the event.
- crates/libtransmission/src/timer_ev.rs:198 — `set_interval` (lines 230-231) only asserts positivity for repeating timers, so a non-repeating negative interval yields a negative `tv_usec` passed unchecked to `event_add`.
- crates/libtransmission/src/timer_ev.rs:348 — `unwrap()` on `callback_` runs inside the `extern "C"` `onTimer` (332-334); in release, where `TR_ASSERT` is a no-op, a `None` callback panics across the C boundary and aborts, while the C++ original (345-347) throws `bad_function_call`.
- crates/libtransmission/src/timer_ev.rs:312 — `event_assign` stores `self as *mut Self` from a transient `&mut self` reborrow in `applyChanges`, replacing the pointer registered in `new` (134), and `onTimer` later dereferences it; this is an aliasing and provenance hazard.

## UNSAFE
- crates/libtransmission/src/timer_ev.rs:132,169,201,293,312 — FFI-required — direct libevent calls (`event_new`, `event_del`, `event_add`, `event_get_events`, `event_assign`) on the raw event pointer.
- crates/libtransmission/src/timer_ev.rs:332 — FFI-required — `extern "C"` libevent callback; the raw `vself` deref at 334 sits inside it.
- crates/libtransmission/src/timer_ev.rs:139 — removable-with-refactor (allocate the `Box` once and take its raw pointer, dropping the `into_raw`/`from_raw` round trip) — `Box::from_raw` only reclaims the allocation leaked at 123.
- crates/libtransmission/src/timer_ev.rs:194 — removable-trivially — `std::mem::zeroed()` for `timeval` can be a struct literal `libc::timeval { tv_sec, tv_usec }`, which needs no `unsafe`.

## RUSTIFY
- crates/libtransmission/src/timer_ev.rs:123,129,133,139 — the raw self pointer comes from `Box::into_raw`, `evtimer_` starts as a null placeholder and is overwritten at 133, then the box is rebuilt with `Box::from_raw`; allocate the `Box` once and use its pointer directly.
- crates/libtransmission/src/timer_ev.rs:61,411-413 — `create` returns `Option<Box<dyn Timer>>` but the value is always `Some`; the C++ `unique_ptr` is never null, so return `Box<dyn Timer>`.
- crates/libtransmission/src/timer_ev.rs:222,253,283,357,413 — explicit `return` on tail expressions (needless_return).
- crates/libtransmission/src/timer_ev.rs:201 — `&tv as *const libc::timeval as *const _` is a double cast that a plain `&tv` coercion would replace.

## DRY / YAGNI / KISS
- crates/libtransmission/src/timer_ev.rs:61-63,385-405 — the trait impls for `EvTimerMaker` and `EvTimer` are one-line forwarders to same-named inherent methods; merge the bodies into the trait impls (61-63 relies on inherent-method priority so `EvTimerMaker::create(self)` does not recurse).
- crates/libtransmission/src/timer_ev.rs:41-43 — `let mut this = Self { ... }; this` is a needless binding; return `Self { event_base_: base }` directly.
- crates/libtransmission/src/timer_ev.rs:55,375 — `#[repr(C)]` is unneeded, since these structs are never passed by value across FFI.

## COMPLEXITY
- none

## REWRITE?
no — small libevent shim; fix in place by null-checking `event_new`, returning `Box<dyn Timer>` directly, and dropping the `into_raw`/`from_raw` round trip and the `Option` wrapper.
