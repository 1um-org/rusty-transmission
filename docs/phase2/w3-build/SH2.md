# SH2: shim additions for RULEBOOK 1.4 (stored by COORD from the worker's final reply; harness forbade report files)

Commit 5e404f6: shim/conc.rs, shim/ptr.rs, shim/gtest.rs. fmt, build, clippy -D warnings OK; lib tests 381 passed, 5 ignored; line-check OK.

- Item 3: `SharedPtr::from_box(Box<T>)` (first version moved the value into the Arc: address changed; COORD ruling D-065 → address-preserving follow-up, see below).
- Item 30: `SharedPtr::with_deleter(v, FnOnce(&mut T) + Send)`; deleter runs when the last owner drops, before the pointee is freed; `use_count`, `downgrade`/`WeakPtr::lock` adjusted; `into_arc` panics on such a pointer.
- Item 25: shim `Mutex` rewritten as flag + generation-based `Condvar` so it can be locked/unlocked without a guard: `unsafe fn lock_raw / unlock_raw / try_lock_raw`; `pub type CondvarAny = Condvar`; `packaged_task(f) -> Future<T>` spawns a thread that sets a `Promise`.
- Item 29a: `TEST_P!` expansion defines a per-test macro through which `INSTANTIATE_TEST_SUITE_P` passes the TEST_P's leading attributes to each generated `#[test]` fn: `#[ignore]` written on a `DISABLED_` TEST_P now reaches the instances (macro_rules cannot test the name prefix). Shim test `DISABLED_never_runs` listed as ignored.
- Item 29b: `EXPECT_*` failures on helper threads go to a global list; `finish` moves them into the test that ends next (misattribution possible only if two tests run in parallel and one helper fails). Tests for helper fail/pass added.
- ci.sh count-unsafe MISSING outside shim at that time: blocklist.rs, tr_dht.rs, tr_lpd.rs:550, verify.rs:546, watchdir_inotify.rs:176,205,234,299,357, web.rs:1161 (web.rs being edited by RF3a-1).

## Follow-up (D-065), commit a7e5648 (ptr.rs only)
`from_box` now owns the box without moving the pointee (internal slot: direct Arc or Arc over the Box); type stays `SharedPtr<T>`, works for `dyn T`; `into_arc` panics on a boxed pointer; test asserts the address is unchanged. Shim `MutexGuard` unlocks on drop; `CondvarAny` has wait/wait_for/notify_one/notify_all; a panic in `packaged_task` breaks the promise. fmt/build/clippy OK; lib tests 383 passed, 7 ignored. Note: `#[ignore]` reaches TEST_P instances only when written on the TEST_P (watchdir_test.rs is compiled only from 3b on).
