# crates/libtransmission/src/session_thread.rs
lines: 852 | unsafe: 22

## BUG?
- crates/libtransmission/src/session_thread.rs:257,282,284 — `&mut *` creates unique references to the CondvarAny and RecursiveMutex that other libevent threads use concurrently (cond_signal, cond_wait, lock_lock); aliasing hazard, shared refs with interior mutability are needed.
- crates/libtransmission/src/session_thread.rs:299-301 — `success` from `wait_any_for` is mapped true→0 and false→1; this matches upstream line 300 (timeout→1) only if the shim returns true on notify, which should be verified in shim.
- crates/libtransmission/src/session_thread.rs:314,373 — `thread_current_id` returns `u64` but is passed as libevent's `unsigned long` callback; width mismatch on LLP64 targets (Windows), upstream uses size_t.
- crates/libtransmission/src/session_thread.rs:602 — `libc::signal(SIGPIPE, SIG_IGN)` has no `cfg(unix)` gate, while upstream line 597 is guarded by `#ifndef _WIN32`.
- crates/libtransmission/src/session_thread.rs:510 — `join().unwrap()` in Drop turns a panicked session thread into a panic during drop (abort if already unwinding); upstream line 509 has no equivalent unwrap.
- crates/libtransmission/src/session_thread.rs:452 — `shim::AssertSend` moves `Arc<Shared>` (which holds non-Send `Box<dyn FnOnce()>` items) to the session thread; soundness rests only on work_queue_mutex_ discipline at 549 and 678, which the type does not enforce.

## UNSAFE
- crates/libtransmission/src/session_thread.rs:196,205,227,246,255,280 — FFI-required — libevent lock/condition callbacks must be `extern "C"` and take void* handles; inner derefs at 207,212,218,229,257,282,284 are unchecked.
- crates/libtransmission/src/session_thread.rs:612,662 — FFI-required — libevent event callbacks receive a void* context that is dereferenced to `&Shared` (lines 613, 664).
- crates/libtransmission/src/session_thread.rs:353,369,373 — FFI-required — `evthread_set_lock_callbacks`, `evthread_set_condition_callbacks`, `evthread_set_id_callback` (libevent global registration).
- crates/libtransmission/src/session_thread.rs:388 — FFI-required — `event_base_new()`.
- crates/libtransmission/src/session_thread.rs:440 — FFI-required — `event_new()` with the Arc pointer as context.
- crates/libtransmission/src/session_thread.rs:495,508 — FFI-required — `event_base_loopexit()` in Drop.
- crates/libtransmission/src/session_thread.rs:558 — FFI-required — `event_active()`.
- crates/libtransmission/src/session_thread.rs:602 — FFI-required — `libc::signal()`.
- crates/libtransmission/src/session_thread.rs:631 — FFI-required — `event_base_once()` with the Shared pointer as context.
- crates/libtransmission/src/session_thread.rs:640,650 — FFI-required — `event_base_loop()`.
- crates/libtransmission/src/session_thread.rs:552,683 — removable-with-refactor (make the queue a field of the shim Mutex, dropping the UnsafeCell) — the UnsafeCell access is guarded only by work_queue_mutex_ (lines 549, 678).

## RUSTIFY
- crates/libtransmission/src/session_thread.rs:343,360 — C++ `constexpr` locals with CamelCase names (`LockCbs`, `CondCbs`); snake_case `const` items would read as Rust.
- crates/libtransmission/src/session_thread.rs:680-683 — `LinkedList::new()` followed by `mem::swap` is the same as `std::mem::take(&mut *this.work_queue_.get())`.
- crates/libtransmission/src/session_thread.rs:189,198,239,248 — manual `Box::into_raw` / `Box::from_raw` for libevent alloc/free callbacks; required by libevent's ownership protocol, no safe form.
- crates/libtransmission/src/session_thread.rs:446,631 — `Arc::as_ptr` and `as *const/*mut` casts used as void* context; required by libevent's callback signature.

## DRY / YAGNI / KISS
- crates/libtransmission/src/session_thread.rs:86-92 — `queue__2` and `run__2` have no caller anywhere in crates (dead code, not TEST-ONLY); they duplicate the `queue`/`run` pattern.
- crates/libtransmission/src/session_thread.rs:96-123 — five hand-written `tr_session_thread__Args` impls for 0-4 arguments with the same shape; a `macro_rules!` would remove the repetition (trait is used by session.rs:1923, so not dead).
- crates/libtransmission/src/session_thread.rs:589 — type alias `tr_session_thread_impl__callback` is used once (line 591) and could be inlined.
- crates/libtransmission/src/session_thread.rs:526,536,547,567 and 759-774 — inherent `event_base`, `am_in_session_thread`, `queue`, `run` are forwarded one-for-one by the trait impl; one layer would suffice.
- crates/libtransmission/src/session_thread.rs:418,525,535,545,565,595,660,670,727 — nine separate `impl tr_session_thread_impl` blocks; merge into one.
- crates/libtransmission/src/session_thread.rs:399,778 — inherent `impl dyn tr_session_thread` blocks for associated functions; unusual, a plain impl on the concrete type would be simpler.
- crates/libtransmission/src/session_thread.rs:750 — `#[repr(C)]` on `tr_session_thread_impl` is unnecessary: only the `Shared` pointer crosses into C, never this struct.

## COMPLEXITY
- none (largest is `Drop::drop` at line 482, about 3 branch points).

## REWRITE?
no — the libevent glue is FFI-bound; the fixes are local (the UnsafeCell queue, `&mut` to shared objects, and the nine impl blocks).
