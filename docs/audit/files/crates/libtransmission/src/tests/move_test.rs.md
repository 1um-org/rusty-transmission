# crates/libtransmission/src/tests/move_test.rs
lines: 406 | unsafe: 22

## BUG?
- crates/libtransmission/src/tests/move_test.rs:71 — `(*self.base.settings())` dereferences the raw settings pointer with no null check before `get_if`, whereas upstream `settings()->get_if` operates on a reference that cannot be null.
- crates/libtransmission/src/tests/move_test.rs:162 — the completeness callback writes through `vc` into the local `completeness` and can run after the test frame has returned (UB-move_test-202), leaving a dangling pointer.
- crates/libtransmission/src/tests/move_test.rs:274,282 — the test thread reads `completeness` non-atomically while the session thread may still write it at L162, a data race (UB-move_test-202).
- crates/libtransmission/src/tests/move_test.rs:199,207,251 — the session thread takes `buf` and sets `done`, and the test thread reads `done` non-atomically at L251, a data race (UB-move_test-201).
- crates/libtransmission/src/tests/move_test.rs:240 — after a timed-out wait at L255 the next iteration reuses `data` (L231-240) while the session thread may still hold `data_p`, a lifetime and race hazard (UB-move_test-201).
- crates/libtransmission/src/tests/move_test.rs:364,372 — `state` is written by the session thread through `state_p` and read non-atomically on the test thread, a data race (UB-move_test-200).
- crates/libtransmission/src/tests/move_test.rs:340 — the return value of `tr_sys_dir_create__2` is ignored, so the test proceeds to the move even if the target directory was not created (upstream also ignores it).

## UNSAFE
- crates/libtransmission/src/tests/move_test.rs:71 — removable-with-refactor (settings() returns Option<&mut tr_variant> instead of a raw pointer) — raw deref done only to call `get_if`.
- crates/libtransmission/src/tests/move_test.rs:147,149,199,203,224,265,338,349,380 — removable-with-refactor (tr_torrent and tr_session accessors returning references instead of raw pointers) — raw derefs of torrent, session and stat pointers owned by the session.
- crates/libtransmission/src/tests/move_test.rs:231,237,240 — removable-trivially — plain field writes to the local `data`; the raw pointer `data_p` is only needed for the session thread.
- crates/libtransmission/src/tests/move_test.rs:162,207,251,274,282,364,372 — removable-with-refactor (share callback state through atomic cells behind an Arc or a leaked Box passed as the void* context) — the session thread writes these test locals through void* pointers, so reads need synchronization rather than unsafe.
- crates/libtransmission/src/tests/move_test.rs:234 — removable-trivially — the byte-zeroing loop is redundant with the `vec![0u8; ...]` at L231.
- crates/libtransmission/src/tests/move_test.rs:243 — removable-with-refactor (run_in_session_thread takes a boxed FnOnce closure instead of a C fn pointer plus void* context) — a raw context pointer crosses into the session thread.

## RUSTIFY
- crates/libtransmission/src/tests/move_test.rs:71-83 — `is_some()` then `unwrap()` plus an extra block wrapper; `if let Some(map) = ...` replaces it.
- crates/libtransmission/src/tests/move_test.rs:228-257 — manual `while` index loop with `wrapping_add`; `for block_index in begin..end` fits.
- crates/libtransmission/src/tests/move_test.rs:289-296,390-397 — manual `while` index loops with `wrapping_add`; `for i in 0..n` fits.
- crates/libtransmission/src/tests/move_test.rs:153-166 — `TR_LEECH` serves as the "not yet set" sentinel and a `*mut c_void` out-param carries the value; `Option<tr_completeness>` filled by the callback would replace both.
- crates/libtransmission/src/tests/move_test.rs:354-364 — `state: i32 = -1` is a sentinel value written through a raw out-param; a typed `Option` replaces the -1.
- crates/libtransmission/src/tests/move_test.rs:136,141,291,392 — directory and file name joined through `as *const u8` casts; `&str`/`&[u8]` joins would avoid raw pointers.
- crates/libtransmission/src/tests/move_test.rs:189,231 — `Option<Box<Vec<u8>>>` adds double indirection to a fixed-size block buffer; `Box<[u8]>` is the idiomatic form.
- crates/libtransmission/src/tests/move_test.rs:340 — integer flag and mode values (`TR_SYS_DIR_CREATE_PARENTS.0 as i32`, `0o777`) are passed raw; typed flag and mode values instead.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/move_test.rs:232-234 — the buffer is zeroed twice, once by `vec!` at L231 and again by the explicit byte loop at L233-234.
- crates/libtransmission/src/tests/move_test.rs:136,141,291,392 — the same directory-plus-'/'-plus-name path assembly is repeated four times; a helper would dedupe it.
- crates/libtransmission/src/tests/move_test.rs:139,144,294,395 — the same `EXPECT_EQ!(... .sv(), tr_torrentFindFile(...))` assertion is repeated four times; a helper would dedupe it.
- crates/libtransmission/src/tests/move_test.rs:261-266,346-350,376-381 — the `blockingTorrentVerify` plus `leftUntilDone == 0` check is repeated three times.
- crates/libtransmission/src/tests/move_test.rs:245-255,268-278,358-368 — the same closure-then-`waitFor` pattern is repeated three times.
- crates/libtransmission/src/tests/move_test.rs:55-56,93 — two constants named `MaxWaitMsec` (5000 at namespace scope, 3000 on the class) coexist; this matches upstream shadowing but is easy to misread.
- crates/libtransmission/src/tests/move_test.rs:188,215,224 — `pieceIndex` is never assigned anything but its default 0; a constant would do.

## COMPLEXITY
- crates/libtransmission/src/tests/move_test.rs:120 — `incompleteDir` test closure (L120-302): 2 loops and 3 wait/EXPECT pairs, about 6 branch points, nesting depth 3 (block L212, loop L228, closure L247).
- crates/libtransmission/src/tests/move_test.rs:335 — `setLocation` test closure (L335-403): 1 loop and 2 waits, about 3 branch points, nesting depth 2.

## REWRITE?
no — the file is a faithful port of the upstream test; the problems are local (atomics for callback state, for-loops, typed flags, helpers for repeated asserts), so no rewrite is needed.
