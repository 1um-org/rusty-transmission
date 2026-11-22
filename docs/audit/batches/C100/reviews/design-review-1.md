# RW-31f design r1: independent design review 1 (worker 100-RV1, opus; review only, no code, no build)

Reviewed: `docs/audit/batches/C100/RW-31f-design.md` at 67e7a3e2 (branch C100-RV1). Code checked: `port` 94df0eef in the
worktree; stacked target A98-RW c8a872f2 read with `git show`. libevent C: `upstream/third-party/libevent/event.c` and
`test/regress.c` (main checkout, read only).

## Verdict: REJECT (revise to r2)

The overall direction holds: the bridge already owns the Poll, the heap and the callback rules; the per-file unsafe
counts the note starts from are right (session_thread.rs 21, timer_ev.rs 9, utils_ev.rs 7, daemon_posix.rs 14); the
A98 offsets are right; the DEV daemon.257 proof holds. But one migrated test cannot pass on the proposed evcompat (F1),
loopexit does not use libevent's mechanism (F2), S1 cannot be built as described (F3), and the evcompat API is unsound
as specified (F4). Count: 1 blocker, 8 major, 5 minor.

## Findings

### F1 (blocker) evcompat cannot hold two events on one fd; port02c `test_combined` fails unmodified
- Evidence: `tests/port02c_timer_regress.rs:833-880`: `combined_reader(base, &p0, ..)` (796-818) registers an `FdWatch`
  on p0 (`port02c_ev_adapter.rs:15`, `FdWatch::new`), then the loop at 849-861 makes a raw `event_new(base, p0, EV_WRITE)`
  on the same fd. Today these sit in two epolls (mio's and libevent's). Under evcompat both go into the one bridge Poll:
  `sync_io` (timer_ev.rs:861-871) does `registry.register` of a fd that `add_source` (780) already registered, epoll
  answers EEXIST, `registered` stays None, and the write event never fires: `run_until(.., 5000)` fails. libevent allows
  any number of events per fd (evmap). Sec. 2.3 says FdWatch/IoWatch are "unchanged" and sec. 2.6 maps fd events to
  "an io source"; neither handles a second source on a registered fd.
- Required: design a per-fd registration in the bridge (one epoll registration per fd, the union of the interests of
  every source on it, readiness fanned out to each source in a stated order, as evmap does), with its own goldens
  (FdWatch read + evcompat write on one fd; two evcompat events on one fd; drop of one keeps the other). State the
  delta to "byte-identical" bridge code this needs, and grep every test for the pattern (at least test_combined; check
  test_persistent, rw31c_*, rw31d_*).

### F2 (major) loopexit(NULL) and event_base_once(NULL or zero tv) are immediate activations in libevent, not heap timers
- Evidence: event.c:1844-1847 `event_base_loopexit` = `event_base_once(.., tv)`; event.c:2076-2082 a NULL or zero tv
  sets `activate = 1` and 2097-2098 calls `event_active_nolock_` (appended to the active queue, 3393). The active queue
  is drained in the same pass (`event_process_active_single_queue` loops `TAILQ_FIRST` until empty), so the exit callback
  runs in the current pass and the loop breaks at 1961: there is no extra pass. Sec. 2.1 "Exit" says the opposite ("a
  same-thread loopexit gets one more pass in which the exit timer fires stays as today"). With the proposed 0-delay heap
  timer, a loopexit called from (c) or (d) is armed after `batch_end` (timer_ev.rs:722, 731) and fires only in the next
  pass. That pass runs a poll, socket callbacks and posted work that libevent never runs, which changes the order of
  effects. Golden L5 asserts this extra pass ("an fd made readable in that callback is served in the extra pass").
  On S0 (real libevent) L5 fails as written.
  Also inconsistent: sec. 1.1 keeps `fire` "byte-identical", but `fire` calls `EvTimer::handleTimer` on every live heap
  entry (timer_ev.rs:753-759). An internal once timer is not an `EvTimer`.
- Required: loopexit(NULL) and once(NULL or zero tv) post to the work queue, as the design already does for
  ToggleLooping. Only a non-zero tv uses the heap, with a callback variant in `Armed` (so `fire` changes, and the note says so).
  Rewrite L5 to libevent's behaviour: callbacks already active, and those appended after the exit callback, still run;
  no fd is served after an in-callback loopexit. Add L5b: loopexit called inside a timer callback (pass (c)) ends the
  loop with no further dispatch.

### F3 (major) S1 as described does not build and pass alone
- Evidence: `ev_ctl` returns -1 on a null event pointer (timer_ev.rs:503-506). `add_source` (785-791) and `add_io`
  (825-828) fail when it does, so a bridge with no libevent events cannot register a socket. `for_base` (635-668) calls
  libevent `event_new` on whatever pointer it gets, which is UB for an evcompat base. Sec. 4 S1 says "the libevent-driven paths stay
  byte-identical (diff of 476-1105 shows only additions)" and "evcompat instances of both cases files". The thread cases
  go through `tr_session_thread`, `EvTimerMaker` and `FdWatch`. In S1 these still take libevent's `event_base` type and the
  libevent work event (the design's own "distinct type while both exist"), so no evcompat instance of
  `rw31f_thread_cases.rs` is possible before S2.
- Required: S1 states its native-bridge constructor and the branches it adds in `add_source`/`add_io`/
  `rearm_timer_event`/`remove_source` (not "only additions"). S1 also says that `for_base` stays libevent-only. In S1 only
  `rw31f_loop_cases` gets an evcompat instance. The thread cases' second run starts at S2.

### F4 (major, soundness D-19045) the safe evcompat functions that store a C callback are unsound; key pointers become `&mut`
- Evidence: sec. 2.6 makes `event_new`, `event_base_once` (and `event_add`, which arms it) safe. They store an
  `unsafe extern "C" fn` plus an arbitrary `*mut c_void`, and the loop later calls `cb(fd, what, arg)` (the "+1"). Safe code could
  then pass a dangling `arg` and get UB with no `unsafe` of its own. The +1 block has no valid SAFETY argument. Separately,
  `EvOwned::free_old` and the 1:1 deleters take `Option<&mut event_base>` / `Option<&mut event>`
  (utils_ev.rs:68-82, 176-205). Forming a `&mut` from a "key, never dereferenced" pointer is sound only if the type is a
  ZST or the key is a live allocation that nothing else accesses.
- Required: `event_new`, `event_assign` (if provided) and `event_base_once` stay `unsafe fn`, with the contract "cb may be
  called with arg until event_free / the once callback ran". The tests' existing blocks already cover them. The functions
  that take only keys (`event_add`, `event_del`, `event_free`, loop, loopexit, `event_base_free`) may be safe.
  `event_base` and `event` are declared as ZST opaque types (`[u8; 0]` + PhantomData), and the note says why the
  deleter's `&mut` is sound. Recount the S1/S2 unsafe delta (D-685: no obligation moved into a safe wrapper).

### F5 (major, PD-7 (4)) S4a drops the SigState under the bridge lock and makes an Arc cycle
- Evidence: in S4a the FdWatch closure owns the `SigState`. `remove_source` drops the closure under `state`
  (timer_ev.rs:799-811). `SigState` drop unregisters the signal-hook handlers, which "may wait in the registry half-lock
  for a handler running on `tr-signals`" (daemon_posix.rs:142-147). That is a blocking wait under a lock, which sec. 5
  says never happens. The closure calls `loop.loopexit`, so it holds a `LoopHandle` = `Arc<Bridge>`, and the bridge
  owns the closure: a cycle that keeps the Poll fd and the closure alive unless the watch is removed first.
- Required: SigGuard keeps the `SigState` (Box or Rc). The closure holds only a non-owning reference to it, or an
  `Arc` that is not the last one. The closure ends the loop through a `Weak<Bridge>` or a `got_term` flag handle. Also:
  either `remove_source` drops the removed closures after releasing `state` (a change to the RW-31c r4 rule at 809-810,
  then reviewed), or the design proves that no closure drop can block. Add to sec. 5 a general rule against closures that
  capture their own loop's `LoopHandle`.

### F6 (major) the wake protocol is not specified tightly enough to rule out lost wake-ups
- Evidence: sec. 2.1 wakes on an off-loop `arm` "iff the new deadline is earlier than `sleep_until`" but does not say
  where `sleep_until` is written. If the loop reads the heap top and writes `sleep_until` outside the `state` critical
  section that the arming thread uses, an arm between the two is lost until the old deadline (or forever on an empty
  heap). Also unstated: the atomic orderings of `work_signalled`; whether step (d) repeats until nothing is signalled
  (libevent drains work that callbacks keep posting in the same pass); what `loop_thread` means after `run` returned.
  The Poll is restored after a panicking callback (else every later `run` returns -1) by a drop guard, which is not
  mentioned. `fire()` runs on every pass, so a timer due within 1 ms (timer_ev.rs:721) can now fire up to 1 ms early on
  any socket or work wake, a new deviation that sec. 6 does not list.
- Required: write the invariant: heap peek and `sleep_until` in one `state` critical section just before `poll`; the
  arm compares under the same lock and wakes after unlocking. Then: `work_signalled` swap/store orderings (AcqRel or
  SeqCst), (d) loops until not signalled, a Poll restore guard, and the waker token filtered in the readiness mapping. Then
  either call `fire` only when the earliest deadline is due, or add the deviation row and a golden. Add a stress golden:
  10 000 cross-thread arms of a deadline earlier than the current sleep, each must fire within bound.

### F7 (major, D-697 / D-698 (1)) evcompat is our own design: libevent's own tests for the re-implemented API are owed; several goldens are weak
- Item 3 of the task: evcompat is not a 1:1 port. It has no evmap, no min-heap, no active queues or priorities, and runs
  on the bridge. So D-695's line-above form does not apply (a `//@ upstream:` section would have to quote all of event.c,
  coord-97.md:29). C lines as plain comments are allowed (precedent timer_ev.rs:617-621). The note is right to call it
  D-697. But D-698 (1) requires that, for an own design behind a library API, the library's own tests for that API be
  migrated and pass unmodified. port02c covers simple timeouts, event_once/never, del_wait and read/write. Missing for
  the functions evcompat adds: `test_loopexit` (regress.c:2034), `test_loopexit_multiple` (2067: two pending exits, the
  earlier wins, base kept alive by exit timers only), `test_event_base_new` (1993: persistent read, `event_base_loop(0)`
  returns 0 after the event is deleted).
- Weak goldens. T8: `fire` samples `now` before any callback runs (timer_ev.rs:719), so the 10 ms sleep inside the
  callback does not make the `now + every` mutation drift. The drift per fire is only the wake lateness (under 1 ms).
  Over 20 fires it stays inside "one lateness" times k, so the mutation survives. Make the loop late on purpose (a
  posted closure that blocks 30 ms just before each deadline) so `now + every` drifts 30 ms per fire. T2: the mutation
  checks only that B runs, not that B runs before the 0 ms timer; add a mutation that defers same-thread posts to the
  next pass. L6, L10, T6 and T9 all use one mutation (session_thread.rs:374). Also give each golden a mutation of the
  new loop at S1 (e.g. skip `waker.wake()`, skip the `sleep_until` check) to show the case catches the new-code bug class.
- Missing goldens: a post after the loop exited and before Drop is dropped on the dropping thread (session_thread.012;
  today only "runs or discards", session_thread.rs:853-867); a loopexit before `run` is honoured by the next run.

### F8 (major) Q3 asks the OWNER for an exception that only the user can give; keep the link.rs tests by default
- Evidence: D-697 (3), the user's words: "We can add new tests, but never remove on migrations"; worker rules line 6.
  Sec. 3.4 and Q3 propose to retire `evbuffer_round_trip` and `evhttp_new_succeeds`
  (crates/tr-libevent-sys/tests/link.rs:8-22, 51-59) with the crate. An OWNER ruling cannot waive a user ruling.
- Required: by default, no test is removed. Keep the crate (or just its tests and build.rs) as a non-member test crate
  outside the default workspace, the way `tools/u10d` is its own workspace, so the C library tests still exist and run on
  demand. Or bring a user ruling. `zero_timeout_timer_fires_once` moved to L9 is a move: record it in the test-change list.
  On `shim::Mutex::lock_raw`: agree to keep it with `raw_lock_unlock_across_calls` (conc.rs:721-735). PLAN RW-31f "What"
  (PLAN-units-rewrites.md:314) says delete, so S5 must update the PLAN text.

### F9 (major) shutdown order: registry removal after the drain loses the session_thread.012 guarantee; a lookup miss is undefined
- Evidence: sec. 5 point (3) orders "join, drain, then registry removal last". A curl-thread `queue_session_thread`
  between the drain and the removal finds the handle and posts into a channel nobody drains. The closure is never run.
  It is dropped by whichever thread drops the last `Arc<Bridge>` (the curl thread, or never if a closure in the channel
  holds an `EvTimer` that holds the bridge). Today's guarantee is that leftovers are dropped on the dropping thread
  (session_thread.rs:534-540). The note does not say what `queue_session_thread`, `run_in_session_thread` and
  `unique_lock` do on a registry miss; today `.unwrap()` panics (session.rs:1946, 1960).
- Required: after the join, remove the registry entry, then drain. On a miss, the closure is dropped on the caller (as
  libevent does with an event on a freed base: never run), with a debug log. `unique_lock` on a miss falls back or
  asserts, stated per caller (list the teardown callers). `event_base_free` and `EvLoop` drop clear the channel, the
  internal timers and the sources outside any lock, so no Arc cycle survives the base (libevent frees once-events in
  `event_base_free`).

### F10 (minor) inventory misses
- `tools/u10d/Cargo.lock:139, 315` (its own workspace; names `tr-libevent-sys`, stale after S3: regenerate or note).
- `Cargo.toml:14` `cmake = "0.1"` in `[workspace.dependencies]` (only user is tr-libevent-sys; remove in S3).
- `crates/README.md:54-57` (the tr-libevent-sys section; update in S3/S5).
- `tr_evthread_init` callers not listed in sec. 1.1: `tools/difftest/src/bin/difftest-lib.rs:390`,
  `tools/difftest/tests/lib_regress.rs:30`, `tests/rw31c_watchdir.rs:105`, `daemon.rs:1080, 1116, 1166`. The no-op entry
  covers them; list them.
- `tools/difftest` has no `unused_unsafe` allow (only the libtransmission lib.rs:14 and daemon lib.rs:13 allows exist).
  After S2 the blocks at `lib_dht.rs:165, 183, 188` around safe calls warn, which fails clippy `-D warnings`. S2 edits
  them or adds the allow.
- Sec. 3.1 omits `tools/difftest/tests/lib_regress.rs` (6) and the difftest-lib bin (both drive a base through
  lib_dht.rs).
- Everything else the grep finds is listed or is a D-695 Rust port (rpc_http.rs, sys_net.rs, rw31d_codec*.rs). No
  libevent call in a test body falls outside the evcompat subset (my grep over tests/, crates/daemon, tools/difftest).

### F11 (minor) line ranges
Spot-checked and correct on port and c8a872f2: session.rs 1946/1947, 1960/1961, 1968/1969, 2020/2021, 3799/3800,
4539/4540, 6866/6867, 8339/8413, 8420/8494; timer_ev.rs, session_thread.rs, utils_ev.rs, tr_udp.rs, daemon_posix.rs,
peer_io.rs, tr_lpd.rs, sys_net.rs and rpc_conn.rs are identical on both; daemon.rs differs only at 319-360,
announcer_udp.rs at 1798/1808, tr_dht.rs at 548/566, rpc_server.rs at 1526/1743, tests/mod.rs by +1 after 402 (B99/A98
as stated). session_thread.rs:374, 530, 577, 669, 701, 706 and timer_ev.rs:742, 786 (the mutation lines) are right.
Small fixes: `tr_udp_core::new` starts at tr_udp.rs:344 (S4b's "410-520" covers the two blocks at 428-431 and 507-510,
not the ctor head); `event_callback` is declared at 208 (205-207 are its `//|` lines and SAFETY note).

### F12 (minor) 1:1 deviations not listed
rpc_server.rs:2138 `session->timerMaker()` becomes a fresh `EvTimerMaker::new(handle.base())`: a deviation row is needed
(the session's maker is a `dyn TimerMaker`, session.rs:3744). `for_base` on an unknown or freed key (EvTimer::new_raw,
FdWatch::new) has no stated result: return None, or assert; it must not create a detached bridge whose timers never fire.

### F13 (minor) small design gaps
`std::sync::mpsc::Receiver` is not `Sync`; the bridge needs `Mutex<Receiver>` (or a Sync channel). Name the mio version
from vendor/mio/Cargo.toml rather than "1.2.5" in prose. Sec. 2.4 point 1 should also say that a safe cross-thread
`event_base_loopexit(key)` on a freed key is a registry miss (that is what makes it harmless from S2 on, not only the absence of a
published pointer).

### F14 (minor) Q1 vs the PLAN
PLAN-units-rewrites.md:317 puts RW-19 items 1, 3 and 12 into RW-31f. The note's reasoning for leaving 1, 12 and the data part
of 3 out is sound (8 mediator traits and the announcer, tracks A/B files). The ruling is needed before S5 marks
RW-31f done, and the S5 record must name the new home.

## What I checked and found sound
- DEV daemon.257 gone by construction (sec. 2.4): `StopHandle` holds only an `AtomicBool` and a `OnceLock<mio::Waker>`
  (daemon.rs:173-176). The Waker owns its eventfd for the life of `DaemonRt`. The only loopexit is on main in the
  poll-fd callback (daemon_posix.rs:117-120). From S2 on, a loopexit on a freed key is a registry miss. Holds in S2 and
  S4a, subject to F5.
- Drop order on the session thread keeps BUG-84 (lock released before the second loopexit and the join,
  session_thread.rs:525-532). Callback-drops-own-watch stays non-waiting (`wait_not_running` skips the own thread,
  timer_ev.rs:679). Off-loop drops of FdWatch/IoWatch/EvTimer wait with the lock released (676-683, 817).
- Pass order (a) work, (b) sockets, (c) timers, (d) work matches libevent's active queue: the work event that was activated
  first is at the head; the poll and timer events are activated by dispatch and `timeout_process` (event.c:1992-2005); and
  work activated during the pass is appended at the tail. This holds once F2 and F6 (d loops) are applied.
- Return values of the run pseudo-code (1 on empty, ONCE and NONBLOCK exits, -1 on a re-entrant or concurrent run)
  match event.c:1923-2025. L1, L3, L4, L8 and L9 have mutations that kill them. L9 (link.rs body) returns 1 as asserted.
- Unsafe starting counts per file are right (grep of non-comment `unsafe`: 21, 9, 7, 14; daemon.rs 23). The S2/S4
  deltas are plausible apart from F4's recount. Nothing is moved into helpers or macros as far as the note
  specifies.
- PD-7 coverage (sec. 5): lock-enabled bases while libevent exists, a separate drop review per stage, hang loops 90 in
  the D-19052 (c) reduced form with the C97 script, the rw13a stop rule, lateness and pulse against two base runs: all
  present. The one violation is F5.
- S4c registry: `Mutex<Vec<(usize, LoopHandle, Arc<RecursiveMutex>)>>` registered right after `Box::into_raw`
  (session.rs:8420, before anything can queue), removed in the session thread's drop. `session_thread_` is declared
  near the end, so it drops after the members that use the base (session.rs:3680, 3745). It removes the R1 retag; it is
  sound for cross-thread use once F9 is applied.

## Required for r2 (summary)
F1 per-fd registration design and goldens; F2 immediate-activation loopexit/once, L5 rewritten; F3 honest S1 scope; F4
unsafe callback-storing functions and ZST keys; F5 SigState ownership and no self-capturing handle; F6 the wake
invariant written out; F7 regress.c loopexit/base_new tests migrated, T8/T2 mutations fixed, new-loop mutations; F8
no-removal default for link.rs; F9 removal-then-drain and the lookup-miss rules; F10-F14 as listed.
