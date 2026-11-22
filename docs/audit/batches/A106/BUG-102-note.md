# BUG-101, BUG-102, F-102a: record of the coder (107-C102)

Worker 107-C102 (opus), COORD 107, cell A106. Branch A106-C102 from d0e7acab. Design
`BUG-100-101-102-drop-design.md`, review `BUG-100-101-102-drop-review.md` (M1-M5, S1-S7), OWNER Q1-Q3.
Line numbers: "base" = d0e7acab; otherwise the head of the commit named.
BUG-100 (per-field drop) is not in this task; it comes after RW-19c S4. Its DEV row (session.618 in the design; the
COORD allocates the final id) and the BUG-100 note in the `# Safety` of tr_sessionClose come with it.

## BUG-101 (DEV session.619)

`tr_session::new` / `new_with_rpc_func` return `*mut Self`: the pointer of the constructor's `Box::into_raw`, which
the now/queue/save timers capture. The trailing `Box::from_raw` block is gone (production unsafe -1), tr_sessionInit
uses the pointer as is (session.rs:4554), and the lock warning reads `config_dir_lock_.status()` on the field place
(no whole-session `&tr_session` while the timers may run). SB sees no conflict between the constructor's pointer and
tr_sessionInit's pointer. Whole-object `&mut self` calls on the session thread that overlap curl-thread reads remain the
RW-19d class (D-19061).
Test `bug101_constructor_returns_the_raw_session_pointer` pins the return type (fails on base: `Box<tr_session>`; log
C102-bug101-base-fail.log; passes after: C102-bug101-head.log). The SB evidence itself is the model pair
ctor_roundtrip (FAIL) / ctor_raw (PASS) in BUG-100-miri-model.rs: **written, not run** (no Miri run in this task).

## BUG-102 (DEV session.621, UB-session-554)

### The real byte race (base d0e7acab; lines at the C102c head in brackets)

A late done function on the session thread runs while the tr_sessionClose caller drops the members in
`drop(Box::from_raw(session))` (session.rs:6569). Three paths:
1. **Real byte race**: `onBlocklistFetched_owned` -> `tr_blocklistSetContent` (rpcimpl.rs:1403) -> session.rs 7251
   [7321] (reads `settings_` through `blocklist_enabled`, 1946), 7257 [7327] (writes `blocklists_`), 7261 [7331] (emits
   through `blocklists_`) vs the drop of `blocklists_` and `settings_` at session.rs:6569 [6610]. No happens-before
   edge: the session lock it takes (7247 [7317]) is not taken by the closer.
2. Torrent add by URL: `onMetadataFetched` -> `add_torrent_impl` -> `tr_torrentNew` (rpcimpl.rs:1421 [1421]) writes
   `torrents_` and reads `settings_`, `timer_maker_`, the event base, and unwraps `announcer_` (torrent.rs:5173; None
   after closeImplPart2: a panic) during the same drop. F-102a below.
3. A client done callback that fetches again reads `web_` (session.rs:2757 [2757]) during `tr_web`'s drop or after it (the
   field keeps a dangling `Some`): use after free. T4 shows it under ASan on the base
   (C102-bug102-asan-base-fail.log, C102-bug102-asan-base-fail-T4-uaf.txt: heap-use-after-free of `web::Shared` read
   at web.rs:741 from session.rs:2759 in the done function, freed by the closer in tr_sessionClose).

### Fix

closeImplPart2, after `udp_core_ = None`: `drop((*this).web_.take())` on the session thread (session.rs:6522 at the
fix commit). The tail no longer sets the promise inline: it queues a closure that drops a `ClosePromiseGuard`
(6531-6538), whose `Drop` sets the promise. The queue is FIFO (session_thread.rs push_back, swap, in-order run), and
the curl thread posts only before its join returns, so every done function posted by web_'s drop runs before the guard,
before `closed_future.wait()` returns, before the first member drop. web_ before ip_cache_ is upstream's order (BUG-99's
take still sees its done function queued during the join and run after the take, Weak dead). A later fetch sees no
web_ (session.rs:2757 `if let Some`, upstream `if (web_)`).

### Every curl-thread call into session state, and what it can wait on (OWNER Q1)

| curl-thread call | site (base) | session state it touches | what it can wait on |
|---|---|---|---|
| `now()` | web.rs:294 (deadline_reached), 799 (startShutdown, caller thread) -> session.rs:4082-4086 | none (`shim::time_now()`) | nothing |
| `clamp()` | web.rs:338 -> session.rs:4037-4046 | `tr_session::unique_lock` (session.rs:1666): registry lookup (`SESSION_LOOPS` std Mutex, session_thread.rs:796), then the session `RecursiveMutex`; reads `torrents_` by place | the registry mutex (short, never held across a callback); the session RecursiveMutex |
| webseed `on_data_received` (R-1) | web.rs:346 -> webseed.rs:663 (session lock), :678 (post) | the session `RecursiveMutex` (an Arc clone, no session read); `task_live` is false once `peer_mgr_` is dropped (Part2, before the join), so no post | the session RecursiveMutex; the post is non-blocking as below |
| `run()` (every done function) | web.rs:561 (`complete`) -> session.rs:4066-4076 -> `SessionLoops::run` (session_thread.rs:851) | none (the address is only the registry key, RW-31f S4c) | the registry mutex; the loop's work queue mutex; the loop `state` mutex in `activate` (ev_loop.rs:903). Off the session thread a non-blocking push, never a wait for the session thread |
| `cookieFile`, `userAgent` | web.rs:729-730 (`tr_web::create`, constructor thread) | settings | not called on the curl thread (stored in Config) |
| `proxyUrl`, `bind_address_V4/V6` | web.rs:754 (`fetch`, the caller's thread, BUG-15a) | settings / ip cache | not called on the curl thread (the Task carries them) |

The session thread holds none of these locks across `drop(web_.take())`: closeImplPart2 runs as the save timer's
callback, made at session.rs:6427 (base 6426) with no lock; `EvTimer::handleTimer` calls it with no lock held; the loop
calls timer callbacks after its `state` guard is released; Part1 and Part2 take no session lock; the registry and queue
mutexes are held only inside post/run/swap, never across a callback. So the join cannot deadlock, provided no other
thread holds the session lock while it waits for the session thread: the tr_sessionClose caller must not hold the public
`tr_sessionLock` (session.rs:4277) across the call (R-5: the curl thread would wait on the lock in clamp or
on_data_received, the session thread on the curl join, the caller on the promise). **Same before the fix and
upstream.** The `# Safety` of tr_sessionClose says so (C102c). **Condition**
(review M5): BUG-103 and RW-19d must not wrap closeImplPart1/2 in the session lock. It is in DEV session.621 and in the
SAFETY line of the `web_.take()` block.

### Can the closer still drop the session under a running closure? (OWNER Q1 (ii)): no, CLOSED (C102c)

`closed_future.wait()` has no expiry, so the closer never drops while the session thread is in the join or in a late
done function posted by the curl thread. The case 2193e455 left open (work that a late client callback queues behind
the guard ran while the closer dropped the members) is closed by the closed flag (addendum
BUG-102-closed-flag-addendum.md, review -review.md, worker 107-C102c): `SessionLoops::post_final` pushes the guard
closure and closes the session's registry entry under one registry lock (session.rs:6541, session_thread.rs:858).
Everything queued before it runs, in order, before the guard; a later post, post_final, or run from another thread is
refused like a miss and its closure dropped unrun on the posting thread (for a late callback: the session thread, before
the promise, with every member live). `run` on the session thread stays inline. The literal form (closed when the guard
closure runs) does not close it: a late callback in the guard's batch queues its work before the guard runs (M2).

**The class is CLOSED.** It rests on:
- T6 `bug102b_late_callback_post_is_refused_after_close` (container, plain and ASan): the work a late done function
  queues is dropped unrun on the session thread before H1. Sure base failure: `!w_ran` (W runs after the promise);
  under ASan W's read of `settings_` after the closer's drop of `timer_maker_` (declared after `settings_`) is a
  heap-use-after-free with no timing margin (review SHOULD 1).
- T7 `bug102b_post_final_refuses_later_posts` (portable): the registry contract (A before F; later post, post_final and
  off-thread run refused and dropped on the poster; on-thread run inline).
- T8 `bug102b_load_torrents_after_final_guard_returns_empty` (container): tr_sessionLoadTorrents after the final guard
  returns Ok(0) within 5 s; fails on the flag without the load change (hang).
- M1 (post_final without the close) and M2 (closed by the guard closure's body): each killed by T6.
- The waiter list (addendum sec. 3, updated, review MUST 2): tr_sessionInit and tr_sessionSet (mpsc Err), daemon
  `raw_speed_on_session_thread` (recv_timeout Err), tests (mpsc with timeouts): Err, no hang; tr_sessionLoadTorrents:
  returns 0 at once on a refusal (session.rs:6822-6826, DEV session.626); tr_sessionClose: its Part1 post precedes any
  close, a second concurrent close is excluded by its `# Safety` (it would now wait forever on its refused post
  instead of using freed memory; review SHOULD 5). No other run-and-wait API.
Evidence: docs/audit/batches/A106/C102e-*.log (C102c code built and run at ffd2557f: base-fail T6/T7 plain, T6 ASan heap-use-after-free, T8 fails with noB, M1/M2 killed by T6, head green, 20-run repeat 0 of 20 failed, ASan rc 0; production unsafe -2 vs 2193e455).
Also unchanged: a late closure that never returns hangs tr_sessionClose (before any member drop); a panic in a late
closure sets the promise through the guard. OWNER ruling (replaces review R-3): the guard is built just before
`post_final`, so a panic in closeImplPart2's tail before it (web_'s drop, the ip cache's drop) leaves tr_sessionClose
waiting at `closed_future.wait()` (no deadline: unbounded) instead of freeing the session under a detached curl thread;
not reachable today (Drop for tr_web discards the curl thread's panic, web.rs:806-809; tr_ip_cache's drop only reads
state and logs).

### Normal exit (review S1)

On the normal exit too a done function can be late: one posted just before web went idle (for example the stop
announce, C1/C3). `complete` posts the done function before it lowers the running count (web.rs:559-565), so when Part2
sees web idle the function is already queued, possibly behind Part2's own timer turn. Before, Part2 set the promise
inline and that function ran during the member drops. Now the guard is queued behind it, so it runs first.

### Normal-path close time (review M2)

Unchanged in substance. On the normal exit Part2's tail runs only when web is idle (session.rs:6475). Part1's
`startShutdown(10 s)` has set the deadline, so the curl thread leaves its loop right after its last task ends: back at
the loop top, `deadline_exists() && is_idle()` breaks (web.rs:629-630) without another `multi.wait`; an idle curl thread
is woken by startShutdown's notify (web.rs:801). The web_ join in Part2 is therefore immediate or a few microseconds:
the same join the closer did before inside tr_web's drop, now on the session thread. Added cost: one queue pass for the
guard closure (and any late done function, which before ran during the drops instead). Gate evidence to name for the
cell gate: close 300 with 0 lost plus a before/after tr_sessionClose duration (median and max), daemon loops 390/0,
signal parity with the 6 known lines (D-9305), GRPC session_close rows unchanged.

### Panic in a late done function

The unwinding batch (session_thread.rs on_work_available) drops the rest of its swapped-out Vec, the guard closure
included, so the guard sets the promise; the panic is re-raised at `session_thread_`'s join in the member drops, as
before. T5 shows it; its mutation (the promise set by a plain closure, no guard) hangs and T5 fails at its bound
(C102-bug102-T5-mutation.log: "tr_sessionClose hung ... Timeout", 60.13 s).

### Tests (src/tests/bug102_regress.rs)

- **T3** `bug102_late_done_runs_before_member_drops` (portable): a fetch to a silent server from the session thread;
  `tr_sessionClose(s, 1)`; H1 sends on a channel; `done` waits 2 s for it. Fails on base deterministically ("started
  dropping the members while a late done function ran": there `done` is posted only inside web_'s drop, after H1);
  passes after (H1 cannot fire before `done` returned; its send to the dropped receiver is ignored).
- **T4** `bug102_late_refetch_after_web_drop_is_a_no_op` (`cfg(target_os = "linux")`, container): as T3; then, whatever
  the 2 s wait returned, `done` sleeps 300 ms (a timing margin, not a hook) and calls `tr_sessionFetch` again. Asserts
  the refetch's done function never runs and nothing was dropped while `done` ran. Base: heap-use-after-free under
  ASan (above); fixed: web_ is None, the refetch is a no-op.
- **T5** `bug102_panicking_late_done_still_releases_close` (`cfg(target_os = "linux")`, container): `done` panics;
  tr_sessionClose (on its own thread, under catch_unwind) must come back with the panic within 60 s. No H1 wait in T5.
  Bound: expected about 7 s (1 s close deadline, at most about 1.1 s web join, 5 s wait for the panicked session thread
  at its join), more under ASan or load. The review's ~9.1 s figure included T3's 2 s H1 wait, which T5 does not have;
  the 10 s bound it criticised was too close to that. The mutation hangs forever, so any finite bound well above the
  expected time catches it: 60 s keeps the test exactly as strong (it still fails on every hang) and leaves room for a
  sanitized or loaded run. Passes on base by design (the promise was set inline): it is a mutation guard.
- BUG-99's tests re-run on the BUG-102 head (review S4): 5/5 pass (C102-bug102-head.log).

### H1 (test hook)

`session::close_hooks` (session.rs, right after tr_sessionClose): a `#[cfg(test)]` module with a static registry keyed
by session address, and one `#[cfg(test)]` call in tr_sessionClose right after `closed_future.wait()`. The entry is
removed when taken (it never fires for a later session at the same address); the closure runs with the registry lock
released; a send to a dropped receiver is ignored by the tests. It lands with BUG-102's tests (it was planned with
BUG-100's T2; BUG-100 is not in this task). Absent from non-test builds: C102-H1-absent.log (cfg grep and `nm`).

### Unsafe (production; D-685)

- BUG-101: -1 (the `Box::from_raw` block at the end of the constructor).
- BUG-102: +2 (`web_.take()` in closeImplPart2; `queue_session_thread` of the guard). The `set_value` block moves into
  `ClosePromiseGuard::drop` (moved: booked 0).
- BUG-102 closed flag (C102c): -2 vs 2193e455 (the guard's queue becomes the safe `SessionLoops::post_final`; the
  tr_sessionLoadTorrents `unsafe` block becomes the safe `SessionLoops::run`). Neither is a move (D-685): the replaced
  `unsafe fn`s did no unsafe operation on this path.
- H1: none.
- Tests: their own blocks, each with a SAFETY line (count-unsafe log).

## F-102a (DEV session.622, UB-torrent-002; own commit, review M1 / OWNER Q3)

Upstream comparison: onMetadataFetched (rpcimpl.cc:1705-1708) -> add_torrent_impl -> tr_torrentNew (rpcimpl.cc:1652)
-> tr_torrent::init -> `session->announcer_->addTorrent` (torrent.cc:1029). After closeImplPart2's
`announcer_.reset()` (session.cc:1505) that is a null dereference; between closeImplPart1's free loop (session.cc:1464)
and that tail it adds a torrent nobody frees. The port had the same two outcomes (a panic on
`announcer_.as_mut().unwrap()`, torrent.rs:5173 at base; or a leaked torrent whose session-thread work runs behind the
close promise). BUG-102 alone moves this before the member drops but does not remove it.
Fix: tr_torrentNew returns null (no duplicate) once `is_closing_` is set (torrent.rs:5340, read by place). The rpc
caller gets Error::CORRUPT_TORRENT (the existing answer for null and no duplicate; no new error string). This covers
the rpc path and client callbacks alike. Outside close nothing changes. Production unsafe +1 (the field read).
Test `f102a_torrent_add_fetched_after_close_began_adds_nothing` (`cfg(target_os = "linux")`, container): an rpc
torrent_add by URL to a local server that holds the response until a session-thread closure sees `is_closing_` (it
requeues itself until closeImplPart1 has run), then answers 200 with a valid metainfo. Asserts: tr_sessionClose returns
without a re-raised panic, `torrents_` is empty at H1, the rpc response is an error with no `torrent_added`, and the
torrent count is 0 in the callback. On the BUG-102 head it fails (torrent count 1 at H1: C102-f102a-base-fail.log);
after the fix it passes (C102-f102a-head.log). Whether the late done function lands before or after closeImplPart2's
tail is not fixed by the test; both outcomes fail on the base (added torrent, or the announcer panic) and both pass after.
