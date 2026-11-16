# crates/libtransmission/src/utils_ev.rs
lines: 242 | unsafe: 10

## BUG?
- none

## UNSAFE
- crates/libtransmission/src/utils_ev.rs:62,75,107,120,152,165 — removable-with-refactor (deleters take `*mut T` directly instead of `Option<&mut T>`) — the `as_mut()` deref exists only to feed the deleter's `Option<&mut T>` parameter, which is cast straight back to a raw pointer for FFI.
- crates/libtransmission/src/utils_ev.rs:202 — FFI-required — `event_base_free` call inside `EventBaseDeleter`.
- crates/libtransmission/src/utils_ev.rs:217,220 — FFI-required — `event_del` and `event_free` calls inside `EventDeleter`.
- crates/libtransmission/src/utils_ev.rs:235 — FFI-required — `evhttp_free` call inside `EvhttpDeleter`.

## RUSTIFY
- crates/libtransmission/src/utils_ev.rs:44,89,134 — three hand-rolled owning raw-pointer guards with manual `is_null()` checks and `release`/`reset`; `Option<NonNull<T>>` or one generic guard type would replace them.
- crates/libtransmission/src/utils_ev.rs:196,211,229 — deleters take `Option<&mut T>` and then cast back with `as *mut`; they should take `*mut T` or `NonNull<T>` directly.
- crates/libtransmission/src/utils_ev.rs:40,85,130 — C++ functor structs (`EventBaseDeleter`, `EventDeleter`, `EvhttpDeleter`) survive as unit structs with `operator_call` methods; plain `fn free_*(*mut T)` functions are the idiomatic form.

## DRY / YAGNI / KISS
- crates/libtransmission/src/utils_ev.rs:44-168 — the three guard types and their `impl`, `Default` and `Drop` blocks are copy-paste that differs only in pointee type and deleter.
- crates/libtransmission/src/utils_ev.rs:195-239 — the three deleter bodies repeat the same null-check-then-free shape.
- crates/libtransmission/src/utils_ev.rs:33,191 — the module is split into `evhelpers` and `evhelpers__2` with glob re-exports in both directions, mirroring the .h/.cc split; one module is enough.
- TEST-ONLY: none identified.

## COMPLEXITY
- none

## REWRITE?
no — this is a small FFI guard module; the refactors above are local and keep the same API.
