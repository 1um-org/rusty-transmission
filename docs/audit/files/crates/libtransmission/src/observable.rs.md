# crates/libtransmission/src/observable.rs
lines: 229 | unsafe: 2

## BUG?
- crates/libtransmission/src/observable.rs:163,165 — ObserverTag keeps a raw `*mut Self` with no lifetime link, so moving the SimpleObservable after observe() leaves the tag dereferencing a dangling pointer on drop (upstream line 162 captures `this` the same way, but Rust moves are unpinned).
- crates/libtransmission/src/observable.rs:154 — observe() has no `#[must_use]` where C++ line 151 has `[[nodiscard]]`, so a discarded ObserverTag unsubscribes immediately with no warning.
- crates/libtransmission/src/observable.rs:157 — the per-type static key counter is unsynchronized, so two threads calling observe() on different instances of the same Args type race on it (upstream line 204 has the same static).

## UNSAFE
- crates/libtransmission/src/observable.rs:157 — removable-with-refactor (move the key counter into a `usize` field on SimpleObservable) — the static TypeMap is process-wide mutable state reached through unsafe, and keys only need uniqueness within one observer map.
- crates/libtransmission/src/observable.rs:165 — removable-with-refactor (hold the observer map through a shared Rc/Weak handle instead of a `*mut Self` captured by the closure) — the closure dereferences a raw pointer to self with no lifetime tie.

## RUSTIFY
- crates/libtransmission/src/observable.rs:60,72 — C++ move constructor and move assignment are emulated by `new_move` and `operator_move_assign` (take/None swaps); Rust moves make both unnecessary.
- crates/libtransmission/src/observable.rs:106,108 — `is_some()` followed by `unwrap()` in Drop; `if let Some(f) = self.on_destroy_.as_mut() { f() }` is the idiomatic form.
- crates/libtransmission/src/observable.rs:120,210 — `#[repr(C)]` on ObserverTag and SimpleObservable, which are pure Rust types with no FFI use.

## DRY / YAGNI / KISS
- crates/libtransmission/src/observable.rs:60,72 — dead: ObserverTag::new_move and operator_move_assign have no caller anywhere under crates/ (not test-only).
- crates/libtransmission/src/observable.rs:179 — `tag` binding is unused in the emit loop; iterate with `values_mut()`.
- crates/libtransmission/src/observable.rs:197,199 — bool converted to usize and then asserted `== 1`; a direct `is_some()` check in a debug assert is simpler.

## COMPLEXITY
- none

## REWRITE?
no — the file is small; the two unsafe sites and the raw-pointer tag need local refactors, not a rewrite.
