# crates/libtransmission/src/shim/global.rs
lines: 67 | unsafe: 5

## BUG?
- crates/libtransmission/src/shim/global.rs:16,18 — the blanket `unsafe impl<T> Sync` and `Send` apply to every `T`, including non-Send types such as `Rc` (exercised by the test at line 63), so the compiler cannot stop such a value crossing threads.
- crates/libtransmission/src/shim/global.rs:32 — `get(&self) -> &mut T` hands out a mutable reference from a shared receiver, so two live calls alias and soundness rests entirely on the caller contract in lines 28-30.
- crates/libtransmission/src/shim/global.rs:33 — `get_or_init` runs `self.init`, so a re-entrant `get()` from inside `init` would deadlock or panic.

## UNSAFE
- crates/libtransmission/src/shim/global.rs:16,18 — removable-with-refactor (`LazyLock<Mutex<T>>` at the five static sites: rpcimpl.rs:3674,4969,5018 and peer_mgr.rs:981,6278) — the impls exist only to let an `UnsafeCell` sit in a static, and a mutex-guarded type needs no `unsafe impl`.
- crates/libtransmission/src/shim/global.rs:32 — removable-with-refactor (same `LazyLock<Mutex<T>>` refactor; `get` becomes a safe lock guard) — the unsafe fn returns an aliasing `&mut T` under caller-enforced exclusion, which a Mutex enforces; the deref at line 35 goes with it.
- crates/libtransmission/src/shim/global.rs:54,65 — removable-with-refactor (same refactor; these test blocks call the unsafe `get` directly) — they are test-only and need the same change as line 32.

## RUSTIFY
- crates/libtransmission/src/shim/global.rs:10-13 — hand-rolled lazy global built from `OnceLock<UnsafeCell<T>>` plus an `fn() -> T` pointer; `std::sync::LazyLock<Mutex<T>>` covers the same init-once semantics and is the replacement the module header already names.

## DRY / YAGNI / KISS
- crates/libtransmission/src/shim/global.rs:1-37 — `UnsafeGlobal` is a transitional primitive: its five remaining users are the statics listed under UNSAFE, so it can be retired by refactor once those sites move to safe types; no duplicated code here.

## COMPLEXITY
- none

## REWRITE?
yes — the whole file is one transitional unsafe primitive with five production users; swapping those statics to `LazyLock<Mutex<T>>` removes it, at some lock-cost change.
