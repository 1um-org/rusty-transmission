# BUG-102 addendum: the closed-flag form (design only)

Worker 107-D102b (opus, designer), COORD 107, cell A106. Base 2193e455 (A106-C102: BUG-101, BUG-102, F-102a). Lines
are those of 2193e455. Inputs: BUG-102-note.md ("Remaining limit"), BUG-100-101-102-drop-design.md sec. 4.

## 0. Verdict

(a) holds: production unsafe -1 (the guard's queue becomes a safe registry call). (b) holds: no in-tree waiter can hang
on a refused post. (c) holds: no closure that runs today on the normal path is refused. **So the flag goes in**, with one
correction: the literal form, where the queue closes *when the guard closure runs*, does not close the limit. A late
callback C runs in the same batch as the guard and before it (FIFO, session_thread.rs:650-657). The work W that C queues
lands in the fresh queue *before* the guard runs, so a flag set by the guard's run accepts W, and W runs after the
promise. The queue must close **when the guard is enqueued**: one registry call pushes the guard and marks the entry
closed under the registry lock (`post_final`). Everything already queued still runs, in order, before the guard: C1-C10
and C11. Anything posted after that is refused. Sec. 6 gives the mutation that shows the gap.

## 1. Lines to change

session_thread.rs (registry only; `tr_session_thread_impl::queue/run`, 513-549, are not gated: no production caller
reaches them except through the registry; the grep shows only the trait's `queue__2/run__2` defaults and tests):
- 777-784 `SessionPoster`: add `closed: bool` (true once the final post was accepted; written only under the registry lock).
- 743-751 `register_session_loop`: `closed: false`.
- 829-847 `post`: the match arm `Some((_, p)) if !p.closed => push`; a closed entry takes the miss path (refused).
- 851-873 `run`: the on-thread arm (855, inline) is unchanged. The push arm (856-859) becomes `if !p.closed`; a closed
  entry takes the miss path.
- 821-824 `missed`: its log text gains "or closed" (or a second debug line). Its drop point is unchanged.
- new `post_final(addr, func) -> bool` after `post`: under the lock, find the entry with `iter_mut`, `push(func)`, set
  `closed = true`. On a miss it behaves like `post`.

session.rs:
- 6531-6533: `crate::session_thread::SessionLoops::post_final(this as usize, Box::new(move || drop(guard)));`. It is a
  safe call (the address cast is safe), so the `unsafe` block and its SAFETY line go: **production unsafe -1**.
  `ClosePromiseGuard` (6536-6545) is unchanged. A miss can't happen on the session thread; if it did, the guard would be
  dropped and the promise set, as now.
- 6528-6530 comment: "... queued as the final post the session loop accepts; later posts are refused".
- 6596-6599 (SAFETY of the Box drop): drop "remaining limit: ..."; say "the session loop accepts no post after the
  guard (session_thread.017), so no closure runs on the session thread while the members drop".
- 1589 and 1603 (SAFETY comments of queue_session_thread / run_in_session_thread): "a miss **or a closed loop** drops
  `func` unrun on the caller".

shim/conc.rs and ev_loop.rs: no change. The work event's `activate` (ev_loop.rs:1307 -> 903) is simply not called for
a refused post.

Optional, doc only: rpc_server.rs:573, holder (2), "or refused after the close point (on the session thread)".

## 2. Where a refused closure is dropped, and what it captures

A refusal uses the existing miss path. `missed` (821-824) drops the closure on the **posting thread**, after the
registry lock is released (840-845, 868-870), so a Drop that posts again doesn't deadlock: it is refused again and ends.
Who can post after `post_final`:
1. A late callback C (a client's `tr_sessionFetch` done, a `tr_rpc_request_exec` callback, an internal done function).
   It runs on the **session thread**, before the guard, so before the promise. Its refused W is dropped there, on W's
   home thread, with no closer running. Rc, `rc::Weak` in Send wrappers (`AssertSend` shim/ptr.rs:404, `SessionWeak`
   rpc_server.rs:578, `QueuedSteps` webseed.rs:217, `LeakUnrun` web.rs:66): dropped on the thread they belong to. Raw
   session pointers (`SessionPtr`, session.rs:1571): no drop glue. Drops that touch session state: the session is
   fully live (no member dropped yet), so a Drop that reads it is sound, as a run would have been.
2. The closer during the member drops: no field's Drop posts. The full poster grep (session.rs, torrent.rs, tr_lpd.rs,
   webseed.rs, rpc_server.rs, peer_io.rs, tr_udp.rs, torrent_magnet.rs, daemon.rs) has no Drop impl. Their owners
   (torrents, lpd_, dht_, udp_core_, rpc_server_, cache) are gone after Part1/Part2.
3. A client thread during tr_sessionClose: excluded by its contract (session.rs:6565, upstream's). Even then the drop
   is a miss-path drop of a `Send` closure, which is what a post after `session_thread_`'s drop already does today.
   One caveat for this excluded case: an rpc_server `run_in_session` closure dropped there could change a
   `SessionWeak` count off the session thread (rpc_server.rs:572-578).

## 3. Posters that wait

| API (lines) | waits on | refused post |
|---|---|---|
| tr_sessionInit (session.rs:4561, 4570, 4602) | mpsc `done_rx.recv()` | Sender dropped with the closure: `recv` returns Err, no hang (and never after a close) |
| tr_sessionSet (5366, 5377, 5388) | mpsc `recv()` | same: Err, returns; on the session thread it runs inline, never refused |
| tr_sessionLoadTorrents (6803-6817; C102c head 6822-6826) | `shim::Promise` on the caller's stack, `wait()` (conc.rs:482-485) | **returns 0 at once** (OWNER, review MUST 1, DEV session.626): `SessionLoops::run` returns false on a refusal, after `missed` dropped the closure (the only holder of the promise pointer) on the caller, and the function returns the empty result before the wait. Without that change it would hang (the promise is neither set nor dropped; Broken only by Drop, conc.rs:461-468). Test T8 |
| tr_sessionClose (6575-6590) | `shim::Promise` `wait()` | its Part1 post is before any close. A second close is excluded |
| daemon `raw_speed_on_session_thread` (daemon.rs:461-475) | `recv_timeout(5 s)` | Sender dropped: Err at once, 0.0. Caller `report_status` (712-713) is the daemon main thread, which is also the closer (SessionGuard::drop, 96-102): never during close |
| tests: torrent.rs:8525 barrier, rw31f R1 (session_thread.rs:1150-1199), bug102 `start_late_fetch` sid (bug102_regress.rs:132-149) | mpsc with timeout | not near a close; a refusal would give Err, not a hang |

Updated waiter list (MUST 2, C102c): every waiter returns on a refused post; none hangs. No `queue_session_thread` caller waits. No other run-and-wait API exists in libtransmission, daemon or utils (grep of
`run_in_session_thread`/`queue_session_thread`/`SessionLoops::{post,run}`).

## 4. In-tree callers that could post late from a client callback

- Client callbacks run on the session thread, where `run_in_session_thread` is inline (session_thread.rs:855,
  864-866). So only a *queued* post can land behind the guard: `tr_session::queue_session_thread` (session.rs:1591)
  or an API that queues.
- Production queuers: session.rs:6494 (Part2's timer drop: before the guard), 6533 (the guard), 7934 (`cache_read`:
  `cache` is None after Part1, so it returns EIO first), webseed.rs:764 and torrent_magnet.rs:751 (need a live
  torrent: freed in Part1; F-102a stops new ones). session.rs:4074 (curl thread, joined before the guard).
- daemon: `run_in_session_thread` only (daemon.rs:466), from the main thread. No `tr_sessionFetch` or
  `tr_rpc_request_exec` use. Its RPC callback (`on_rpc_callback`, daemon.rs:663-) only requests a stop (flag + Waker).
- utils: no session API use (grep empty).
- rpc_server: `tr_rpc_request_exec__2` (rpc_server.rs:1575). Its reply closure (1545-1572) returns once the token finds
  no server (rpc_server_ is None after Part1), with no post. `run_in_session` (707-720) is called from setters and
  `start`, and is inline on the session thread.
- rpcimpl: the batch callback (rpcimpl.rs:2360) only aggregates and calls the client callback.
- Tests only: bug102 T4 refetch (bug102_regress.rs:130, a no-op: web_ None). **BUG-100's planned T2** (design sec.
  7.2) requeues `R` behind the promise on purpose. With the flag, R's first requeue after `post_final` is refused, so
  T2 must panic another way (e.g. a test field Drop). BUG-100 has not landed; COORD to note on its brief.

So no production code posts late. The flag protects the client case the note leaves open.

## 5. Upstream

- session-thread.cc:205-212 `queue`: always `emplace_back` + `event_active`; 214-224 `run`: inline on the thread, else
  queue. No closed state. session.h:580-590 forward to `session_thread_`.
- ~tr_session_thread_impl (175-192): loopexit of the steady loop, then up to `Deadline` (5 s) for the second loop
  `event_base_loop(evbase, 0)` (262), which "gives pending tasks a chance to finish": work posted before it ends runs.
  After the join, `work_queue_` (290) is destroyed with its pending functions unrun, then `event_free` and
  `event_base_free`.
- libevent: `event_active` (event.c:2901-2916) only marks the event active. Nothing runs without a loop. A loop
  without EVLOOP_NO_EXIT_ON_EMPTY exits when no events remain (1980-1985). `event_base_free_` (838-) cancels pending
  and active callbacks without calling them (event_base_free_queues_ 814-833, cancel_single_callback_ 777-812; only
  finalizers run).
- So upstream runs a late callback's queued work on the session thread while ~tr_session destroys the members before
  `session_thread_` (session.h member order; session.cc:1533 `delete session`). A post after `session_thread_` is
  destroyed is a use after free. The flag turns the first into "dropped unrun" (as upstream's own leftover queue) and
  keeps the second as today's miss. It deviates: UB-session-554 gains one sentence.

## 6. Tests (written first) and DEV rows

**T6 `bug102b_late_callback_post_is_refused_after_close`** (`#[cfg(target_os = "linux")]`, container, normal and ASan;
on the base it reads freed memory). New file `src/tests/bug102b_regress.rs` + one `pub mod` line in src/tests/mod.rs.
It copies `silent_server`/`accept_within` from bug102_regress.rs (private there; or COORD rules that file editable).
- Session from the fixture, taken out (`this.session_ = null`, as T3). `seq: Arc<AtomicUsize>`. H1
  (`close_hooks::set`) stores `h1_at = seq++` and sends on `hk`.
- Fetch to the silent server from the session thread (as `start_late_fetch`). `done` records calls, thread and
  `did_timeout`, then `tr_session::queue_session_thread(sp, W)` and returns.
- W captures `Probe { tx }`. `Probe::drop` sends `(thread id, seq++)`. W's body sets `w_ran`, then
  `hk_rx.recv_timeout(2 s)` (Ok -> `during_drops = true`), sleeps 300 ms (timing margin, as T4), then reads one byte of
  a heap-backed `settings_` field through the raw pointer (`ptr::read_volatile`). `settings_` (3372) is declared before
  `session_thread_`, so on the base it is already dropped by then.
- `tr_sessionClose(s, 1)`. Asserts: `done` ran once, on the session thread, with `did_timeout`; `!w_ran`;
  `!during_drops`; the probe dropped exactly once, on the session thread, with its seq < `h1_at`.
- Base (2193e455): W runs after H1, so ASan reports heap-use-after-free (asan.sh rc != 0), and without ASan `!w_ran`
  fails. On the base the closer's `session_thread_` drop waits for W (Deadline 5 s, then join), so the test ends.
  Fixed: W is refused inside `done`, and the probe drop precedes H1. LSan: the refused W and its probe are freed, and
  the fetch's done closure is the class T3/T4 already accept. Nothing new.
- Mutations that must fail: (M1) `post_final` without `closed = true`; (M2) the literal form, closed by the guard
  closure's body instead of at enqueue. In both, W runs after H1.

**T7 `bug102b_post_final_refuses_later_posts`** (portable, host). `tr_session_thread_impl::new()`, then
`register_session_loop(addr, ..)`. Steps: `post` A; `post_final` F; `post` B returns false; `run` B' from a spawned
thread returns false. B and B' are dropped on their posting threads. A runs before F, and F runs. Drop the thread object.
Hang-loop row: `"bug102b_regress|libtransmission|tests::bug102b_regress|--lib|15|8|"`.

DEV: **session.621 amended** (same unit, not on `port` yet). Lines 6522, 6531, 6538, 6600. Appended text: "the guard's
closure is the final post the session loop accepts (SessionLoops::post_final): work a late callback queues after it is
refused and dropped unrun on the posting thread (the session thread, before the promise), not run while
tr_sessionClose drops the members (upstream runs it during ~tr_session); tests tests::bug102b_regress". **New DEV
session_thread.017** (free on port and on this branch), for the other file:
`crates/libtransmission/src/session_thread.rs | SessionPoster, post, post_final, run | p6-fix |
libtransmission/session-thread.cc:205-224 | BUG-102: a registry entry can be closed by post_final (push + close under
the registry lock); later post/run-from-another-thread calls are refused like a miss and drop the closure on the
caller after the lock is released; run on the session thread stays inline; upstream's queue has no closed state`.

Sketch (session_thread.rs):
```rust
pub(crate) fn post_final(addr: usize, func: tr_session_thread_impl__callback) -> bool {
    let missed = {
        let mut loops = session_loops();
        match loops.iter_mut().find(|(a, _)| *a == addr) {
            Some((_, p)) if !p.closed => { p.push(func); p.closed = true; None }
            _ => Some(func),
        }
    };
    match missed { None => true, Some(func) => { SessionLoops::missed(addr, func); false } }
}
// post:  Some((_, p)) if !p.closed => { p.push(func); None }   _ => Some(func),
// run:   Some((_, p)) if p.shared.am_in_session_thread() => Ok(func),
//        Some((_, p)) if !p.closed => { p.push(func); return true; }   _ => Err(func),
```
Unchanged: a late closure that never returns still hangs tr_sessionClose (before any member drop); a panic in C still
drops the guard with its batch (session_thread.rs:655-657), which sets the promise.
