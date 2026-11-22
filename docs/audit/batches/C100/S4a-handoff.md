# RW-31f S4a handoff (C100, worker 104-S4a2) for the code reviewer and the cross-thread drop reviewer

State: branch C100-S4a on 72608df6, code commit c144b52e; record S4a-record.md (changes per design item, unsafe counts, SAFETY texts,
departures D1-D4). Files: crates/daemon/src/daemon.rs, crates/daemon/src/daemon_posix.rs,
crates/libtransmission/src/timer_ev.rs (FdWatch only). ev_loop.rs not touched.

## Objects on the daemon base: where each is created, used and dropped
Threads: main (runs `start()`, `run()`, `EventBase::dispatch`), the session thread (RPC callback), `tr-signals`
(signal-hook handler only), and in the in-crate tests a per-test dispatcher thread that plays main.

| object | created | used (callback runs) | dropped | crosses threads? |
|---|---|---|---|---|
| `EventBase` (key in `THREAD_BASES`) | `EventBase::new`, main (`start()`) / test dispatcher | `dispatch` on the same thread | `live.base = None` in `start()` (main) / test thread; key removed from `THREAD_BASES` then `event_base_free` | no: `!Send` (raw pointer), key not published; `SigGuard::new` refuses any other thread's key (run-time check, tested) |
| `SigGuard` (`watch: Option<FdWatch>`, `state: NonNull<SigState>`) | `SigGuard::new`, same thread as its base (checked) | - | `live.sig = None` in `start()`, before `live.base = None` (main); `Drop`: watch first, then `Box::from_raw(state)` | no: `!Send` (NonNull) |
| `SigState` (leaked Box: Signals, Events, Poll, base key, `*const DaemonRt`) | `SigGuard::state`, main | only through the watch closure (`on_poll_readable`), main inside dispatch | `SigGuard::drop` after the watch is gone, main, outside any bridge lock | no; `tr-signals` only writes the signal-hook self-pipe and holds no pointer to it |
| watch closure (`Box<dyn FnMut(i32) + Send>`, holds `SendPtr`) | `SigGuard::new`, main | `LoopCore` runs it inside `EventBase::dispatch`, main | `remove_source` in `SigGuard::drop` (main, after the bridge lock is released), or with the base's sources in `event_base_free` from `EventBase::drop` (main) | type is `Send` (AssertSend, `unsafe impl Send for SendPtr`), but it never leaves main: the three points to confirm (D-10601 Q-D) |
| `FdWatch` (`Arc<Bridge>`, token) | `FdWatch::new` in `SigGuard::new`, main | - | `self.watch = None` in `SigGuard::drop`, main | no: held only in the `!Send` `SigGuard` |
| status timer (`Box<dyn Timer>` = `EvTimerHandle`, closure holds `*const DaemonRt`) | `EvTimerMaker::new(base).create()` in `run()`, main | closure -> `status_tick(rt)` on main inside dispatch | `live.status = None` in `start()` after `run()` returned, before `live.sig` and `live.base` (main) | no: closure is `Box<dyn FnMut()>` (not Send), the timer lives in `Live` on main |
| `DaemonRt` | `Box` in `tr_main`, main | status closure, signal watch (shared refs, Cell/RefCell, main only) | end of `tr_main`, after `start()` returned | session thread gets only `&StopHandle` (Sync), unchanged from S2 |
| `StopHandle` (`requested`, `waker`) | field of `DaemonRt`; Waker set in `SigGuard::state` (main) | `request()` from main (signals, status tick) and other threads (tests); `request_deferred()` from the session thread | with `DaemonRt` | yes, Sync by design, unchanged (Fix A, D-19041) |

## Points for the reviewers
1. `SendPtr` Send condition: created in `SigGuard::new` (main), used only in the closure (main, dispatch), dropped with
   the closure (main: `SigGuard::drop` -> `remove_source`, or `event_base_free` in `EventBase::drop`). The key check
   makes "the base was made on this thread" a run-time fact for every caller (start() and the 4 test call sites).
2. Drop order in `start()`: `watchdir`, `status`, `sig`, `base`, `session`, `pidfile` (unchanged). The status timer and
   the signal watch go before the base; `SigState` is freed after its watch, outside the bridge lock.
3. Callback running while `SigGuard::drop` removes the watch: impossible on main (drop runs after dispatch returned;
   `FdWatch` drop from inside the callback is not done). `remove_source` would wait only for another thread's run.
4. `THREAD_BASES` uses `try_with` in Drop, so an `EventBase` dropped during thread-local teardown still frees the base.
5. Test lines: no existing test line changed (daemon.rs tests and daemon_posix.rs error_tests/sigfd_tests
   byte-identical); 3 tests added (rw31f_sigguard_tests).
6. Open for S5: the record's sec. 5 list (DEV rows, stale comments outside the grant).
