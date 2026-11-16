# crates/libtransmission/src/verify.rs
lines: 912 | unsafe: 5

## BUG?
- crates/libtransmission/src/verify.rs:255 — `unsafe impl<T> Sync for Locked<T>` has no `T: Send` bound, yet `T` holds `Box<dyn tr_verify_worker__Mediator>` (not Send) that the verify thread reaches through `LockedGuard`; `std::sync::Mutex<T>` would reject this.
- crates/libtransmission/src/verify.rs:588 — the mediator is turned into a raw `*mut dyn` under the lock and dereferenced as `&mut` outside it (596); soundness rests on the `remove()`/`stop_current_` wait protocol, not on the types.

## UNSAFE
- crates/libtransmission/src/verify.rs:255 — removable-with-refactor (replace `Locked<T>` with `std::sync::Mutex<VerifyState>` and add `Send` to `tr_verify_worker__Mediator`) — the manual `Sync` impl exists only because the hand-rolled lock wraps an `UnsafeCell`.
- crates/libtransmission/src/verify.rs:283,290 — removable-with-refactor (use `std::sync::MutexGuard`, which derefs without `unsafe`) — both `UnsafeCell` derefs exist only because of `Locked<T>`.
- crates/libtransmission/src/verify.rs:596 — removable-with-refactor (move the mediator `Box` out of the locked node for the duration of `verify_torrent`, keeping `info_hash` for `remove()` matching) — the raw pointer aliases a node owned by lock-guarded state and is valid only through the stop-flag wait.
- crates/libtransmission/src/verify.rs:624 — removable-with-refactor (share the worker via `Arc<tr_verify_worker>` instead of the `AssertSend` raw `*const`; the `Drop` wait at 714-718 is still needed) — the detached thread dereferences a raw pointer to the Box-owned worker and relies on `Drop` blocking until it exits.

## RUSTIFY
- crates/libtransmission/src/verify.rs:368 — sentinel handle `fd = TR_BAD_SYS_FILE` with raw `tr_sys_file_open`/`tr_sys_file_close` (368, 402-412, 432, 514-516, 534); an `Option<std::fs::File>` removes the sentinel.
- crates/libtransmission/src/verify.rs:376 — `!file_index` is a sentinel for "no previous file"; `Option<tr_file_index_t>` states that directly.
- crates/libtransmission/src/verify.rs:433-443 — out-parameter `num_read` plus error out-param in the read call; a `Result<usize, _>` return replaces both.
- crates/libtransmission/src/verify.rs:242-292 — hand-rolled `Locked<T>`/`LockedGuard<T>` (`UnsafeCell` plus manual mutex) where `std::sync::Mutex<T>` is the idiomatic container.
- crates/libtransmission/src/verify.rs:621-624 — `AssertSend` wraps a raw `*const tr_verify_worker` to pass `self` into `std::thread::spawn`; `Arc` removes the raw pointer.
- crates/libtransmission/src/verify.rs:734-768 — `compare()` returns an `i32` (-1/0/1) via ternaries and `Ord::cmp` (187-189) converts it back with `.cmp(&0)`; returning `std::cmp::Ordering` directly removes the round-trip.
- crates/libtransmission/src/verify.rs:390-527 — manual cursor bookkeeping (`file_index`, `file_pos`, `piece_pos`, `prev_file_index`) drives the piece/file walk; an iterator over file spans would remove the hand-maintained offsets.

## DRY / YAGNI / KISS
- crates/libtransmission/src/verify.rs:135-139 — `let mut this = Self { ... }; this` is a needless binding; construct `Self { ... }` directly.
- crates/libtransmission/src/verify.rs:121,150,161,347,773 — needless `return` on the tail expression of function bodies.
- crates/libtransmission/src/verify.rs:145-153 — `operator_lt` has no caller anywhere under `crates/` (the `Ord` impl at 186-190 is what `BTreeSet` uses); dead code, not test-only.
- crates/libtransmission/src/verify.rs:161,612,667,746,748 — `mediator_` is an `Option<Box<dyn ...>>` that is always `Some`, so each access is `.as_ref().unwrap()` or `.as_mut().unwrap()`; storing the `Box` directly removes the unwraps.
- crates/libtransmission/src/verify.rs:512-518,532-536 — the same `if fd != TR_BAD_SYS_FILE { tr_sys_file_close(fd) }` cleanup is written twice.
- crates/libtransmission/src/verify.rs:663-674 — `remove()` rebuilds the whole `BTreeSet` (O(n)) on each call; upstream erases the single matched iterator.
- crates/libtransmission/src/verify.rs:220 — `#[repr(C)]` on `tr_verify_worker` with no FFI use in this file.
- crates/libtransmission/src/verify.rs:784-806 — TEST-ONLY: `MockMediator` is a test double; its trait impl is near-identical to `GatedMediator` at 835-862.
- crates/libtransmission/src/verify.rs:835-862 — TEST-ONLY: `GatedMediator` is a test double used only by `dropping_the_worker_waits_for_the_running_verify`.

## COMPLEXITY
- crates/libtransmission/src/verify.rs:359 — `verify_torrent`: ~15 branch points (while 390 with `&&`, if 398 with `&&`, ternary 402, if 432, if 437 with `&&`, if 470, if 479, if 486, if 509, if 512, if 532), nesting depth 4 (390 > 470 > 479 > 486).
- crates/libtransmission/src/verify.rs:639 — `remove`: ~5 branch points, nesting depth 3 (645 > 663 > 664).
- crates/libtransmission/src/verify.rs:734 — `compare`: 6 branch points (738, 740, 751, 753, 766, 768), depth 2.

## REWRITE?
no — the file is a line-mapped port with a sound overall structure; the problems (`Sync` bound, sentinel handles, raw-pointer hand-off) are local and fixable without a rewrite.
