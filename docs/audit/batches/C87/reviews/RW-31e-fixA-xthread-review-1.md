# RW-31e session_close fix (fix A): cross-thread drop review 1 (D-19029 (4), D-19041)

Reviewer: opus worker of COORD 87 (wrote none of the code). Commit reviewed: 8aa11a79 on branch C87g (`git show 8aa11a79 -- crates`),
on top of the accepted review `RW-31e-xthread-review-1.md` (commit 48844531). Inputs read: RULEBOOK-OPS.md, D-19029,
`RW-31e-session-close-analysis.md`, the commit's DEV daemon.257/258/259 and UPSTREAM_BUGS UB-daemon-001 rows, the fixer note's
"session_close fix" section; daemon.rs and daemon_posix.rs at 8aa11a79; `raw_speed_on_session_thread` (daemon.rs:451-465);
`sessionClose` (rpcimpl.rs:2197-2201). No build or run was needed.
Line numbers: crates/daemon/src/daemon.rs and daemon_posix.rs at 8aa11a79.

## Verdict: ACCEPT

The session thread's only daemon action is now one atomic store on an object that outlives its join; every libevent call, the
Waker wake and the loopexit are on main. No use after free, no cross-thread drop, no blocking libevent call under a lock, no new
wait between main and the session thread. DEV daemon.257 stays fixed by construction (the session thread no longer reaches even
the Waker). One residual race remains (section 3); it is not a memory-safety race, it is the reference's own, and the commit does
not make it worse, but the records state its window too narrowly (note 1). No required changes.

## 1. Ownership / thread table: rows changed by 8aa11a79

Threads as in review 1: **M** = main, **S** = session thread, **TS** = `tr-signals`, **L** = other library threads. Rows not
listed are unchanged from review 1 (DaemonRt Box, mio::Poll, Events, Signals, SigState, poll-fd event, event base, watch dir +
bridge, session, `tr-signals`, PID file, per-round DaemonRt of `stop_racing_teardown_is_harmless`).

| Object | Created / owned by | Threads that can use it | Dropped / freed by, when | Why safe |
|---|---|---|---|---|
| `StopHandle.requested` (`AtomicBool`) | M, field of `DaemonRt` daemon.rs:205 | **S**: store only, `request_deferred` daemon.rs:194-196 via `on_rpc_callback` :652. **M**: store in `request` :185 (signals via `stop()` :766-768, and the tick :644); Acquire loads in `periodic_update_cb` :643 and `poll_fd_cb` daemon_posix.rs:122 | M, with the Box (after S's join in `tr_sessionClose`) | Atomic; the flag publishes no other data (the stop reads nothing S wrote), so Release/Acquire is more than enough (Relaxed would be correct too). Coherence makes the store visible to a later load on M; at worst one tick later. A store after M stopped reading (dispatch returned, status event freed at :861) is a write into the live Box that nobody reads: harmless. |
| `StopHandle.waker` (`OnceLock<mio::Waker>`, own eventfd) | M, set in `SigGuard::state` daemon_posix.rs:168-172, before `tr_sessionInit` | **M only now**: `request()` from `poll_fd_cb` signals (daemon_posix.rs:111) and from `periodic_update_cb` :644. S no longer calls it (production); only test threads do (`stop_from_another_thread_ends_the_loop` :1087, `stop_racing_teardown_is_harmless` :1163) | M, with the Box | Fewer cross-thread uses than review 1. A tick-time wake happens during dispatch, so the Poll and the poll-fd event are live; the wake makes the epoll fd readable, `poll_fd_cb` runs in the next loop pass on M and calls `event_base_loopexit` on its own base (daemon_posix.rs:122-125). |
| Status event (`TimerEvent`, `periodic_update_cb`, arg `*const DaemonRt`) | M, daemon.rs:898/905 | M only | M, `live.status = None` :861, after dispatch returned | Its callback now also reads the flag and calls `request()` (:642-645): M-only objects only (the Box, the Waker). It is freed after dispatch returned, so it never runs after `SigState`/Poll (:862) or the base (:863) are freed. Before the 1-s wait it calls `report_status` (:683-689), which waits up to 5 s on S (`run_in_session_thread`, :451-465); S never waits on M (below), so no deadlock. |
| RPC callback user data (`&rt.stop as *const StopHandle`) | M, `set_rpc_callback` daemon.rs:84-86, :827 | S (`on_rpc_callback` :648-655; SESSION_CLOSE emitted only from `sessionClose`, rpcimpl.rs:2197-2201, on S) | Not freed separately: field of the Box | Unchanged lifetime argument (S joined in `tr_sessionClose`, before `start()` returns and the Box drops). What S does through it shrinks from "store + eventfd write" to "store". |
| The session-close reply (evhttp request/connection, output bufferevent) | S (rpc_server.rs, session base) | S only | S, in `closeImplPart1` (`rpc_server_ = None`, session.rs:6647 → `evhttp_free`), run on S after M's `tr_sessionClose` queues it | Not a cross-thread drop (S frees its own object on its own thread), but an ordering: M's stop decides *when* S runs `closeImplPart1`. Fix A moves that decision from "at once" to "M's next status tick". See section 3. |
| Leaked test `DaemonRt` (`stop_from_another_thread_ends_the_loop`, `LEAKED`) | dispatcher thread, `Box::leak` | dispatcher (`&DaemonRt`); test thread `&'static StopHandle` through a typed channel (:1074, :1084), calls `request()` | never | The channel type now carries `&'static StopHandle`, so `StopHandle: Sync` is compiler-checked (was a `usize`). `DaemonRt` (`!Sync`) never leaves the dispatcher. |
| Leaked test `DaemonRt` (`rpc_stop_takes_effect_at_the_next_status_tick`, `LEAKED_TICK`) | dispatcher thread, `Box::leak` :1104-1106 | dispatcher (status event arg, SigGuard); test thread `&'static StopHandle` → `on_rpc_callback` :1134 | never (event freed by `drop(status)` before `drop(base)`, :1125-1127) | Same pattern; the test thread does only the atomic store, exactly as S in production. |

## 2. Checks

1. **Session thread does only an atomic store; ordering.** `on_rpc_callback` (:648-655) → `request_deferred` (:194-196):
   `store(true, Release)`, no Waker, no libevent call, no lock. M's `periodic_update_cb` load (:643, Acquire) and `poll_fd_cb`
   load (daemon_posix.rs:122, Acquire) pair with it; no other memory is published through the flag. Correct.
2. **No use after free when the flag is set during or after shutdown.** Interleavings:
   - RPC session-close while M is in `periodic_update_cb` or anywhere in dispatch: S stores; M sees it at this tick's load
     (:643) or the next one, or at any earlier `poll_fd_cb` (signal wake). Every object touched (Box, Waker, Poll, base) is live
     during dispatch.
   - RPC session-close after a SIGTERM already ended dispatch (M in :859-864, status event freed :861, `SigState`/Poll :862,
     base :863): S's store writes the Box's `AtomicBool`. Nobody reads it; no Waker, Poll or base is touched. Safe.
   - RPC session-close while M is inside `tr_sessionClose` (:864; S still runs until the join): same, store into the live Box.
   - After the join: impossible (S gone).
   - RPC session-close before dispatch (between `set_rpc_callback` :827 and dispatch :913, e.g. during `load_torrents`): the
     store waits; the first tick (≤1 s after the add, :907) or any earlier signal wake applies it. If the status event fails
     (:899/:907 early return) dispatch never runs and the normal teardown follows: nothing pending, nothing touched.
3. **No blocking libevent call under a lock.** S makes no libevent call on this path. M's tick makes none directly (the wake is
   a non-blocking eventfd write); the loopexit in `poll_fd_cb` holds no Rust lock; libevent releases `th_base_lock` around
   callbacks. Unchanged teardown order (:860-864).
4. **No cross-thread drop.** S holds only `&StopHandle`; nothing is moved to or dropped on another thread. Test threads also get
   only `&'static StopHandle`.
5. **daemon.257 by construction.** No base pointer, no `SigState`, no Poll and now no Waker is reachable from S. The RW-25
   free-then-loopexit race has no counterpart.
6. **Deadlock.** At the tick M waits on S in `report_status` (`recv_timeout(5 s)`, :464) before reading the flag. S, on the
   RPC path, waits on nothing (one store); it takes no daemon lock and needs no M-held lock (`log_stream` RefCell is M-only;
   the log queue mutex is released by `pumpLogMessages` before `report_status`). No cycle. A side effect worth knowing: because
   the flag is read after `report_status`, a tick that lands while S is still in the RPC handler first waits for S to finish
   that handler pass (S runs M's work item afterwards), which helps the reply ordering but does not guarantee it (section 3).

## 3. Remaining race (not memory safety; the reference's; records understate the window)

The tick phase is independent of the request: the status event fires every second from its add (:907), and an RPC arrives at
any point of that period. So the stop takes effect anywhere from ~0 to 1 s after the store, not "about 1 s after".

Interleaving (loss of the 200, same mechanism as the analysis section 1):
1. S: `sessionClose` → `on_rpc_callback` → store (daemon.rs:652/195); handler returns; `evhttp_send_reply` only buffers the
   reply and enables EV_WRITE (rpc_server.rs:1495-1520).
2. M: the status tick fires a few µs-ms later; `report_status` round-trips to S (S runs it in the same or next active-queue
   pass); load true (:643) → `request()` (:644) → next loop pass `poll_fd_cb` loopexit (daemon_posix.rs:122-125) → teardown
   (:860-864: watchdir, status, sig, base, save settings) → `tr_sessionClose` queues `closeImplPart1` on S.
3. S was preempted after step 1 (or after running M's work item) and has not yet returned to `epoll_wait` and written the
   socket; `closeImplPart1` runs in that pass → `evhttp_free` discards the buffered reply → client gets 0 bytes.

Needed: the tick lands inside S's few-µs-to-ms window between the store and the write, and S stays descheduled for longer than
M's teardown (several ms, incl. a settings save). Probability per close is of the order of (S's flush latency)/1 s, against
"near certain under preemption" before the fix. The reference has the same window (its cross-thread loopexit is seen at main's
next wake, whose phase is equally arbitrary), so this is parity, not a regression. The new integration test does not exercise it:
`session_id` (tests/rw31e_daemon.rs:136-153) posts as soon as the RPC server answers, i.e. close to the status event's add, so
every round sees an almost full 1-s delay (matching the measured 944-982 ms); field requests (GRPC, GS) arrive at random phase.

## 4. Non-blocking notes (no change required for ACCEPT)

1. Records wording: UB-daemon-001 "translated-as" and "why-bug" say the residual needs a reply "not flushed within ~1 s" / "a
   stalled session thread (> ~1 s)"; DEV daemon.259 says the reply is "kept flushed". Accurate: the stop lands at main's next tick,
   0-1 s after the request; a reply not yet written when that tick's teardown reaches `closeImplPart1` is lost (small window,
   as upstream). Suggest one wording fix at the next records touch; the libtransmission guarantee (flush before `evhttp_free`)
   proposed in UB-daemon-001 is the real cure. If the COORD wants a stronger daemon-side bound without that unit: apply the flag
   only at the second tick that sees it (≥1 s guaranteed, ≤2 s shutdown), a deviation from the reference timing; not proposed.
2. daemon.rs:183 anchor comment "a stop is a flag plus a Waker wake" now holds for the signal path only; the RPC path is a flag
   alone (daemon.rs:193 says so). DEV daemon.258 "a stop request from another thread (StopHandle::request) wakes the loop at
   once": in production no other thread calls `request()` any more; only tests do.
3. The Waker is now M-only in production; its cross-thread design stays exercised by `stop_from_another_thread_ends_the_loop`
   and `stop_racing_teardown_is_harmless`, which keeps the RW-31f hook covered. Fine as is.
4. Review 1 notes 2-4 (raw `SigState.base`, LSan of the parked thread, RW-31d joining) are unaffected.
