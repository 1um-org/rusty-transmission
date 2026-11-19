# RW-31b fixer note (D-6720), C61-RW31 (PD-7 go/no-go input)

Commits: golden timer tests (on the libevent timers), "RW-31b: vendor mio", the bridge commit.

## Design (timer_ev.rs, section "RW-31b: the libevent/mio bridge")
- One `Bridge` per event_base per thread (thread-local map base -> Weak), created on first use, held by `Rc` by every EvTimer and FdWatch.
- Sockets: one `mio::Poll`; its epoll fd is ONE persistent libevent EV_READ event, added only while a socket is registered. On firing, the bridge polls with timeout 0 and calls each ready socket's callback in the libevent shape `(fd, EV_READ, arg)`; so `tr_udp::event_callback` and `tr_lpd::event_callback` are unchanged. `FdWatch` (RAII) replaces `event_unique_ptr` + `event_new` + `event_add` in tr_udp.rs (udp4/udp6) and tr_lpd.rs (events_).
- Timers: a std `BinaryHeap` of (deadline, arming seq, id, generation); ONE libevent timer event re-armed to the earliest live deadline (removed when nothing is armed). Stop/restart/drop only bump the generation (lazy deletion). `EvTimer` keeps all fields and the whole `Timer` API (callers in daemon, rpc_server, peer_io, tr_dht, tr_lpd, port_forwarding, tr_utp unchanged); it holds `bridge_`/`id_` instead of `evtimer_`.
- mio is edge-triggered; after each callback the socket is `reregister`ed so epoll reports it again while it is still readable: level-triggered like libevent EV_PERSIST (one extra epoll_ctl per dispatch).
- utils_ev.rs untouched (EvOwned still owns events, evhttp, bases for the later units).

## Timing / ordering differences against the libevent path (for the go/no-go)
1. Same-deadline ties: libevent ran them in min-heap order (observed a, c, b for three equal-interval timers started in a row; golden `RW31_sameIntervalFiresInStartOrder` pins only "first started first, all fire"). The bridge fires strictly by (deadline, arming order): `RW31_bridgeTiesFireInStartOrder`. This is the only intended behaviour change and a fix of an unspecified order.
2. Clock: libevent stamps deadlines from its cached/coarse loop time; the bridge uses `Instant::now()` at start(), so deadlines are finer by up to a loop tick. Not observable beyond the ordering above.
3. Repeating timers: next run = scheduled time + interval, or now + interval when the loop fell behind: the same rule as libevent's persist closure (event.c event_persist_closure); re-armed before the callback runs, as libevent does.
4. A timer armed inside a callback (even with delay 0) waits for the next round (batch boundary by arming sequence), as libevent.
5. A timer dropped or stopped by an earlier callback of the same round does not fire (generation check), as event_del on an active event.
6. IO vs timers in one loop iteration: the two bridge events are ordinary same-priority libevent events, so libevent still runs ready IO before expired timers; unchanged.
7. Socket readiness: callbacks of several ready sockets run in epoll's ready order (libevent: its own active-queue order); at most 64 ready sockets per poll, the rest on the next libevent round (the epoll fd stays readable).
8. Loop-exit parity: the poll event exists only while sockets are watched and the timer event only while a timer is armed, so `event_base_loop(.., 0)` exits on empty exactly when it did.
9. A stopped timer's heap entry lingers until its deadline pops (24 bytes, then discarded).
10. The poll event is registered once per thread-base; a timer or socket watch created on a thread other than the loop thread gets its own bridge for the same base (libevent without evthread locking was already single-thread-only).

## Tests
- Goldens first, on the old code (ci-logs/gr-C61-RW-31b-golden-before.log): RW31_earlierDeadlineFiresFirst, RW31_sameIntervalFiresInStartOrder, RW31_repeatingAndSingleShotInterleave, RW31_stopThenRestart, RW31_setIntervalWhileRunningRearms, RW31_timerSetFromInsideCallback (3 stable runs). Same assertions green after.
- New with the bridge: RW31_bridgeTiesFireInStartOrder, RW31_fdWatchLevelTriggeredDispatchAndDrop (one-datagram-per-callback socket stays level-triggered; no callback after the watch is dropped; null base / bad fd give no watch).
- Readiness golden for tr_udp/tr_lpd sockets on the old code: not separate; covered by the existing lpd_test (announce received over real multicast sockets), dht_test and the tr_udp event_add_or_close test, all green before and after. (tr_udp_core needs a whole session, there is no cheaper pre-bridge harness.)
- Adapted call shapes only: timer_test `BUG16a_failedEventAddKeepsTimerStopped` (no per-timer event to free, `take_event_for_test` deleted: drop the root only; same assertion), tr_udp test `bug43b_event_add_failure...` (`Option<FdWatch>` instead of `event_unique_ptr`; same assertions), `sys_event_add` now `#[cfg(test)]` (only its two tests use it).
- Full libtransmission suite (before the last refactor, 1166 passed / 0 failed / 12 ignored): ci-logs/gr-C61-RW-31b-full.log; targeted set after it (timer_test 20, lpd 11, tr_udp 8, dht 17, cache_session_thread 1, bug15a 4, watchdir 6, session 34): gr-C61-RW-31b-after.log. fmt, clippy -D warnings (workspace all-targets), line-check (timer_ev, tr_udp, tr_lpd, session, timer, utils_ev), devcheck 0 findings: gr-C61-RW-31b-checks.log / -dc.log.

## Crate choice
Crate choice: mio 1.2.5 (default features off; os-poll, os-ext), because std has no epoll/kqueue readiness poll, mio is the tokio-ecosystem standard (1.x, actively released), has no RustSec advisory in the vendored snapshot (cargo deny advisories ok: gr-C61-RW-31b-deny.log), and its unsafe stays inside the syscall layer (164 lines). Cargo.lock adds mio, wasi, windows-sys (target-specific deps never built here; windows-sys is 18 MB of vendored sources). Vendored in its own commit "RW-31b: vendor mio".

## Unsafe (scripts/count-unsafe.sh), TOTAL 2574 (after RW-31a) -> 2582
- timer_ev.rs 9 -> 16, tr_lpd.rs 12 -> 11, tr_udp.rs 13 -> 13, tests/timer_test.rs 2 -> 4, session.rs/sys_net.rs unchanged.
- Removed in timer_ev.rs: per-timer event_new, event_add, event_del, event_get_events, event_assign, `onTimer` extern fn (6). Removed in tr_udp.rs 2 event_new blocks, tr_lpd.rs 1 event_new block.
- Real: tr_lpd 1 removed. Only moved: tr_udp 2 (event_new blocks became the `(*session_).event_base()` deref lines at tr_udp.rs FdWatch::new sites), timer_ev 6 libevent calls became the bridge glue that still drives libevent (ev_add, ev_del, event_new block, bridge_of fn+block, on_timeout, on_poll, FdCallback alias, cb call, handleTimer call, self_ set) and disappear with RW-31f. Net growth in timer_ev.rs is that outer-driver glue; mio itself needs no unsafe in our code.

## DEFERRED / RIPPLES
- DEFERRED: none. RIPPLES: session.rs lines for `tr_session__tr_udp_core.udp4_event_` / `udp6_event_` field types (`Option<crate::timer_ev::FdWatch>`), session.rs:915-916 (the only edit in a track A/B file, forced by the type change).
- Suggested rows: DEV timer_ev.001/.002/.003, tr_lpd.017, tr_udp.116 locators need their new line numbers (anchors present, devcheck 0); new DEV row "timer_ev.004: timers run on a bridge deadline queue, ties in start order (libevent: heap order)" and "tr_udp/tr_lpd sockets watched through mio FdWatch". LEDGER: RW-31b done pending go/no-go.
