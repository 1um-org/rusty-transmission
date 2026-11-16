# crates/libtransmission/src/shim/slice.rs
lines: 289 | unsafe: 8

## BUG?
- crates/libtransmission/src/shim/slice.rs:184,185 — `unsafe impl<V> Send/Sync for TypeMap<V>` has no `V: Send`/`V: Sync` bound, so a static holding a non-thread-safe value (serializer.rs:398 stores `Box<dyn Any>`) is declared `Sync`.
- crates/libtransmission/src/shim/slice.rs:195-202 — `get_or_insert_with` returns `&mut V` tied only to `&self` after the mutex is released, so two live calls for the same `T` alias a `&mut V` (safety rests on caller discipline; observable.rs:157 and serializer.rs:402 rely on it).
- crates/libtransmission/src/shim/slice.rs:198-200 — `f()` runs while the mutex is held, so a re-entrant `get_or_insert_with` from inside `f` deadlocks, and a panic in `f` poisons the mutex and makes the `unwrap` at 196 panic on every later call.
- crates/libtransmission/src/shim/slice.rs:134 — `assert!` on `base` panics in release builds for bases outside 2..=36, where libstdc++ performs no check; a bad base aborts instead of being undefined behaviour.

## UNSAFE
- crates/libtransmission/src/shim/slice.rs:20,29 — FFI-required — callers pass raw pointer and length pairs from C-layout data (blocklist.rs:1072 views a mirror struct as bytes).
- crates/libtransmission/src/shim/slice.rs:184,185 — removable-with-refactor (store `Box::leak`ed `&'static mut V` values in the mutex; `Mutex<HashMap<TypeId, &'static mut V>>` is Send/Sync exactly when `V: Send`, which drops the raw pointers and both unsafe impls) — the impls currently have no bound on `V`.
- crates/libtransmission/src/shim/slice.rs:195,202 — removable-with-refactor (a closure API such as `with::<T>(|v: &mut V| ...)` keeps the lock held for the access) — the `&mut` hand-out from `&self` is the aliasing hazard itself.
- crates/libtransmission/src/shim/slice.rs:236,283 — removable-with-refactor (test-only blocks; they go with the helpers at 20 and 195) — calls the unsafe helpers above.

## RUSTIFY
- crates/libtransmission/src/shim/slice.rs:20-34 — raw pointer plus length parameters; callers that already hold a slice should pass `&[T]` / `&mut [T]`.
- crates/libtransmission/src/shim/slice.rs:113-130 — `FromCharsIntResult` plus a 0 sentinel value on error; `Result<(T, usize), Errc>` is the idiomatic form.
- crates/libtransmission/src/shim/slice.rs:133-134 — out-parameter `value: &mut T` with an `(usize, Errc)` return and a "left untouched on error" contract; a `Result` return expresses the same without the contract.
- crates/libtransmission/src/shim/slice.rs:175-177 — `nullptr_t` unit struct mirrors the C++ type name; `()` is the idiomatic tag (used as a value at variant_json.rs:112).
- crates/libtransmission/src/shim/slice.rs:180-204 — `TypeMap` emulates a C++ static data member with a leaked box and a raw-pointer map; `OnceLock`/`LazyLock` statics at the call sites (observable.rs:206, serializer.rs:398) would be idiomatic.

## DRY / YAGNI / KISS
- crates/libtransmission/src/shim/slice.rs:36-56,58-78 — `lower_bound_range` and `upper_bound_range` are the same halving loop with the comparator direction swapped; one generic helper covers both.

## COMPLEXITY
- crates/libtransmission/src/shim/slice.rs:133 — `from_chars_int_into`: about 14 branch points (assert, sign test, `while`, 4 match arms, 3 `if`s, 3-clause range test), nesting depth 3.

## REWRITE?
no — the file is a faithful emulation of libstdc++ search and `from_chars` semantics that callers depend on; the fixes are local (bounds on `TypeMap`, `Result` return, closure access).
