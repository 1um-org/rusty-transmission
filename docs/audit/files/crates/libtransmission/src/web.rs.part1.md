# crates/libtransmission/src/web.rs [lines 1-1109]
lines: 1109 | unsafe: 45

## BUG?
- crates/libtransmission/src/web.rs:654 — `transmute` erases the mediator borrow to `'static`, so every later deref of `mediator` (748, 760, 837, 1062-1080) dangles if the caller drops the mediator before tr_web; only the upstream contract prevents it.
- crates/libtransmission/src/web.rs:812 — `join().unwrap()` in the destructor re-raises a curl-thread panic inside Drop, which skips the frees at 816 (leak) and can double-panic into an abort.
- crates/libtransmission/src/web.rs:872 — `Task` is moved by value into the `LinkedList` after construction with no Pin; upstream forbids moves because curl option pointers reference the task, and `Task::new` takes none today, so this is a latent lifetime hazard.
- crates/libtransmission/src/web.rs:888 — `is_idle` reads `queued_tasks_` and `running_tasks_` without `tasks_mutex_` while the curl thread mutates them; this is a data race, inherited from upstream (file tags it UB-web-002).
- crates/libtransmission/src/web.rs:925 — `as usize` truncates the u64 range size on 32-bit targets, and `first > last` wraps to a huge capacity that makes `reserve` panic or abort instead of returning an error.
- crates/libtransmission/src/web.rs:1098 — `slice_from_raw_parts` is UB if libcurl ever passes a null pointer with `n_bytes == 0`, whereas C++ `append(nullptr, 0)` is defined.

## UNSAFE
- crates/libtransmission/src/web.rs:441,492,538,664,1098 — FFI-required — libcurl share/multi/easy cleanup and init calls, plus the libcurl-supplied write buffer at 1098.
- crates/libtransmission/src/web.rs:471,522,568 — removable-with-refactor (deleter takes `*mut T` instead of `Option<&mut T>`) — the `as_mut()` round-trip only converts a raw handle to `&mut` right before passing it to libcurl.
- crates/libtransmission/src/web.rs:654 — removable-with-refactor (give the Impl a lifetime parameter, or pass the mediator per call) — the transmute only erases the borrow lifetime.
- crates/libtransmission/src/web.rs:714,720,725,730,748,752,760,764 — removable-with-refactor (compute the fields before `Box::new`, then take `&mut` once) — constructor writes go through `(*this_ptr)` after boxing.
- crates/libtransmission/src/web.rs:770,774,782,805,808,812,816,824,834,837,842,851,855,857,862,870,872,875,884,888,903,910 — removable-with-refactor (own the Impl in a Box or Arc and use `&self`/`&mut self` methods, not `*mut Self` receivers) — member functions take raw `this`, and the lock and field reads go through it.
- crates/libtransmission/src/web.rs:778,784 — removable-with-refactor (spawn over an owned, shared state instead of `AssertSend<*mut Impl>` plus a raw cell) — the spawned closure reaches the Impl through a manually asserted `Send` pointer.
- crates/libtransmission/src/web.rs:1062,1068,1074,1080 — removable-with-refactor (one safe `mediator()` accessor on the Task) — the same `(*(*self.r#impl).mediator)` deref is repeated four times.

## RUSTIFY
- crates/libtransmission/src/web.rs:646 — `Impl::new` returns a leaked `*mut Self` from `Box::into_raw`; an owned `Box<Self>` (as C++ returns `unique_ptr`) removes the manual lifecycle at 816.
- crates/libtransmission/src/web.rs:659 — `curl_thread` is a separately boxed `Option<JoinHandle>` cell passed around as a raw pointer; an owned `Option<JoinHandle>` field assigned after spawn removes it.
- crates/libtransmission/src/web.rs:744,756 — `is_some()` followed by `as_ref().unwrap()` on the mediator results; `if let Some(x) = ...` expresses this directly.
- crates/libtransmission/src/web.rs:433,484,535 — `if x.is_none() { return; }` followed by `.unwrap()`; a `let Some(x) = ... else { return; }` removes the unwrap.
- crates/libtransmission/src/web.rs:920-923 — the range is destructured with `as_ref().unwrap()` after an `is_some()` check; `if let Some((first, last)) = self.options_.range` does both at once.
- crates/libtransmission/src/web.rs:1030-1047 — `ipProtocol` arms each use an explicit `return` with `as i32` casts; a single tail `match` expression is the idiomatic form.
- crates/libtransmission/src/web.rs:1074-1085 — `let mut ip = ...; if ip.is_none() { ip = ... }; return ip;` is `v4.or_else(|| v6())`, which keeps the same lazy V6 call.
- crates/libtransmission/src/web.rs:1105-1107 — `is_some()` then `as_mut().unwrap()` before invoking the callback; `if let Some(cb) = ...as_mut() { cb(n_bytes) }` is the direct form.
- crates/libtransmission/src/web.rs:240,249,258,267,276,285,287 — trait default methods use `return None;` / `return byte_count;` as a statement inside braces; a tail expression is idiomatic, and `bandwidth_tag` at 276 is unused and should be `_bandwidth_tag`.
- crates/libtransmission/src/web.rs:677,692 — magic version constants `0x080901` and `0x080B01` inline in the constructor; named consts document the curl versions.
- crates/libtransmission/src/web.rs:183,186 — URL, cookies and user agent are stored as `Vec<u8>` byte buffers (`url`, `cookies`, `user_agent` at 657) instead of `String`/`&str`, pushing UTF-8 handling onto every caller.
- crates/libtransmission/src/web.rs:63,185 — `user_data: *mut c_void` / `done_func_user_data` is the C++ void* context pattern; a closure capturing its state would replace it.

## DRY / YAGNI / KISS
- crates/libtransmission/src/web.rs:452-462,503-513,549-559 — three handle guards (`shared_unique_ptr`, `multi_unique_ptr`, `easy_unique_ptr`) have identical `new`/`get`/`release` bodies; one generic owning guard over a cleanup fn replaces all three.
- crates/libtransmission/src/web.rs:467-474,518-525,564-571 — the three `Drop` impls are identical apart from the deleter type; they collapse with the generic guard above.
- crates/libtransmission/src/web.rs:429-446,480-497,531-543 — the three deleter structs share the same shape (null check, cleanup call, `TR_ASSERT`), differing only in the cleanup function.
- crates/libtransmission/src/web.rs:430 — `ShareDeleter::operator_call` takes `&mut self` while the other two deleters take `&self`, an inconsistency with no purpose.
- crates/libtransmission/src/web.rs:659,667 — redundant heap cells: the Impl is already boxed at a stable address, so the `Box<Mutex>` at 667 and the `Box<Option<JoinHandle>>` at 659 add indirection with no need.
- crates/libtransmission/src/web.rs:113-127 — `let mut this = Self { ... }; this` adds a needless binding and `mut`; a plain struct literal is enough.
- crates/libtransmission/src/web.rs:908-913 — the `else` branch sets `easy_` to null, which line 904 already did; the `if/else` is redundant and a `match` on `parsed` expresses it once.
- crates/libtransmission/src/web.rs:955,964,973,982,991,1000,1009,1018,1027 — nine one-line getters, each in its own `impl` block; all have production callers (e.g. 1369, 1396, 1413), so none is TEST-ONLY, but direct field access would remove the boilerplate.

## COMPLEXITY
- crates/libtransmission/src/web.rs:646 `tr_web__Impl::new` — about 9 branches (two curl-version checks, CA-bundle check, ssl-verify check with the ternary at 730, cookie and user-agent if-lets, spawn), nesting depth 2-3 via the `{ }` scope blocks at 709-789.

## REWRITE?
yes — the design of a `*mut Impl` shared with a spawned thread through a leaked cell and `AssertSend` accounts for most of the 45 unsafe sites here; an owned, Arc-shared state with a `JoinHandle` field would remove nearly all of them.
