# C84 PORT-02c timer and fd-watch: libevent regress cases at the timer_ev / FdWatch API (D-695, D-697, D-19021 answer 2)

Branch C84-PT, base `port` 88caea24 (bridge build: timer_ev.rs with Bridge and FdWatch). Libevent build: detached
worktree target/wt/C84-lev at 4c4da3c4 (last `port` with one libevent event per timer and per socket). Worker of COORD 84.

## Files

- `crates/libtransmission/src/tests/port02c_timer_regress.rs` (new, 19 cases): the same bytes on both builds
  (sha1 0b65913fea7f94d2f1c174c23a329904fab475db on both; printed at the top of both logs).
- `crates/libtransmission/src/tests/port02c_ev_adapter.rs` (new): bridge version of the glue (`ReadWatch` = `FdWatch`,
  `watch_read` = `FdWatch::new`), 16 lines. Pulled in by the cases file with `#[path = "port02c_ev_adapter.rs"] mod adapter;`,
  so `tests/mod.rs` gets one line only.
- `docs/audit/batches/P02/C84-P02c-ev-adapter-lev.rs` (new): the libevent-build version of the same file (same
  signature; `event_new(base, fd, EV_READ|EV_PERSIST, on_read, cb)` + `event_add(ev, NULL)`, drop = `event_free`, as the
  old tr_udp.rs/tr_lpd.rs code). It was copied into C84-lev as `tests/port02c_ev_adapter.rs` to run there and removed after.
- `crates/libtransmission/src/tests/mod.rs`: one line `pub mod port02c_timer_regress;` after `pub mod bug67_regress;`
  (rustfmt's module order places it there).
- No existing test changed, none removed. timer_ev.rs, timer_test.rs not touched (held by C84-T).

## How the loop is driven (checked before writing)

Both builds' `tests/timer_test.rs` drive the base with `waitFor__3(evbase, test, msec)` (test_fixtures.rs:215, pump
`event_base_loop(evb, EVLOOP_ONCE|EVLOOP_NONBLOCK)` until `test()` or the deadline; not scaled) and make the base with
`evbase_unique_ptr::new(event_base_new())`. Only difference: the bridge build's `TimerTest::SetUp` calls
`tr_session_thread::tr_evthread_init()` first (RW-31b). The cases do the same on both builds: `new_base()` calls
`tr_evthread_init()` (present on both) then `event_base_new()`, and pump with `waitFor__3` (deadline x k) or one
`event_base_loop` pass where the C case counts passes. Load-dependent upper bounds are scaled by
`TR_TEST_DEADLINE_SCALE` (k; 1 on the runs below, 5 under asan.sh); lower bounds stay as in C (test_timeval_diff_eq: +-50 ms).

## Cases (C function -> Rust case; LEV = libevent build, BR = bridge; 10 runs each)

| Rust case | C source | Behaviour pinned | LEV | BR |
|---|---|---|---|---|
| test_simpletimeout | regress.c test_simpletimeout, timeout_cb | one-shot fires once, 200 ms (+-50, upper x k) after arming | 10/10 | 10/10 |
| test_persistent_timeout | test_persistent_timeout, periodic_timeout_cb | repeating (EV_PERSIST) fires until deleted; loopexit at 6 becomes stop inside its own callback; count stays 6 | 10/10 | 10/10 |
| test_persistent_timeout_jump | test_persistent_timeout_jump | a repeating timer whose loop did not run for 3 intervals fires once (event_persist_closure catch-up); times x k | 10/10 | 10/10 |
| simple_read_cb_readd_in_callback | simple_read_cb (event_add inside the callback) | re-arm inside the callback: runs again in a later loop pass, not the same one, and not a third time | 10/10 | 10/10 |
| test_event_remove_timeout | test_event_remove_timeout, remove_timers_cb, incr_arg_cb | delete inside a callback: a timer stopped from another timer's callback never fires (ev1_fired == 0); the fd/read-timeout half out (FdWatch has no timeout) | 10/10 | 10/10 |
| test_event_once | test_event_once and its 3 callbacks | zero timeouts (NULL and 0 tv) fire once each, 50 ms timer once, read once: called == 2101; the `event_base_once(-1, 0, NULL)` error line has no API counterpart | 10/10 | 10/10 |
| test_heap_randomized_fire_order | regress_minheap.c test_heap_randomized | deadline order at the API: 64 timers armed in pseudo-random order fire in deadline order, the 4 zero-timeout ones first; order among equal deadlines not asserted (DEV timer_ev.004) | 10/10 | 10/10 |
| test_del_wait_timer | test_del_wait (timer half) | stop from another thread while the callback runs waits for it (~300 ms, >= 250); callback ran once | 10/10 | 10/10 |
| test_event_once_never | test_event_once_never | close while armed (timer): a 10 s timer does not fire in 75 ms; dropped while armed it never fires | 10/10 | 10/10 |
| test_simpleread | test_simpleread, simple_read_cb | readable: data then EOF (test_ok, called == 2); persistent watch deleted inside its callback at EOF | 10/10 | 10/10 |
| test_simplewrite | test_simplewrite, simple_write_cb | writable (raw EV_WRITE, as peer_io.rs on both builds) | 10/10 | 10/10 |
| test_persistent | test_persistent, multiple_write_cb, multiple_read_cb | 4096 bytes through a persistent EV_WRITE writer and a persistent read watch, whole and in order (roff == woff, memcmp) | 10/10 | 10/10 |
| test_combined | test_combined, combined_read_cb, combined_write_cb | read watch + EV_WRITE event on the same socket, both directions (8192 / 4096) | 10/10 | 10/10 |
| test_simpleclose_rw | test_simpleclose_rw, simpleclose_close_fd_cb, record_event_cb | close of the peer while armed: read watch reports it, EV_WRITE reports EV_WRITE, nothing before the close | 10/10 | 10/10 |
| test_edgetriggered_level_branch | regress_et.c test_edgetriggered (non-ET branch), read_cb | level-triggered: one byte read per pass, 2 passes -> called == 2 | 10/10 | 10/10 |
| test_many_events | test_many_events (plain) | 70 sockets ready at once, one EVLOOP_NONBLOCK loop: each reported once | 10/10 | 10/10 |
| test_many_events_one_at_a_time | test_many_events (one_at_a_time) | 70 persistent watches, data left unread, one pass after each add: socket i reported MANY - i + 1 times | 10/10 | **0/10: FINDING** |
| test_del_wait_fd | test_del_wait (fd half), del_wait_thread | delete of a read watch from another thread while its callback runs waits (~300 ms); event_base_dispatch on its thread then returns | 10/10 | 10/10 |
| test_event_closed_fd_epoll | test_event_closed_fd_poll (poll-only in C) | close while armed (fd) at epoll: no callback, deleting the watch afterwards is harmless | 10/10 | 10/10 |

Read watches use the adapter; the read side of every C case is `EV_READ|EV_PERSIST` in our port (FdWatch has no
one-shot mode), so a C one-shot read event that is not re-added becomes "the callback deletes its watch" (written at
each site). Writable events are raw `event_new(..., EV_WRITE[|EV_PERSIST], ...)` on both builds (FdWatch watches
reads only; peer_io.rs keeps raw EV_READ/EV_WRITE events on both builds). Deviations from the C text, each in the
case comment: the C 30 ms sleep in test_del_wait is replaced by waiting for the callback's start (so the delete waits
~300 ms, not 270); loopexit in test_persistent_timeout becomes stop in the callback (no loop exit at the Timer API).

## FINDING: test_many_events_one_at_a_time passes on libevent, fails on the bridge (10/10 and under ASan)

Failing lines (ci-logs/gr-C84-PT-bridge.log, every run; same under ASan):

```
test tests::port02c_timer_regress::test_many_events_one_at_a_time ... FAILED
panicked at crates/libtransmission/src/tests/port02c_timer_regress.rs:1109:9:
assertion `left == right` failed: socket 43: called 27 times, want 28; all: [71, 70, ..., 29, 27, 26, ..., 1]
```

Sockets 43..69 each get one call less: 27 calls missing = 1+2+3+4+5+6+6, i.e. every pass with 65..70 ready sockets
reports only 64. Cause: `Bridge::dispatch_ready` polls once per libevent pass into `mio::Events::with_capacity(64)`
(timer_ev.rs:571, 739); libevent's epoll_dispatch doubles its event array when it comes back full
(epoll.c:508-518, INITIAL_NEVENT 32 up to MAX_NEVENT 4096), so after the first full passes it reports every ready fd in
one pass. On the bridge the rest is not lost (mio is edge-triggered, the unreported fds stay in the epoll ready list
and come in the next pass), only delayed by one pass, which is why the plain test_many_events (EVLOOP_NONBLOCK, loops
until nothing is ready) passes. Impact today: none seen; transmission watches at most 4 sockets per base through
FdWatch (tr_udp 2, tr_lpd 2). The case is kept unmodified and fails on the bridge; home and fix (loop the poll while it
comes back full, or grow Events as epoll.c does, or a DEV row) are the COORD's/OWNER's call.

Observation, not run: two watches on one fd (regress.c test_simpleread_multiple) are not possible on the bridge
(mio registers the fd with EPOLL_CTL_ADD on one epoll: a second FdWatch::new on the same fd gets EEXIST and returns
None), while libevent allows several events per fd (evmap). Out of scope: our code never watches one fd twice.

## regress.c functions looked at (in / out and why)

In (ported above): test_simpletimeout, test_persistent_timeout, test_persistent_timeout_jump, test_event_remove_timeout
(timer half), test_event_once, test_event_once_never, test_del_wait, test_simpleread, test_simplewrite, test_persistent,
test_combined, test_simpleclose_rw, test_many_events (both modes), test_event_closed_fd_poll (as the epoll behaviour);
simple_read_cb's re-add as its own case; regress_et.c test_edgetriggered (level branch); regress_minheap.c
test_heap_randomized (order half).

Out:
- test_simpleread_multiple, test_multiple_events_for_same_fd: several events on one fd; our code never does it
  (observation above).
- test_multiple, test_want_only_once, test_nonpersist_readd: non-persistent read events re-added by hand; FdWatch is
  persistent only and transmission's watches are EV_READ|EV_PERSIST; the write side of test_multiple is covered by
  test_combined (non-persistent EV_WRITE re-added in its callback).
- test_simpleclose (all 8 variants: EV_CLOSED, EV_ET): EV_CLOSED and EV_ET are not used by transmission.
- test_persistent_active_timeout, test_manipulate_active_events, test_active_later, test_active_by_fd,
  test_free_active_base: event_active is not used through timer_ev/FdWatch.
- test_common_timeout: event_base_init_common_timeout is not used.
- test_event_pending: event_pending is not used (EvTimer keeps is_running_).
- test_del_notify: event_del of an fd -1 read event; base wake-up internals, no API counterpart.
- test_loopexit, test_loopexit_multiple, test_loopbreak: loop control lives in session_thread.rs, not timer_ev/FdWatch.
- test_priorities, test_priority_active_inversion: priorities not used.
- signal tests (test_simplesignal ... test_signal_while_processing): signals are handled outside libevent (daemon).
- test_fork, test_methods, test_version, test_base_features, test_base_environ, test_event_base_new,
  test_event_new_selfarg, test_event_assign_selfarg, test_event_base_get_num_events, test_event_base_get_max_events,
  test_evmap_invalid_slots, test_bad_assign, test_bad_reentrant, test_dup_fd, test_mm_functions, test_struct_event_size,
  test_get_assignment, test_event_foreach: libevent configuration and internals, no counterpart at timer_ev/FdWatch.
- test_gettimeofday_cached: cached time; the bridge measures from Instant::now() (DEV timer_ev.005, pinned by
  TimerTest::RW31_timerArmedInCallbackUsesCurrentTime).
- regress_et.c test_edgetriggered_mix_error, test_edge_triggered_multiple_events: EV_ET not used.
- regress_thread.c (thread_basic, thread_conditions_simple, thread_deferred_cb_skew, thread_no_events): libevent's own
  locking and deferred callbacks; the cross-thread behaviour we rely on (delete waits for a running callback) is
  test_del_wait above.
- regress_finalize.c: event_finalize is not used.

## Mapping table for the 1:1 rule (timer_ev.rs bridge part; libevent 2.1.12)

The part of timer_ev.rs above the bridge (EvTimer, EvTimerMaker, EvTimerHandle) is Transmission's timer-ev.cc and
already carries its `//|` lines. The bridge below it is a mio redesign (D-695 crate swap onto `mio`); it uses libevent
as a client (two events per base) and replaces event.c's per-event timer heap and per-fd evmap for these users.

| Bridge part (timer_ev.rs) | libevent counterpart | 1:1? |
|---|---|---|
| `Bridge` (struct, registry BRIDGES, one per base) | struct event_base state: timeheap (minheap-internal.h), io map (evmap.c), active queues (event.c) | no: a client of libevent (one timer event + one EV_READ event on the mio epoll fd), not a re-implementation of event_base |
| `Bridge::for_base` | event_new (event.c:2208) x2; epoll_init (epoll.c:141) for mio::Poll::new | no: lazy per-base singleton and a second epoll instance have no C lines |
| `Bridge::release_base`, `free_events`, `Drop` | event_free (event.c:2223) of its two events before event_base_free (event.c:955) | no: registry bookkeeping is Rust-only; the frees are calls into libevent |
| `ev_ctl` | event_add (event.c:2484), event_del_noblock (event.c:2799) | n/a: thin call into libevent |
| `EvTimer::start` -> `Bridge::arm`, `BridgeState::arm_at` | event_add -> event_add_nolock_ (event.c:2597) -> event_queue_insert_timeout (event.c:3415) -> min_heap_push_ (minheap-internal.h:71) | no: BinaryHeap with (deadline, seq, id, gen) entries, deadline from Instant::now() (DEV timer_ev.005) |
| `EvTimer::stop` / `Drop` -> `Bridge::disarm` | event_del (event.c:2787) -> event_del_nolock_ (event.c:2810) -> event_queue_remove_timeout (event.c:3267) -> min_heap_erase_ (minheap-internal.h:96) | no: lazy deletion by generation, not a heap erase |
| `BridgeState::compact` | none (min_heap_erase_ deletes eagerly) | no: needed only by lazy deletion |
| `Bridge::rearm_timer_event` | timeout_next (event.c:3143) (earliest deadline -> dispatch timeout) | no: re-adds one libevent timer to the earliest deadline instead of feeding epoll_wait's timeout |
| `Bridge::fire` / `on_timeout` | timeout_process (event.c:3181) + event_process_active_single_queue (event.c:1634) + event_persist_closure (event.c:1562) | partial: the "pop while top <= now" loop and the persistent re-arm (deadline + every, else now + every) follow event.c:3192-3203 and 1600-1608, but there is no active queue (callbacks run directly), `batch_end` replaces "timeout_process runs before this pass's callbacks", ties fire in arming order (DEV timer_ev.004) |
| `EvTimer::handleTimer` | timer-ev.cc handleTimer (Transmission) | yes, already `//|` |
| `wait_not_running`, `RunGuard`, `Running` | event_del_nolock_ blocking wait on current_event_cond (event.c:2892-2893), signal after the callback (event.c:1730-1731) | no: Condvar on the bridge's own state lock (the libevent wait would deadlock on that lock: event_del_noblock + Condvar) |
| `Bridge::add_source` | event_add (EV_READ|EV_PERSIST) -> event_add_nolock_ io branch -> evmap_io_add_ (evmap.c:273) -> epoll_apply_one_change (epoll.c:267) EPOLL_CTL_ADD | no: mio `register` (EPOLLET) + a token map instead of evmap's fd -> event list |
| `Bridge::remove_source` | event_del -> evmap_io_del_ (evmap.c:354) -> epoll_apply_one_change / epoll_nochangelist_del (epoll.c:396) EPOLL_CTL_DEL | no: mio `deregister`; the wait is the Condvar above |
| `Bridge::dispatch_ready` / `on_poll` | epoll_dispatch (epoll.c:417, loop 483-505) -> evmap_io_active_ (evmap.c:420) -> event_active_nolock_ (event.c:2919) -> callback | no, except the event-array growth: 1:1 with epoll.c:129-130, 508-518 once the section B fix lands (FINDING above); otherwise a mio poll with a zero timeout, re-register after each callback to emulate level triggering |
| `FdWatch::new` / `Drop` | event_new + event_add(EV_READ|EV_PERSIST) / event_free (the LEV adapter; tr-udp.cc, tr-lpd.cc lines in Transmission) | no: owner handle over add_source/remove_source; the Transmission call sites carry their own `//|` lines |

timer_ev.rs lines that could carry `//|` C lines as reference (COORD decides later; not edited here): `Bridge::fire`
loop head (timer_ev.rs:644-655) with event.c:3192-3203 (timeout_process); the persistent re-arm
(timer_ev.rs:660-668) with event.c:1600-1608 (event_persist_closure); `Bridge::rearm_timer_event`
(timer_ev.rs:623-636) with event.c:3151-3171 (timeout_next); `wait_not_running` (timer_ev.rs:598-604) with
event.c:2888-2894 (event_del_nolock_ blocking wait). They are reference lines, not 1:1 ports: the structure differs.

## Evidence

- Libevent build, 10 runs in a row in the Linux container (C84-lev at 4c4da3c4, target dir $WT/target/linux-lev):
  `ci-logs/gr-C84-PT-lev.log`: 10 x "19 passed; 0 failed".
- Bridge, 10 runs in a row (C84-PT at 88caea24): `ci-logs/gr-C84-PT-bridge.log`: 10 x "18 passed; 1 failed",
  the failure is test_many_events_one_at_a_time every time (FINDING).
- ASan, bridge, `scripts/asan.sh test tests::port02c_timer_regress` (TR_TEST_DEADLINE_SCALE 5):
  `ci-logs/asan-C84-PT-group.log`: 0 AddressSanitizer / LeakSanitizer reports; asan.sh rc 123, group verdict
  test-failed from the FINDING case only (18 passed, 1 failed).
- `cargo fmt --all -- --check` rc 0; `cargo clippy -p libtransmission --all-targets -- -D warnings` rc 0 (bridge).
- Unsafe (scripts/count-unsafe.sh): 1752 -> 1776, +24 all in tests/port02c_timer_regress.rs (test code; raw
  EV_WRITE events, libc::write, event_base_loop/dispatch), each with `// SAFETY:`; production 0 change. The LEV adapter
  (6 unsafe, with SAFETY) is a docs file, not compiled on the branch.
- Runs were in the Linux container on both builds (epoll, the backend production uses; no crash-capable run on the host).

## Review fixes (C84 PORT-02c-timer: review fixes)

Test-only changes in `crates/libtransmission/src/tests/port02c_timer_regress.rs`, every C assertion kept:
- test_persistent, test_combined: the Writer / Both values are taken with `Box::into_raw`, read and written only through the raw pointer while the event lives, and rebuilt with `Box::from_raw` after `event_free` (the `warg` / `arg` pointer no longer aliases a live Box); SAFETY comments say so. Reason: review FIX 1. Site count unchanged. The final run_until result is kept and asserted after the free.
- test_del_wait_fd: `started` is read, the watch dropped and the loop thread joined before `assert!(started)` and the timing asserts. Reason: review FIX 2 (no unwind frees the base under the running thread).
- test_del_wait_timer: the deleter's wait loop has the `5000 * k()` deadline; run_until's result is kept, the thread joined, then asserted. Reason: review FIX 2.
- test_simpleclose_rw: run_until's result is kept and asserted after the three C assertions. Reason: review FIX 3.

## Reference `//|` lines for timer_ev.rs (not edited here; the unit holding the file adds them; line numbers at 88caea24)
- Bridge::fire loop head 644-655 <- event.c:3192-3203 (timeout_process)
- persistent re-arm 660-668 <- event.c:1598-1608 (event_persist_closure run_at / "missed at least one invocation")
- rearm_timer_event 623-635 <- event.c:3151-3171 (timeout_next; `None` is `*tv_p = NULL`)
- wait_not_running 598-604 <- event.c:2887-2893
- RunGuard::drop 552-556 <- event.c:1727-1732 (current_event = NULL; broadcast current_event_cond)
- the new growth block and its constants (INITIAL_NEVENT 32, MAX_NEVENT 4096) <- epoll.c:129-130, 508-518: true 1:1 lines
The others stay reference lines, as in the table above.
