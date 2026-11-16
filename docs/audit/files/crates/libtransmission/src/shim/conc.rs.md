# crates/libtransmission/src/shim/conc.rs
lines: 832 | unsafe: 14

## BUG?
- crates/libtransmission/src/shim/conc.rs:804,811 — wait_any and wait_any_for release the RecursiveMutex only one recursion level, so a waiter at depth >1 keeps it and a notifier on another thread blocks forever; this matches C++ `unlock` semantics but no caller-side check exists.
- crates/libtransmission/src/shim/conc.rs:548-554 — AsyncFuture::get calls `.join().unwrap()`, replacing the task's panic payload with a generic message; C++ `future::get` rethrows the original exception, which `std::panic::resume_unwind` would preserve.
- crates/libtransmission/src/shim/conc.rs:826-828 — RecursiveMutex::unlock_raw does not check the caller owns the lock, so a stray call decrements another thread's depth and `st.1 -= 1` wraps when overflow checks are off, leaving the mutex locked forever.

## UNSAFE
- crates/libtransmission/src/shim/conc.rs:75,82,89 — removable-with-refactor (make lock_raw/unlock_raw/try_lock_raw safe fns; their invariant is a lock/unlock pairing protocol, not memory safety) — the unsafe marker only documents the pairing contract.
- crates/libtransmission/src/shim/conc.rs:823,826,829 — FFI-required — called from the libevent lock callbacks in session_thread.rs:212-229; the three fns lack a `# Safety` section (only the doc at L822 exists).
- crates/libtransmission/src/shim/conc.rs:306,308,317,324 — removable-with-refactor (hold `Arc<RecursiveMutex>` in RecursiveRawGuard instead of `*const RecursiveMutex`) — the raw pointer exists only to avoid a shared borrow overlapping `&mut` receivers (D-080), which Arc avoids; the derefs at 308/317/324 rest on the contract at 303-305.
- crates/libtransmission/src/shim/conc.rs:710,713,716,719 — removable-with-refactor (follows the lock_raw family at L75-89; becomes a plain call if that family turns safe) — test-only call sites.

## RUSTIFY
- crates/libtransmission/src/shim/conc.rs:417-421 — `done` and `broken` booleans plus `Option<T>` encode three states; an enum `Pending | Ready(T) | Broken` removes the impossible combinations.
- crates/libtransmission/src/shim/conc.rs:197,220,224,248 — RecursiveMutex state is an anonymous `(Option<ThreadId>, usize)` read through `.0`/`.1`; a named `{ owner, depth }` struct is clearer.
- crates/libtransmission/src/shim/conc.rs:296-299 — RecursiveRawGuard stores a `*const` and pairs unlock by hand in Drop; `Arc<RecursiveMutex>` removes the raw pointer (see UNSAFE item above).
- crates/libtransmission/src/shim/conc.rs:425-500 — hand-rolled Promise/Future over `Arc<(Mutex, Condvar)>` reimplements a one-shot channel; `std::sync::mpsc` covers set, drop-as-broken and get, though wait()/wait_for() need a peekable buffer.

## DRY / YAGNI / KISS
- crates/libtransmission/src/shim/conc.rs:94-116,269-291,301-334 — MutexGuard, RecursiveGuard and RecursiveRawGuard repeat identical owns_lock/unlock/relock/Drop bodies; one generic guard over a small lock trait removes three copies.
- crates/libtransmission/src/shim/conc.rs:75-91,823-831 — lock_raw/unlock_raw/try_lock_raw are duplicated across Mutex and RecursiveMutex; the same trait as the guard would cover both.
- crates/libtransmission/src/shim/conc.rs:137-184,804-818 — wait/wait_for and wait_any/wait_any_for repeat the generation-read, release, park, relock sequence; one shared helper would cut four copies to two.
- crates/libtransmission/src/shim/conc.rs:185-187 — notify_one just calls notify_all, so every waiter wakes; predicates recheck so it is correct, but costlier than C++ notify_one.
- crates/libtransmission/src/shim/conc.rs:801-832 — the second `impl Condvar` and `impl RecursiveMutex` blocks sit after `mod tests`; move them above it.
- TEST-ONLY: crates/libtransmission/src/shim/conc.rs:75-91 — Mutex::lock_raw/unlock_raw/try_lock_raw have no non-test caller found by grep (the session_thread.rs raw calls at 212-229 target a RecursiveMutex pointer); not removed now.

## COMPLEXITY
- crates/libtransmission/src/shim/conc.rs:159 — Condvar::wait_for, ~6 branches (loop, match with two arms, if-zero, Option match), nesting 3.
- crates/libtransmission/src/shim/conc.rs:214 — RecursiveMutex::acquire, ~4 branches (loop, match with owner and reentrant arms, wait), nesting 3.

## REWRITE?
no — a coherent, documented shim; the gains are local (one generic guard, one lock-raw trait, moving the trailing impl blocks, possibly mpsc for Promise/Future).
