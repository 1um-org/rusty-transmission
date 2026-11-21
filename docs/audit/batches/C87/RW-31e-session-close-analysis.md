# RW-31e: session_close answered with no HTTP reply (GRPC rows close-http.0002, d163-*-close) — analysis

Investigation worker, COORD 87, cell C87, 2026-11-21. Code read on c2a74d20 (gate tree C87g, f9301e3a). No code change.
Evidence: `ci-logs/C87g-close-repro.log` (all runs, the script, the prototype diff), `ci-logs/grpc-C87g*.log`,
`ci-logs/swarm-p4-u8-watch-first.log`; the uncommitted hang-loop logs `ci-logs/hang-C87g-daemon-fail-serial-{9,37}.log`
(another runner's, cited, not committed) show the same symptom in `rw31e_rpc_session_close_exits_zero` (status 0, rw31e_daemon.rs:164).

## 1. Mechanism (proven by timing and by a prototype; the libevent order is read from the source)
- Session thread, inside the evhttp read callback of the request: `sessionClose` (rpcimpl.rs:2197) -> `rpcNotify` (session.rs:2953,
  synchronous) -> `on_rpc_callback` (daemon.rs:636) -> `StopHandle::request` (daemon.rs:182) -> `Waker::wake`. Only after the callback
  returns does the handler build the reply and call `evhttp_send_reply` (rpc_server.rs:1495-1520). That call does not write: it puts
  the reply in the bufferevent and enables EV_WRITE (libevent http.c:370-389, `evhttp_write_buffer`). The bytes reach the socket only
  in a later loop iteration of the session base, after `epoll_wait` reports the socket writable.
- Main thread, woken at once by the Waker (new in RW-31e): poll-fd callback -> `event_base_loopexit` (daemon_posix.rs:117-120) ->
  dispatch returns -> watchdir, status event, SigGuard, base dropped -> `SessionGuard::drop` (daemon.rs:100-106): save settings, then
  `tr_sessionClose` (session.rs:6783) -> `run_in_session_thread` -> `event_active` on the work-queue event (session_thread.rs:568-577).
- If that `event_active` lands before the session thread has gone back to `epoll_wait` (it is still in the RPC callback or in the
  same active-queue pass), libevent runs `closeImplPart1` in that same pass (an event activated during the pass is processed before
  the next `epoll_wait`). `closeImplPart1` sets `rpc_server_ = None` (session.rs:6647; upstream session.cc:1438) -> `evhttp_free`
  -> `evhttp_connection_free` for every connection (http.c:3748-3751): the unwritten reply is discarded and the socket closed.
  The client sees "RemoteDisconnected" / 0 bytes.
- Before RW-31e (and in the reference) the daemon base is not lock-enabled, so the cross-thread loopexit sets nothing that wakes
  main: main leaves dispatch only at its next wake, the 1-s status tick. The session thread had up to ~1 s to flush the reply.
- Measured (`C87g-close-repro.log`, Linux container, --network none, request -> RPC port refused):

  | daemon | rounds | 200 | lost | RPC port closed after |
  |---|---|---|---|---|
  | reference 4.1.4 | 40 | 40 | 0 | 947-1005 ms |
  | base c0849c41 (B83L) | 140 | 140 | 0 | 927-1044 ms |
  | C87 c2a74d20 | 300 | 295 | 5 | 1-16 ms (lost rounds: 1-5 ms) |
  | C87 + fix A prototype | 60 | 60 | 0 | 944-982 ms |

  Pinning the daemon to one CPU (`taskset -c 0`) raised the C87 loss to 3/20 in one run (0/40 in another): the loss needs the
  session thread to be preempted right after the wake, which load (GRPC ran at load ~16) and a single core make likely.
- So the question's hypothesis holds, with one correction: what tears the reply down is `closeImplPart1` dropping the evhttp server
  before the session loop's next write pass, not the base teardown itself.

## 2. Reference behaviour
- The upstream daemon base is not lock-enabled either: `event_base_new` at daemon.cc:847 runs before `tr_sessionInit`, and
  `tr_evthread_init` is first called from session-thread.cc:140/236. So the premise "upstream with evthread enabled also wakes at
  once" does not hold for the daemon base: upstream `stop()` (daemon.cc:837-840) queues a loopexit that main sees at its next wake
  (status timer, signalfd or watch dir), i.e. within 1 s. The reference answers 200 because of that delay, not by design: its order
  is the same (notify before reply, rpcimpl.cc:2767-2773; `rpc_server_.reset()` in closeImplPart1), so the race is latent upstream.
  Measured: 40/40 200, RPC port closed 947-1005 ms after the request.

## 3. Fix proposal (fix A: reference order; crates/daemon only; prototype verified 60/60)
- `on_rpc_callback` (daemon.rs:636-642): store the flag only, no wake. New `StopHandle::request_deferred(&self)` next to `request`
  (daemon.rs:180-190): `self.requested.store(true, Ordering::Release)`; the anchor `[deviation: daemon.257]` stays on `StopHandle`.
- `periodic_update_cb` (daemon.rs:630-634), main, once a second: after `periodic_update()`, `if rt.stop.requested.load(Acquire)
  { rt.stop.request() }` (same-thread Waker wake; the poll-fd callback then calls `event_base_loopexit`, daemon_posix.rs:117-120).
  The poll-fd callback keeps reading the flag on every call, so a signal wake also picks up a pending RPC stop (as a reference
  wake does). Signals (INT/TERM) still stop at once, as the reference's signalfd does.
- D-19029 kept: (a) base stays lock-enabled; (b) the session thread still touches only `&StopHandle` (an AtomicBool store now; no
  Waker call), which outlives the join; nothing else crosses threads, no cross-thread drop; (c) no libevent call and no lock on the
  session thread at all; (d) daemon.257 still fixed by construction (no base pointer reachable from the session thread). Fewer
  cross-thread actions than today; the Waker is then used by main only (kept: it is the RW-31f hook; removing it is optional).
- Records: DEV daemon.258 loses "an RPC session-close stops the loop at once (through the mio Waker)"; it becomes "an RPC
  session-close takes effect at main's next status tick, as the reference (the reply is flushed first)". DEVIATIONS daemon.257
  text: "stop() stores the flag and wakes" -> "the RPC stop stores the flag; main wakes itself at the next status tick".
- No session_thread.rs, rpc_server.rs or rpcimpl.rs line is needed. The residual race (a reply not flushed within ~1 s, e.g. a
  stalled session thread) is the reference's and is not made worse. A guarantee needs libtransmission: `closeImplPart1` should
  stop accepting and let pending replies flush before `evhttp_free` (rpc_server.rs stop path, session.rs:6647); upstream-inherited,
  proposed as an UPSTREAM_BUGS row and a later unit, not RW-31e.
- Rejected, fix B: from `on_rpc_callback`, schedule the wake as a 1-µs `event_base_once` on the session base (timers are activated
  after the I/O of the same `epoll_wait`, so the reply write runs first). Stronger ordering, but a new unsafe FFI call and a raw
  `tr_session` deref in the daemon, and it depends on libevent's activation order; not the reference.

## 4. Regression tests (fail before, pass after)
- New integration test `rw31e_session_close_always_answers_200` (crates/daemon/tests/rw31e_daemon.rs, reuses `start`,
  `session_id`, `rpc_post`): rounds = 20 or `RW31E_CLOSE_ROUNDS`; each round a fresh daemon, `rpc_post(SESSION_CLOSE)` must give 200
  and `wait(30) == Some(0)`. To make the before-failure likely, the child runs on one CPU (Linux: `sched_setaffinity` to the
  current CPU in `CommandExt::pre_exec`, or the test thread pins itself before spawn and restores after). Before: about 15% loss per
  round when pinned (3/20), so 20 rounds fail with high but not certain probability; the GRPC and hang loop runs are the field
  evidence. After: about 1.0-1.1 s per round (the tick), 20 rounds about 25 s.
- Deterministic in-crate test, replacing the bound of `stop_from_another_thread_ends_the_loop` (daemon.rs:1043-1074, changed
  lines listed in the unit record, D-697): the dispatcher also adds the production status event (`event_new(.., EV_PERSIST,
  periodic_update_cb, rt)`, 1 s) right before dispatch and sends its add time; the test thread calls `on_rpc_callback` 200 ms later.
  Pass: rc == 0 and the dispatch returns after the first tick: `t_return - t_add >= 1 s` and `t_stop.elapsed() < 3 s`. Before
  (c2a74d20): returns about 0 ms after the stop -> fails deterministically. Name it `rpc_stop_takes_effect_at_the_next_status_tick`;
  keep a `request()` variant (signal path, immediate) under the old name so the cross-thread Waker wake stays covered.
- Unchanged and still valid: `rw31e_rpc_session_close_exits_zero` (its 200 assertion is what the hang loop tripped),
  `rw31e_session_close_racing_sigterm` (should also assert the closer's status is 200 or 0-with-SIGTERM-first; optional),
  `stop_racing_teardown_is_harmless`, `stop_after_base_is_freed_is_a_noop`.
- Re-run after the fix: GRPC groups close-http, d163-*-close (3 runs each), the daemon hang loop, GS u8-watch x3.

## 5. GS u8-watch first-run failure (1.1 s): yes, same cause
- `swarm-p4-u8-watch-first.log`: `restart_daemon` (tools/swarm/scen_u8.py:1003-1031) calls `d.call("session_close")` on rs1;
  that call raised `RemoteDisconnected: Remote end closed connection without response` (log line 69), which aborted the case at
  1.1 s. rs1's log: "shutting down" and "Stopped listening for RPC" at 03:55:24.742, the same second as the request; the
  container exited cleanly (exit 0, restarts=1) and was back at 03:55:25.073. It was not a daemon exit or restart fault: the
  daemon stopped correctly, but the reply was dropped exactly as in section 1. ref1's "Connection refused" in the same second is a
  knock-on of the aborted rs1 case (inferred: nothing failed in ref1's own log; it never restarted). On re-run (`-rerun.log`)
  the session_close replies arrived and the restarts took 0.3-0.6 s. Fix A covers it; the harness needs no change.
