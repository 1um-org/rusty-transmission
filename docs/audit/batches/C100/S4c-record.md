# RW-31f S4c record: session loop registry (R1, RW-19 item 3 run/queue/lock part, base without the session)

Worker 104-S4c2 (opus), COORD 104, cell C100. Branch C100-S4c on dce32b87 (chain S3 -> S4b -> S4a). Code commit
afb5d286. Design: RW-31f-design.md r4 sec. 2.6, 2.7, 2.9, 4 "S4c", 5, 6. Load at start 2.15 (1 min), during runs
3-11, at end 2.94; free disk 50 GiB at start, 45 GiB at end.

## 1. Per design item

| item | done | where |
|---|---|---|
| `SessionLoops` registry (sec. 2.7): `static SESSION_LOOPS: Mutex<Vec<(usize, SessionPoster)>>`, `SessionPoster { shared, work, base, session_mutex }` | yes | session_thread.rs, new Rust-only section after `create()` |
| registration right after the Box exists, before anything can queue | yes, first statement of the existing `unsafe` block after `Box::into_raw` (before web, announcer, rpc server) | session.rs 8502-8503 |
| `post` pushes and activates while holding the registry lock | yes (`SessionPoster::push` under the guard) | session_thread.rs `SessionLoops::post` |
| `run`: decide under the lock, run inline only after release (G8) | yes | `SessionLoops::run` |
| `unique_lock`: registry clone first, release, then lock; fallback = today's field read | yes (`SessionLoops::session_mutex` returns the clone; the guard is made after the registry lock is gone) | session.rs 2021-2025 |
| Drop order: is_shutting_down; loopexit; Deadline wait; unlock (BUG-84); loopexit; join; **registry removal (Arc::ptr_eq of Shared)**; **work event freed**; local Arc dropped; get_mut + drain | yes; removed entries dropped after the registry lock is released | session_thread.rs Drop 456-467 |
| miss rules | sec. 3 below | |
| rpc_server 644, 2138, 2246; peer_io 1153; tr_udp 66-67 via the registry | yes | sec. 2 |
| optional tr_sessionClose site | done (-1) | session.rs 6872-6873 |
| T10 hook (`#[cfg(test)]`) between the join and the removal | yes, per-object field `after_join_hook_` (cfg(test)), not a global (tests run in parallel) | session_thread.rs 710-712, 456-459 |
| key = address, grep for other threads holding `*mut tr_session` past tr_sessionClose | done, none found (sec. 6); no generation needed | |
| RW-19 items 1, 12, data part of 3 | not done (RW-19c, D-10600 Q1) | |

## 2. Hunks (line ranges on afb5d286; base dce32b87 ranges first)

session.rs (granted ranges A98 1941-1963, 2019-2027, after 8494, optional 6867-6871; B101 547-662 and A91 ~4404-4410,
~8594 untouched):
- 1943 -> 1943: SAFETY text of `queue_session_thread` (unsafe fn kept).
- 1946-1947 -> 1946: body = `SessionLoops::post(this as usize, ..)`; inner `unsafe` block gone (-1).
- 1957 -> 1956: SAFETY text of `run_in_session_thread`.
- 1960-1961 -> 1959: body = `SessionLoops::run(this as usize, ..)`; inner `unsafe` block gone (-1).
- after 2022 -> 2021-2025: `unique_lock` registry-first (+5 lines; the fallback block unchanged).
- 6869-6870 -> 6872-6873: tr_sessionClose `TR_ASSERT!(!SessionLoops::am_in_session_thread(addr).unwrap_or(false))` (-1).
- after 8498 -> 8502-8503: registration inside the existing `unsafe` block right after `let this = this_ptr;` (the
  design's "after 8494" is the end of the Box literal at 8494; the statement went 4 lines lower, into the block that
  already holds the "no other reference exists yet" SAFETY, so no new `unsafe` was needed).

rpc_server.rs: 643-646 -> 643-646 (`debug_assert_session_thread` through the registry, -1); 2137-2138 -> 2137-2140
(start_retry_timer: fresh `EvTimerMaker` on the registry's base, F12, -1); 2245-2246 -> 2247-2248 (start_server base, -1).
peer_io.rs: 1152-1153 -> 1152-1153 (base through the registry, -1).
tr_udp.rs: 66-68 -> 67-70 (base through the registry; the `unsafe` block moves into the closure for the
`on_readable` call, SAFETY text unchanged; 0).
session_thread.rs (C100 file): trait method `register_session_loop` (114-118); `after_join_hook_: None` in `new`
(371-372); work event `.map(Arc::new)` (380-381, 390-391); Drop hook + removal (456-467); field type
`Option<Arc<ActiveEvent>>` + hook field (704-712); `register_session_loop` impl (729-739); registry section (752-876);
test module `rw31f_s4c_registry_tests` (946-1138).

## 3. Registry-miss rule per caller

| caller | miss | when it can miss |
|---|---|---|
| `queue_session_thread` / `SessionLoops::post` | closure not run, dropped on the caller after the registry lock is released, `tr_logAddDebug` line; returns false | curl thread racing tr_sessionClose (P4; before: `unwrap()` on a gone object / use after free); never on the session thread (entry outlives its loop) |
| `run_in_session_thread` / `SessionLoops::run` | same | same |
| `unique_lock` | today's `addr_of!((*this).session_mutex_)` clone (sound under the caller's live-session contract) | only during construction (before registration) or drop (after the session thread object is gone), on that thread. Measured: 0 misses over 311 tests (session_thread, rw31f, rpc_server, rpc_test, bug80b, web_test, webseed, rw10_webseed, bug72, tr_udp, peer_io, handshake, utp, announcer_udp, session_test) with a temporary `#[track_caller]` + eprintln on the fallback, run with `--nocapture` (ci-logs/C104-S4c-unique-lock-misses.log, rc 0; instrumentation reverted, not committed) |
| rpc_server `debug_assert_session_thread` | not checked (the session thread is gone, nothing runs on it) | after the join; before: the field was still `Some` there |
| rpc_server start_retry_timer | `EvTimerMaker::new(null)`: timer never starts (Bridge::find None) | not reachable while the server lives (server is dropped before the session thread) |
| rpc_server start_server, peer_io io watch, tr_udp watch | null base: the existing null-base path (no server / no watch) | same |
| tr_sessionClose assert | `unwrap_or(false)`: assertion holds | not reachable (registered) |

## 4. Unsafe (scripts/count-unsafe.sh per file; ci-logs/C104-S4c-unsafe-before.log / -after.log, rc 0 / 0)

| file | before | after | delta | note |
|---|---|---|---|---|
| session.rs | 261 | 258 | -3 | queue, run blocks; tr_sessionClose assert (optional site) |
| rpc_server.rs | 8 | 5 | -3 | 644, 2138, 2246 |
| peer_io.rs | 41 | 40 | -1 | |
| tr_udp.rs | 15 | 15 | 0 | block kept for `on_readable` (H7 (b)) |
| session_thread.rs | 4 | 9 | +5 | all in the new test module (production 4 -> 4: registry adds none) |
| TOTAL | 2024 | 2022 | -2 | production -7 (design target -7 with the optional site), tests +5 |

SAFETY texts written or changed:
- session.rs `queue_session_thread`: "kept an `unsafe fn` (its callers are not made safe, RW-31f design r4 sec. 2.11);
  RW-31f S4c (R1): `this` is only the session loop registry key, never dereferenced, so a caller on another thread (the
  curl thread) forms no reference into the session; a miss drops `func` unrun on the caller (design r4 sec. 2.7)".
- session.rs `run_in_session_thread`: same, plus "on the session thread `func` runs inline, elsewhere it is queued".
- tr_udp.rs: unchanged text, now above the line whose `unsafe` is in the closure.
- tests: T10 AssertSend ("moved whole into the dropping thread"), R1 test (4 blocks, each with its note).

## 5. Tests (all own; logs in ci-logs/, rc files beside them)

| run | result |
|---|---|
| build `cargo test -p libtransmission --lib --no-run` (C104-S4c-build.log) | rc 0, 0 warnings |
| session_thread / SessionThread / rw31f_s4c / rw31fS4c filter (C104-S4c-session-thread.log) | 36 passed, 0 failed (p6 3, bug84, BUG-94 R94a, bug80b 3, cache_session_thread, rw18 inline, the 3 new) |
| `--lib rw31f` (C104-S4c-rw31f.log) | 91 passed (88 + 3 new), 0 failed |
| `--lib rw31c_ rw31d_` (C104-S4c-rw31cd.log) | 243 passed, 0 failed, 386 s, load 4.9 at start / 3.2 at end; no flake |
| rpc_server rpc_test bug80b web_test webseed rw10_webseed bug72 tr_udp peer_io handshake utp announcer_udp (C104-S4c-touched.log) | 175 passed, 0 failed, 2 ignored (pre-existing `#[ignore]`) |
| `cargo fmt --all --check` (C104-S4c-fmt.log) | rc 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` (C104-S4c-clippy.log) | rc 0 |
| devcheck (C104-S4c-devcheck.log) | rc 0, 0 findings |

New tests (session_thread.rs `rw31f_s4c_registry_tests`; no existing test line changed, tests/mod.rs untouched):
- `rw31f_s4c_registry_hits_and_misses_without_a_session` (session-less, fake address): post/run hit, run inline on the
  loop thread, mutex/base/thread lookups, misses on an unknown address and after the drop (closure dropped unrun on the
  caller), registry's mutex clone released with the entry.
- `rw31f_s4c_t10_post_after_exit_is_dropped_on_the_dropping_thread` (T10): post from a third thread inside the
  after-join hook lands and is dropped unrun on the dropping thread; a post after the removal misses and is dropped
  on its posting thread. Mutation N (drain moved before the registry removal): FAILED (destructor panics at the
  `Arc::get_mut` debug_assert: the entry still holds the shared state) (C104-S4c-mutation-N.log, rc 101). Reverted.
  Note (104-RV8): mutation N fails only at that `debug_assert!` on `Arc::get_mut`, not at a T10 assertion. In a release
  build the drain would be skipped (`get_mut` None), the landed closure would stay in the queue and be dropped with the
  shared state on the dropping thread, when the removed entry and `self.shared_` go; T10 would pass. T10 pins mutation N
  in debug builds only.
- `SessionTest_rw31fS4cR1CurlLikeThreadQueuesWhileTheSessionThreadHoldsTheSession` (R1 regression): the session thread
  holds `&mut tr_session` in a callback and takes `session_thread_` out of it; a curl-like thread queues 10 000
  closures by the session pointer; all run in order on the session thread; then `unique_lock`'s registry clone is the
  session's own mutex. Mutation M-R1 (queue_session_thread back to `(*this).session_thread_.as_deref_mut().unwrap()
  .queue(..)`): FAILED, the curl-like thread panics at session.rs:1946 (C104-S4c-mutation-MR1.log, rc 101). Reverted.

Miri: not run (scripts/miri.sh builds a nightly sysroot and the whole lib under Miri in target/linux-nightly; not
quick). Command: `MIRI_ONLY=rw31f_s4c_registry_hits_and_misses_without_a_session scripts/miri.sh
session_thread::rw31f_s4c_registry_tests`. Whether it runs is open: the test needs no tr_session, curl or FFI, but it
spawns the session thread and runs the Rust loop (mio epoll + eventfd), which Miri supports only in part; the T10 test
is the same shape.

## 6. Key = address: other threads holding a `*mut tr_session` past tr_sessionClose (design sec. 2.7 grep)

Production `thread::spawn` sites in crates/libtransmission/src: session_thread.rs:397 (session thread, joined in its
Drop before the removal), web.rs:736 (curl thread, joined by `Drop for tr_web` during the session's field drops),
verify.rs:624 (verify thread, detached, but `tr_verify_worker::destructor` waits until it has ended; run by
closeImplPart1's `verifier_ = None` and by Drop), port_forwarding_upnp.rs:519 (holds the miniupnpc handle, no session),
subprocess_posix.rs:46 (child reaper, no session). All others are in `#[cfg(test)]` code. None holds a session pointer
past the free, so the key stays the address (no generation).

F12 grep (design sec. 6, rpc_server row): no test puts a different `TimerMaker` into `tr_session::timer_maker_`; it is
set only in `new_with_rpc_func` (session.rs:8435); the other `timer_maker_` fields (peer_mgr, ip_cache test mocks) are
not the session's.

## 7. Departures

- D1: the registry holds `Option<Arc<ActiveEvent>>` (the work event field became `Option<Arc<ActiveEvent>>`), not an
  `ActiveEventHandle`: ev_loop.rs is not in the S4c grant. The registry's clone is dropped (removal) before the field is
  cleared, so the field's drop is still the `event_free`, at the same point of the order.
- D2: registration is a trait method `tr_session_thread::register_session_loop` (`#[doc(hidden)]`), as session.rs holds
  only `Box<dyn tr_session_thread>`.
- D3: the registration statement sits at 8502 (first statement of the existing unsafe block), 4 lines below the "after
  8494" point, to stay under the existing SAFETY note (0 new unsafe).
- D4: T10 hook is a `#[cfg(test)]` field of the object, not a global, so parallel tests cannot fire each other's hook.
- D5: unique_lock misses were logged by temporary instrumentation (not committed) rather than a permanent debug log.
- D6: `SessionPoster` has no `loop_thread: ThreadId` field (design r4 sec. 2.7 lists one); `SessionLoops::run` and
  `am_in_session_thread` use `shared.am_in_session_thread()`, which reads the same `thread_id_` OnceLock, set in
  `tr_session_thread_impl::new` before it returns (so before any registration): same behaviour, one copy of the id.
- No new `[deviation: ..]` id; S5 writes the rows of design sec. 6 (session_thread "Drop: registry removal and
  work-event free between the join and the drain"; session "loop registry (R1) and queue/run miss rule"; rpc_server
  F12 row with the grep result above).

## 8. For S5 / open

- Stale text outside the grant: rpc_server.rs doc comment above `debug_assert_session_thread` (line 635) still says the
  check reads `session_thread_` and "would fail" after the join; with the registry it is skipped after the join.
- `tr_session::am_in_session_thread` (session.rs:1909) still reads the field; not in the grant, not on a curl-thread path.
- `WebMediator::run` (session.rs ~4442, A91 range) now reaches the registry through `run_in_session_thread`; its own
  SAFETY text ("session_ is live") is untouched.
- Stale comments on R1 call sites outside the grant (104-RV8): webseed.rs:280-289 (`run_in_session_thread` SAFETY text:
  "it and its `session_thread_` are live", "the field is used through a place") and webseed.rs:649 (doc of the curl-thread
  data callback: "the hand-off uses only the session's `session_thread_` field, through a place"). Since S4c the
  hand-off goes through the session loop registry by the session address and reads no session field; S5 rewords both.

## 9. Review fixes (104-RV8, 104-RV9, 104-M1)

Worker 104-S4cf (opus). Code commit ed259640 on 01427766. Load (1 min) 15.2 at start, 21.8 / 21.1 at start / end of the
rw31c_/rw31d_ run, 22.9-34.1 during fmt/clippy/Miri (other tracks' jobs), 16.7 at end; free disk 72 GiB.

| finding | severity | fix | evidence |
|---|---|---|---|
| 104-RV9: a panicked session thread made `join().unwrap()` panic in Drop before the registry removal; the stale entry tripped the `register` debug_assert for a later session at the same address, and in release `find` returned the dead entry and that session's posts were lost | LOW | session_thread.rs 454-472: the join result is kept; hook, registry removal, then on `Err` `resume_unwind(payload)` (the panic is still propagated, as before); normal path unchanged: join -> removal -> work event -> drain | new test `rw31f_s4c_rv9_panicked_session_thread_is_removed_from_the_registry` (session_thread.rs 1088-1135): a queued closure panics on the session thread, Drop under `catch_unwind` (an unwind, no crash signal, no abort), then every lookup misses, the payload is the thread's own, and a second session thread registers at the same address and its post runs. Mutation RV9 (S4c form `join().unwrap()` before the removal): FAILED at "RV9: the panicked loop is still registered" (`Some(false)` vs `None`), C104-S4cf-mutation-RV9.log rc 101; reverted |
| 104-M1: Miri stopped at `can't call foreign function 'signal'` (session_thread.rs:559) in the session-less registry test | design requirement | session_thread.rs 566-570: `#[cfg(not(miri))]` on the `libc::signal(SIGPIPE, SIG_IGN)` statement, with a comment (as the `cfg(miri)` seams in tests/a44_ub_regress.rs, quark_test.rs, peer_mgr_wishlist_test.rs); native builds unchanged | `MIRI_ONLY=rw31f_s4c_registry_hits_and_misses_without_a_session scripts/miri.sh session_thread::rw31f_s4c_registry_tests`: "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2125 filtered out; finished in 3.47s", classified clean, no UB, no unsupported op (C104-S4cf-miri.log with the per-test output, .rc 0); ci-logs/miri-p4.log restored |
| 104-RV8: record gaps | doc | D6 (sec. 7), mutation N note (sec. 5), webseed stale comments (sec. 8) | this file |

Runs after the fix (ci-logs/C104-S4cf-*, rc files beside them):

| run | result |
|---|---|
| session_thread / SessionThread / rw31f_s4c / rw31fS4c (C104-S4cf-session-thread.log) | 37 passed (36 + rv9), 0 failed, rc 0 |
| `--lib rw31f` (C104-S4cf-rw31f.log) | 92 passed (91 + rv9), 0 failed, rc 0 |
| `--lib rw31c_ rw31d_` (C104-S4cf-rw31cd.log, load C104-S4cf-rw31cd.load) | 243 passed, 0 failed, 382.8 s, rc 0 |
| `cargo fmt --all --check` (C104-S4cf-fmt.log) | rc 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` (C104-S4cf-clippy.log) | rc 0 |
| devcheck (C104-S4cf-devcheck.log) | rc 0, 0 findings |
| count-unsafe (C104-S4cf-unsafe.log) | rc 0; TOTAL 2022 -> 2022 (delta 0); session_thread.rs 9 -> 9 |

No existing test line changed; the payload check sits after the registry checks so that mutation RV9 is killed by the
registry assertion, not by the payload type.
