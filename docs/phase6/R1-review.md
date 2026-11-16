# Phase 6 review R1: p6-u2, p6-u5, p6-u6

Base 7043897. Reviewed with `git diff 7043897...p6-<u>`; line numbers are on the branch named in each finding.
Method: full diff read for all three branches; upstream `peer-io.cc`, `bandwidth.cc`, `verify.cc` consulted; `//|` / `//@` line sequence compared base vs branch for every touched file (verify.rs, file_piece_map.rs, torrent_files.rs, session.rs, file_piece_map_test.rs, peer_io.rs, completion.rs): 0 differences, so the line mapping is intact. Code was not built or run by the reviewer (CI logs on the branches were not re-checked).

Totals: p6-u2 0 high / 1 medium / 4 low; p6-u5 1 high / 0 medium / 1 low; p6-u6 0 high / 0 medium / 2 low.

## p6-u5 (UB-peer_io-001 fix)

### U5-1 HIGH: use-after-free read of `this` after `can_read_wrapper` on the TCP read path
`crates/libtransmission/src/peer_io.rs:1605` (branch p6-u5)

The new line `if (*this).socket_.is_utp() { ... }` dereferences `this` after `Self::can_read_wrapper(this, n_read)`. The unit's note says "the caller (bandwidth allocate) holds a ref for the whole pass". That holds only for the pulse caller (`tr_bandwidth::allocate`, upstream bandwidth.cc:218 `refs`). `try_read` has a second caller: `event_read_cb` (peer_io.rs:1659, upstream peer-io.cc:478), the libevent TCP callback, which holds no reference (raw `vio` pointer, and upstream `try_read` deliberately never touches `this` after `can_read_wrapper`). `can_read_wrapper` only holds `keep_alive` for its own duration (peer_io.rs:1440ish), and the utp read callback comment in upstream says the io "can destruct inside can_read_wrapper(), so keep it alive ... a BT handshake did not complete successfully". So for a TCP peer whose handshake fails inside `can_read_`, the handshake drops its io ref, `keep_alive` is the last ref and is released at the end of `can_read_wrapper`, the io is freed, and the new line reads `socket_` from freed memory. Best case a garbage read that happens to say "not uTP"; worst case (memory reused) a bogus `utp_read_drained` call on a garbage pointer. The regression tests do not cover this (they use a uTP io kept alive by the test).

Fix: decide before the call and only touch `this` afterwards when the io is a uTP one whose lifetime is guaranteed, preferably by taking a ref:
```
let utp_io = (*this).socket_.is_utp();
let keep_alive = if utp_io { (*this).weak_this.lock() } else { None };
Self::can_read_wrapper(this, n_read);
if utp_io && (*this).socket_.is_utp() { Self::utp_read_drained_after_pulse(...) }
drop(keep_alive);
```
(`keep_alive` makes the post-call deref sound for every caller; the early `is_utp()` makes the TCP path never read `this` after the call.) Add a test that runs `event_read_cb`/`try_read` on a TCP io whose `can_read_` drops the last strong ref (or at least a code comment naming both callers).

### U5-2 LOW: seam hides the real `utp_read_drained` call from tests; call site has no SAFETY note
`peer_io.rs:1618-1624`, `:1605`. In `cfg(test)` the libutp call is replaced by a thread-local record, so the production call (`utp_read_drained(utp)` in the `cfg(not(test))` arm) is never exercised by any test; only the U11 stall reproducer (not re-run in this unit) covers it. Acceptable, but the integration run of `scripts/u11.sh` listed in docs/phase6/u5.md must actually be done before the fix is called verified. The unsafe call at :1605 is inside the `unsafe fn try_read` body with no per-call SAFETY comment (the fn-level note does not mention it); the seam's own SAFETY note ("live UTP socket of a tr_peerIo") is fine. Fix: add a one-line `// SAFETY:` at :1605 once U5-1 is fixed.

Checked, no finding: behaviour change is limited to the stated fix (only the uTP branch, only when `inbuf_` non-empty and no error, matching what `utp_on_read` does); no lock held across the new call; `is_utp()` re-check after the callback is right for the uTP case. Regression test fails without the fix (documented before/after run in u5.md; control test passes both ways); no existing test touched.

## p6-u2 (verify.rs, file_piece_map.rs, torrent_files.rs)

### U2-1 MEDIUM: the worker destructor is never called in production, so shutdown never joins the verify thread (and "closes UB-verify-001" is test-only)
`crates/libtransmission/src/verify.rs:676` (branch p6-u2); `session.rs:6446` (`(*this).verifier_ = None;`)

`tr_verify_worker` has no `Drop` impl (verify.rs:54 "destructor is implicit" is wrong for Rust) and `destructor` is called only by the three new tests (`git grep "\.destructor()"` finds nothing else). The session just drops `Option<Box<tr_verify_worker>>` in `closeImplPart1`, which frees the worker immediately while the detached thread may still be inside `verify_torrent`/`verify_thread_func` using `&self` (mutex, condvar, atomics) and its mediator: a use-after-free on shutdown whenever a verify is running or queued. Upstream `verifier_.reset()` runs `~tr_verify_worker`, which sets stop, clears the queue and waits for the thread. This predates u2 (same in base), but u2 rewrote exactly this lifetime logic, its doc claims the verify thread lifetime/UB-verify-001 are handled, and with the old raw-pointer scheme the omission was equally silent. As written, the claim in docs/phase6/u2.md section 3 ("closes UB-verify-001") only holds for code paths that never run outside the tests; integrator should not mark UB-verify-001 fixed in UPSTREAM_BUGS.md on this basis.

Fix: move the body of `destructor` into `impl Drop for tr_verify_worker { fn drop(&mut self) }` (stop flag, clear todo under the lock, poll `verify_thread_id_` under the lock with the 20 ms sleep) and make `destructor(self: Box<Self>)` just `drop(self)`; add a test that drops a worker (not calls `destructor`) while a mock verify is running. Check first that no mediator callback needs a lock the session thread holds at `closeImplPart1` (upstream has the same wait there, so it should be fine).

### U2-2 LOW: `Box<Self>` by value / `&self` while the detached thread still runs
`verify.rs:540` (`verify_thread_func(&self)`), `:676` (`destructor(self: Box<Self>)`), `:615` (spawn)

The thread keeps a `&tr_verify_worker` (LLVM `dereferenceable`) until `verify_thread_func` returns, but `destructor` can free the Box as soon as the thread has stored `verify_thread_id_ = None` and released the lock (the guard drop and function return happen after the store). `Box<Self>` by value also carries `noalias`, while another thread accesses the same memory through an unrelated pointer. Both are formally UB although practically benign (the thread touches nothing after the unlock; Miri with stacked borrows would likely flag the Box move while the thread's pointer is live). The old raw-pointer scheme avoided this. Fix: keep the thread on a raw `*const` (call `Self::verify_thread_func(this)` as an `unsafe fn(*const Self)` that never forms a `&Self` across the exit path), and have `destructor` take `&mut self`/the `Drop` impl from U2-1 so the free happens in the owner, after the poll; or hold the worker in an `Arc` shared with the thread.

### U2-3 LOW: `dir_read_name` returns `&'static [u8]` from a safe function
`crates/libtransmission/src/torrent_files.rs:462`

The name points into the readdir buffer, valid only until the next read on `odir` (the SAFETY note says so), but the signature promises `'static` and the function is safe, so a future caller can hold names past the next read. Both current uses (is_empty_folder, depth_first_walk) are in-loop and fine (the recursion opens a different dir stream). Fix: make it `unsafe fn`, or return `Vec<u8>` (a copy per entry; negligible), or bind the lifetime to a small iterator struct that owns `odir`.

### U2-4 LOW: `Locked<T>` has no `Sync`/`Send` impl, so the compiler cannot check the sharing
`verify.rs:242-248`, `:615`

The worker is shared with the detached thread through `shim::AssertSend`; because `Locked` contains an `UnsafeCell` it is `!Sync`, and the cross-thread use is only justified by prose. Add `unsafe impl<T: Send> Sync for Locked<T> {}` (SAFETY: all access goes through the guard, which holds `m`) so that `tr_verify_worker` is `Sync` by construction and a type change that adds a plain field would stop compiling when shared.

### U2-5 LOW: no test pins the UB-verify-001 claim; pre-existing aliasing left as is
`verify.rs:535-575, 636-665` (verify_thread_func / remove)

(a) The three new tests are good functional tests (queued/started/done order, two torrents, remove of unknown hash) and the unlocked-read race they are said to close cannot fail a normal test; say so in the doc, or run them once under TSan. (b) Pre-existing, unchanged: the worker thread uses a `&mut dyn Mediator` obtained under the lock while `remove()` (under the lock) calls `node.matches` which reads through the same mediator box; benign for the data (immutable metainfo) but an aliasing violation that Miri will keep reporting; the `verify.006` note already covers it. Not a regression of this unit.

Checked, no finding:
- Same lock, same order and same critical sections as before; `add` still holds the lock across `on_verify_queued` and the spawn (as upstream), `remove` still calls `on_verify_done(true)` for a queued node under the lock (as upstream), `condvar.wait` releases the lock through `LockedGuard::wait`, the destructor poll `self.verify_mutex_.lock().verify_thread_id_.is_some()` drops its guard at the end of the `while` condition (not held during the 20 ms sleep). No new panic path: `shim::Mutex` has no poisoning; the `unwrap`s (`pop_first`, `mediator_`) are on values just checked non-empty/Some under the lock.
- `sleep_per_seconds_during_verify_` as `AtomicI64` (relaxed) is sufficient; the value is read when `verify_torrent` is called, as before.
- Unsafe: 4 in verify.rs, all with SAFETY notes that match the code (guard deref pair, thread pointer, mediator pointer). file_piece_map `fpm()` accessors and torrent_files `dir_read_name`/`toupper` are justified. The `shim::c_str(filename).as_ptr()` temporaries live to the end of their call statement (NUL-terminated copy); paths from readdir cannot contain NUL, so no truncation difference.
- Behaviour vs upstream: file_piece_map `new__2`/`reset__2` now take `&[u64]` (n_files = len; the `files.add(i)` -> slice index; `slice_from_raw_parts` handles null with n == 0); torrent_files walk helpers take `&[u8]`; `std::transform`/`back_inserter` replaced by `extend`/`push_back` loops with the same element order. No semantic change found.
- Tests: file_piece_map_test.rs changes are call-site only (six `new__2(...)` calls; `std::ptr::null(), 0` became `&[]`); no assertion or `//|` line changed. difftest-lib.rs change is one call site. Nothing removed or weakened. Line mapping: 0 differences in `//|`/`//@` sequences for all touched files.

## p6-u6 (completion.rs Cell -> Mutex)

### U6-1 LOW: only the two caches are made race-free; `blocks_` and `size_now_` are still written by the verify thread
`crates/libtransmission/src/completion.rs:368-375` (fields), `:665-690` (`add_block`, `set_blocks`)

`tr_torrent::VerifyMediator::on_piece_checked` (upstream torrent.cc:1664) runs on the verify thread and calls `set_has_piece` -> `tr_completion::add_piece/remove_piece`, mutating `blocks_` (a `tr_bitfield`) and `size_now_` with no synchronisation while the session thread reads them. U6 correctly fixes the item that was on the worklist (the `Cell`s), and the compile-time `Sync` test only covers those two fields. Make sure the "cross-thread Cells" item in handover/phase-6-wip.md is not read as "completion.rs is race-free"; add a follow-up (UB-triage note or a TSan run on a recheck while the session polls stats). Not a regression and out of this unit's scope.

### U6-2 LOW: the runtime stress test cannot discriminate the fix
`completion.rs:891-917`

`cache_concurrent_reader_writer` passes for any correct `get/set` on `Mutex` and has no old-type counterpart (it cannot compile against `Cell`). The real regression gate is `caches_are_sync` (:883), which does fail to compile before the fix (documented E0277 x2), so requirement (4) is met; just describe the stress test as a smoke test in the doc. Cosmetic: `caches_are_sync` is `#[allow(dead_code)]` and never run, which is fine for a compile-time check.

Checked, no finding:
- Each `get`/`set` locks once and releases before returning; no nesting, no lock held across other code, no deadlock path. Poisoning is handled with `unwrap_or_else(|e| e.into_inner())`, so no new panic path.
- The read-once change in `has_valid()`/`size_when_done()` (`let cached = ...get()`, `return cached.unwrap()`): correct, since `cached` is `Some` on that path; it removes a pre-existing `unwrap` race window. Upstream semantics (check, compute, set; two threads may both compute) kept.
- `block_info()` helper: one `unsafe`, SAFETY note correct; all 21 former deref sites are mechanical replacements; the removed `// SAFETY` lines are Rust-only comments.
- Line mapping: all `//|` and `//@` lines unchanged and in order (0 differences); only Rust lines changed. No test removed or weakened (two tests added).
