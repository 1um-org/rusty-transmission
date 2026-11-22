# RW-31f S4a "daemon native": record (C100, COORD 104, worker 104-S4a2)

Branch C100-S4a on 72608df6 (accepted S2 head). Design: RW-31f-design.md r4 sec. 1.3, 2.8, 4 "S4a daemon native"
(branch C100-D); rulings D-10601 Q-D (AssertSend form), D-10603, D-10605, D-10606 (Q-G: the appended test module).
Logs: ci-logs/C104-S4a-*.log with .rc, run on the code of commit c144b52e (sec. 6).

## 1. What changed, per design item
| design item | file:lines (S2 head) | change |
|---|---|---|
| 1.3 `EventBase` new/free (Q4 blocks daemon.rs:113-114, 128-129) | daemon.rs 105-147 | `event_base_new` / `event_base_free` are safe evcompat fns: both `unsafe` blocks removed. Doc and dispatch SAFETY reworded to the loop-thread contract in the H1 form (Q3, X5). The dispatch block stays (`event_base_dispatch` is `unsafe fn`, G1) |
| 2.8 / H5 `THREAD_BASES` | daemon.rs `EventBase` block | `thread_local! THREAD_BASES: RefCell<Vec<usize>>`; `EventBase::new` pushes its key, `Drop for EventBase` removes it (`try_with`, then `event_base_free`); `EventBase::is_this_threads(base)` reads it. 0 unsafe |
| 1.3 `TimerEvent` (Q4 block daemon.rs:138-142) | daemon.rs 147-159 | kept for the unmodified in-crate tests, now `#[cfg(test)]`; Drop calls the safe `event_del`/`event_free`, block removed |
| 1.3 `Live.status` | daemon.rs 174 | `Option<TimerEvent>` -> `Option<Box<dyn libtransmission::timer::Timer>>` (field order, so drop order, unchanged) |
| 1.3 `periodic_update_cb` -> `status_tick` | daemon.rs 647-661 | body moved to safe `fn status_tick(rt: &DaemonRt)` (periodic_update, then "if requested then request()", daemon.259 anchor kept); `periodic_update_cb` stays as a `#[cfg(test)]` extern C shim calling `status_tick` (used by the unmodified test `rpc_stop_takes_effect_at_the_next_status_tick`) |
| 2.8 status tick on a repeating `EvTimerMaker` | daemon.rs `run()` 927-942 | `EvTimerMaker::new(base).create()`, `set_callback(closure -> status_tick)`, `start_repeating(1000 ms)`; `event_new`/`event_add` blocks gone. `create()` always returns Some (timer_ev.rs:468-470); the daemon.208 log + early return is kept but dead (D3). Dispatch unchanged (`EventBase::dispatch`) |
| 2.8 G6 `FdWatch` visibility | timer_ev.rs 576-591 (S2 576-588) | `pub(crate) struct FdWatch` and `pub(crate) fn FdWatch::new` -> `pub`, fields private, doc comment with the design's text ("Dropping the watch removes the source; ... on the dropping thread.") |
| 2.8 signal watch, AssertSend form (Q-D) | daemon_posix.rs 80-219 (S2 79-198) | `poll_fd_cb` extern C -> safe `fn on_poll_readable(&mut SigState)` (body unchanged but `&mut *arg`); `struct SendPtr(NonNull<SigState>)` + `unsafe impl Send` (SAFETY text in sec. 3) + `fn get(&self)` (a method call, so the closure captures the whole `SendPtr`, not its field, and the `Send` impl applies); `SigGuard { watch: Option<FdWatch>, state: NonNull<SigState> }`; `SigGuard::state` returns the epoll fd read from the Poll before `Box::leak` (no `as_ref`); `SigGuard::new` makes the closure (`&mut *ptr.get()`, calls `on_poll_readable`) and `FdWatch::new(base, poll_fd, cb)`; None -> `Err(errno)` through the guard's drop as before. Drop: `self.watch = None` first (remove_source; the closure drops after the bridge lock is released), then `Box::from_raw(state)` outside any bridge lock. The loopexit block stays (`unsafe fn`, G2; null tv) |
| 2.8 / H5 `SigGuard::new` key check | daemon_posix.rs 196-200 | returns `Err(libc::EINVAL)` before anything is created when `!EventBase::is_this_threads(base)`; signature unchanged; callers (start(), daemon.rs tests at the old lines 1037, 1085, 1121, 1181) all pass their own thread's base |
| D-10606 test module | daemon_posix.rs appended after 312 (now 333-383) | `mod rw31f_sigguard_tests`: `key_of_another_threads_base_is_refused` (Err(EINVAL), waker unset), `key_of_a_dropped_base_is_refused`, `own_key_is_accepted` (watch present, waker set, clean drop). error_tests and sigfd_tests byte-identical |
| Q4 block daemon_posix.rs:133-137 | daemon_posix.rs Drop | gone with the event (the watch replaces it) |
| header / X5 wording | daemon_posix.rs 6, 14, 19 | header: the epoll fd is an `FdWatch`; imports: `c_short`, `c_void` dropped, `use libtransmission::timer_ev::FdWatch` |

Not touched: `StopHandle` (Fix A, D-19041), its comments at daemon.rs 183, 197 ("poll-fd callback": now the signal watch;
outside the grant, S5 may reword), daemon.rs:5 header and tr_main comment 1007 (outside the grant), on_rpc_callback
(comment 646 is accurate as is: the stop waits for the next status tick). All in-crate tests of daemon.rs (from
`mod pidfile_tests` to the end) are byte-identical (checked with diff against 72608df6).

## 2. Unsafe per file (scripts/count-unsafe.sh; ci-logs/C104-S4a-count-unsafe-before.log / -after.log, rc 0)
| file | before (S2 head) | after | delta | design r4 |
|---|---|---|---|---|
| crates/daemon/src/daemon.rs | 23 | 19 | -4 | 23 -> 18 (-5) |
| crates/daemon/src/daemon_posix.rs | 14 | 10 | -4 | 14 -> 10 (-4) |
| crates/libtransmission/src/timer_ev.rs | 6 | 6 | 0 | 0 |
| workspace TOTAL | 2025 | 2017 | -8 | about -9 |

daemon.rs: gone `event_base_new` block, `event_base_free` block, `TimerEvent` del/free block, `event_new` block,
`event_add` block, production `periodic_update_cb` decl (-6); in: the `#[cfg(test)]` extern C shim (+1, as the design)
and the status closure's `&*rt` (+1, departure D1 below). daemon_posix.rs: gone `poll_fd_cb` decl, `&mut *arg`,
del/free block, `as_ref`, `event_new`, `event_add` (-6); in: `unsafe impl Send for SendPtr`, the closure's state
deref (+2); kept: `&*state.rt`, loopexit block, `Box::from_raw`.

Q-D comparison, as measured (D-10601: AssertSend only if lower): C-callback form = the S2 daemon_posix.rs with only the
now-safe del/free block removed, daemon.rs identical in both forms (ci-logs/C104-S4a-count-unsafe-ccallback-form.log,
scratch root): daemon.rs 19, daemon_posix.rs 13, so S4a net -5; AssertSend form: 19 + 10, net -8. AssertSend is lower
by 3 (the design's figure: -9 vs -6, also 3 apart): chosen. The create/use/drop condition is for the cross-thread drop
review (S4a-handoff.md).

## 3. SAFETY contract texts (new or reworded)
- `unsafe impl Send for SendPtr` (daemon_posix.rs): "(D-10601 Q-D) the pointer is created in `SigGuard::new`, used only
  by the watch closure, and dropped only with the closure; all three on the daemon loop thread. `SigGuard` and
  `EventBase` are `!Send` (raw pointers), so each stays on the thread that made it, and `SigGuard::new` accepts only the
  key of an `EventBase` made on the calling thread (`EventBase::is_this_threads`, checked at run time). The closure runs
  only inside that thread's `EventBase::dispatch` (the loop-thread contract). It is dropped in `remove_source`, called
  by `SigGuard::drop` on that thread after the bridge lock is released, or with the base's sources in `event_base_free`
  from `EventBase::drop`, also on that thread. No other thread holds the `FdWatch` or the base, so the pointer never
  reaches another thread."
- closure state deref (daemon_posix.rs `SigGuard::new`): the live SigState, freed only after the watch is removed; one
  `&mut` (loop thread only, never nested, no accessor, signal thread holds no pointer) (text of the old `&mut *arg`).
- loopexit (daemon_posix.rs `on_poll_readable`): null tv allowed; base is the daemon key, on its loop thread; a freed
  key is a registry miss (-1).
- dispatch (daemon.rs `EventBase::dispatch`): H1 form: `EventBase` is `!Send` and its key is not published, so this is
  the creating thread and the only one that runs it; every callback on the base (watch-dir timer, inotify watch, signal
  watch, status timer) is registered by start()/run() on this thread and may run here.
- status closure (daemon.rs `run()`): rt is the DaemonRt in its stable Box (tr_main), which outlives the timer
  (`live.status` is dropped in start() before it returns); the closure runs only on main inside `EventBase::dispatch`;
  shared access only.

## 4. Departures from the design
- D1 status closure `&*rt` (+1 unsafe in daemon.rs: 19, not 18). `Timer::set_callback` takes a `Box<dyn FnMut()>`
  ('static); the closure cannot borrow `&self`, and `DaemonRt` is owned by tr_main's Box (tr_main is outside the grant;
  an Rc or 'static form would change it). The design's count booked the shim but no deref for the production closure.
  The C-callback form has the same closure, so the Q-D comparison is unchanged.
- D2 the closure reads the base key from `SigState.base` (the design kept `base` in the state "as a key" and also named
  a captured `usize` copy): one copy instead of two, same value, same thread.
- D3 daemon.209 ("Couldn't add event"): arming the timer cannot fail, so the 1:1 log has no path. The anchor is kept as
  a comment at the `start_repeating` call so devcheck stays at 0 findings; S5 rewords or withdraws the row (DEVIATIONS.md
  is not in the grant). daemon.208 (create failure) is as dead as daemon.209: `EvTimerMaker::create` always returns `Some` (timer_ev.rs:468-470). S5 handles both DEVIATIONS rows.
- D4 `TimerEvent` is `#[cfg(test)]` (production no longer uses it; the design says "kept for the in-crate tests").

## 5. For S5 (records)
DEV rows: new daemon row "`SigGuard::new` returns `EINVAL` for a base key not made by `EventBase::new` on the calling
thread (Rust-only check; upstream has no such case)"; daemon.209 (D3); daemon.257 reworded (sec. 2.8 proof), .258
withdrawn, daemon_posix.006 reworded (the signal Poll fd is a watch); stale "poll-fd callback" text in StopHandle
(daemon.rs 183, 197), daemon.rs:5 and 1007 (outside the S4a grant).

## 6. Runs (all on the code of c144b52e; heavy slot heavyC2; load 19.3-21.7 at the cargo starts, other tracks' gates running)
| command | result | log |
|---|---|---|
| `scripts/dev.sh cargo test -p daemon` | rc 0: lib 11 (8 + 3 new), bug50b 2, bug89 1, rw25 7, rw31e 6, uns19 2 = 29/0 (S2: 26/0) | C104-S4a-test-daemon.log(.rc) |
| new test, key check disabled (`if false && ..`, scratch, reverted with a byte copy) | rc 101: `key_of_a_dropped_base_is_refused` and `key_of_another_threads_base_is_refused` FAILED, `own_key_is_accepted` ok (the tests catch a missing check) | C104-S4a-mut-keycheck.log(.rc) |
| `scripts/dev.sh cargo test -p libtransmission --lib rw31f` | rc 0, 85 passed, 0 failed | C104-S4a-test-rw31f.log(.rc) |
| `scripts/dev.sh cargo test -p libtransmission --lib timer` | rc 0, 65 passed, 0 failed, 2 ignored | C104-S4a-test-timer.log(.rc) |
| `scripts/dev.sh cargo fmt --all -- --check` | rc 0 | C104-S4a-fmt.log(.rc) |
| `scripts/dev.sh cargo clippy --workspace --all-targets -- -D warnings` | rc 0 | C104-S4a-clippy.log(.rc) |
| `python3 tools/devcheck/devcheck.py .` | rc 0, 0 findings (with the daemon.209 anchor kept, D3; without it: 1 c-anchor finding) | C104-S4a-devcheck.log(.rc) |
| `scripts/count-unsafe.sh .` before / after / C-callback scratch | rc 0; sec. 2 | C104-S4a-count-unsafe-{before,after,ccallback-form}.log(.rc) |

Not run here (COORD gate, D-626): G0, full ASan (`scripts/asan.sh test`), W22 / close-http 300 / race 500 / signal
parity (design risk list).

## 6. Review fixes (104-RV4, 104-RV5)
| Finding | File:line | Change |
|---|---|---|
| RV4 MINOR: SendPtr SAFETY ignores a cross-thread `event_base_free` with a forged key | daemon_posix.rs:92-103 | Added clause: harmless, `SendPtr` has no Drop impl and base keys are never reused (`NEXT_KEY`, ev_loop.rs:61, only counts up) |
| RV4 NIT: `Err(shim::errno())` can be `Err(0)` (`FdWatch::new` sets no errno) | daemon_posix.rs:~209 | errno 0 now returns `libc::EIO`. Departure: upstream's event_add failure path logs errno |
| RV4 NIT: record D3 said daemon.208 keeps its path | S4a-record.md sec. 4 D3 (and sec. 2.8 row) | Corrected: `EvTimerMaker::create` always returns Some (timer_ev.rs:468-470), so 208 is as dead as 209; S5 handles both DEVIATIONS rows |
| RV4 NIT: daemon.rs status-timer SAFETY cited a "stable Box (tr_main)" | daemon.rs:~937 | Now: `live` is a local of `start(&self)` and outlives the timer, which is dropped first at `live.status = None;` |

104-RV5 (cross-thread drop review): ACCEPT, no findings.
