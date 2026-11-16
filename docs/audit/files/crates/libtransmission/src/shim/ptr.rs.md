# crates/libtransmission/src/shim/ptr.rs
lines: 534 | unsafe: 19

## BUG?
- crates/libtransmission/src/shim/ptr.rs:91,93 — `unsafe impl Send/Sync for SharedPtr<T>` has no `T: Send` / `T: Sync` bound, so a non-thread-safe pointee (e.g. `Rc`, `Cell`) can cross threads from safe code; this mirrors C++ `shared_ptr` but is a soundness hole for Rust callers.
- crates/libtransmission/src/shim/ptr.rs:257,259 — same missing bound on `WeakPtr` Send/Sync.
- crates/libtransmission/src/shim/ptr.rs:209,211 — `DeleteGuard` Send/Sync require only `D: Send`, not `T: Send`, so the deleter can run `&mut T` on another thread for a non-Send pointee.

## UNSAFE
- crates/libtransmission/src/shim/ptr.rs:25 — removable-with-refactor (drop the unsynchronised raw `get()` accessor in favour of safe closure accessors) — derives `*mut T` through the boxed pointer to keep the pointee's address stable.
- crates/libtransmission/src/shim/ptr.rs:91,93,209,211,257,259 — removable-with-refactor (add `T: Send`/`T: Sync` bounds, which would reject current non-thread-safe pointees) — manual auto-trait impls mirroring `std::shared_ptr`'s thread-safety contract.
- crates/libtransmission/src/shim/ptr.rs:217 — removable-with-refactor (a safe `Arc::get_mut` is not usable because a concurrent `WeakPtr::lock` may hold a transient clone) — deleter invoked with `&mut *i.get()` in `Drop`.
- crates/libtransmission/src/shim/ptr.rs:340 — removable-with-refactor (`Arc::new_cyclic`-style constructor that hands `weak_this` in before `T` is built) — writes `weak_this` through a raw pointer after `make_shared`.
- crates/libtransmission/src/shim/ptr.rs:354 — removable-with-refactor (per-call-site `Send` wrappers or typed handoff instead of a blanket `AssertSend<T>`) — blanket `Send` for any `T`, by design of the port.
- crates/libtransmission/src/shim/ptr.rs:386,388,416,430,450,465,516,519,529 — removable-with-refactor (safe test accessors instead of raw `get()` derefs) — test-only raw pointer derefs.

## RUSTIFY
- crates/libtransmission/src/shim/ptr.rs:132-144 — `get()`/`get_unsized()` return a raw `*mut T` with a null sentinel; `Option<NonNull<T>>` or a closure accessor is the idiomatic form.
- crates/libtransmission/src/shim/ptr.rs:269-282 — `WeakPtr::lock` uses nested `match` with an early return; a `let`-`else` or combinator chain reads more simply.
- crates/libtransmission/src/shim/ptr.rs:330-332 — `weak_this_mut` out-field accessor mimics `enable_shared_from_this`; the post-construction write is removable with `Arc::new_cyclic` (see UNSAFE 340).

## DRY / YAGNI / KISS
- crates/libtransmission/src/shim/ptr.rs:20-80 — `Slot` and `WeakSlot` repeat the `Direct`/`Boxed` match in every method (`ptr`, `strong`, `same`, `downgrade`, `clone`, `upgrade`); one generic slot wrapper would remove most of the arms.
- crates/libtransmission/src/shim/ptr.rs:151-156 and 286-291 — the guard-or-inner `use_count` logic is duplicated between `SharedPtr` and `WeakPtr`.
- crates/libtransmission/src/shim/ptr.rs:157-160 — `SharedPtr::reset` has no caller anywhere in `crates/` (dead code, kept for `shared_ptr::reset` API parity).
- crates/libtransmission/src/shim/ptr.rs:104 — TEST-ONLY: `SharedPtr::from_arc` (only test at line 414 calls it).
- crates/libtransmission/src/shim/ptr.rs:120 — TEST-ONLY: `SharedPtr::into_arc` (only tests at lines 456, 497 call it).
- crates/libtransmission/src/shim/ptr.rs:183 — TEST-ONLY: `SharedPtr::with_deleter` (only tests at lines 476, 496); its `DeleteGuard` (202-221) and the `guard` field (87) exist only for it and add an `Arc` to every `SharedPtr`.
- crates/libtransmission/src/shim/ptr.rs:283 — TEST-ONLY: `WeakPtr::expired` (only tests at lines 391, 395, 399, 432, 468, 489 call it).
- crates/libtransmission/src/shim/ptr.rs:286 — TEST-ONLY: `WeakPtr::use_count` (only test at line 483 and the `Debug` impl at 317).
- crates/libtransmission/src/shim/ptr.rs:336 — TEST-ONLY: `make_shared_esft` (only test at line 511; `ip_cache.rs` builds its own `weak_this`, and `shim/mod.rs:45` only re-exports it).

## COMPLEXITY
- none

## REWRITE?
no — the Arc-backed design is sound apart from the Send/Sync bounds, and the listed refactors are local.
