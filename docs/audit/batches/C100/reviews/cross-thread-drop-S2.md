# RW-31f S2 (the flip): cross-thread drop and shutdown review (PD-7 condition, D-19029 (4))

Reviewer: worker 100-RV8 (opus), wrote none of the code. Reviewed: branch C100-RV8 at daf0d8d5 (= C100-S2 head: 713eb94c
the flip, c776ca25 tests, daf0d8d5 record). Review only: no build, no run. Inputs: RW-31f-design.md r4 sec. 2.1-2.8 and
sec. 5 (drop points (1)-(9), F5 rule, "no blocking call under a lock"), RW-31f-design-addendum-S1S2.md (K1, K2, sec. 1.3-1.6),
C61/RW-31-gonogo.md sec. 4, the form of C87/reviews/RW-31e-fixA-xthread-review-1.md, S2-record.md, S2-handoff.md.
Code read: crates/libtransmission/src/ev_loop.rs, timer_ev.rs (Rust-only section 476-630 and EvTimer 123-470),
utils_ev.rs, session_thread.rs, session.rs (`tr_sessionClose` 6867-6894, `closeImplPart1/2` 6722-6850, field order
3681-3752, `queue_session_thread`/`run_in_session_thread`/`event_base` 1943-1972), crates/daemon/src/daemon.rs,
daemon_posix.rs, and every registrant on a loop: rpc_conn.rs, tr_udp.rs, tr_lpd.rs, watchdir_inotify.rs, peer_io.rs,
session.rs `BoundSocket`, ip_cache.rs timers, tools/difftest/src/lib_dht.rs. Line numbers: the files at daf0d8d5.

Threads: **L** = the loop thread of the base (session thread S for the session base, main M for the daemon base),
**M** = main (closes the session, owns the daemon loop), **S** = session thread, **C** = curl thread, **T** = any other
thread (tests, `tr-signals`).

## Verdict: ACCEPT

Every object registered on a loop is dropped either on its loop thread (no wait) or, off it, through a removal that
waits on the `idle` Condvar with `state` released (ev_loop.rs:379-385, 1046-1048, 1182-1184) and drops the removed
closures after the last unlock. Every turn is taken in one `state` section with its running marker (H6, K1 for once
callbacks), so no cross-thread removal can return between a check and its call, and `event_base_free` returns only
when no callback of the base runs or will run. A callback can free its own event, its own watch, its own timer
(BUG-83 flag) or its base without deadlock or use after free. No Arc cycle keeps a loop alive past its owner (the
owner's drop always runs `LoopCore::free`, which takes the events out). Work posted after the loop exit is dropped on
the dropping thread after the join and the work-event free (session_thread.012 holds). In production no `LoopCore::free`
and no `ActiveEvent`/`EvLoop` drop ever runs cross-thread while its loop runs (the session base is freed after the join,
the daemon and difftest bases on their only thread), so the K1 wait is never engaged outside tests.
DEV daemon.257 is gone by construction (sec. 4). One blocking wait under a lock exists (peer_io Drop, X2); it is
pre-existing (RW-31c), bounded, and not widened by S2. Findings X1-X7: 0 blocker, 0 major, 3 minor, 2 nit, 2 info;
none blocks S2. The registry rows of PD-7 point (3) and the queue miss rule are S4c's by plan (sec. 3).

## 1. Object table (who drops it, on which thread, what it waits for, lock held)

| object | created / registered (thread) | dropping thread(s) | wait | lock held while waiting / while dropping closures | verdict |
|---|---|---|---|---|---|
| `LoopCore` (`Arc`; Poll, Registry, Waker, ev_loop.rs:293-310) | `EvLoop::new` :1234-1239 / evcompat `event_base_new` :1409-1418 | last `Arc` holder, any: `LOOPS` (removed by `event_base_free` :1427), `EvLoop.core`, every `Bridge.core` (EvTimer/FdWatch/IoWatch, timer_ev.rs:506-508), `ActiveEvent.core`, the run's own clone (`event_base_loop` :1440-1443 holds one for the whole run) | none: closes the epoll fd, the registry dup and the eventfd (non-blocking) | none (`LOOPS`/`EV_KEYS` never drop a strong Arc under their lock: `remove` returns it out, `retain` drops `Weak` only, :1427-1430) | OK, drop point (1). The Poll is never dropped by a run: `PollGuard` puts it back (:334-343) and the run's caller holds an Arc, so the Poll always dies with the core |
| `LoopCore::free` = `event_base_free` / `EvLoop` drop (:1020-1052, :1273-1277, :1426-1431) | owner thread | session base: M after the join (session_thread.rs:443, then field `evbase_` :684); daemon base: M after `dispatch` returned (daemon.rs:875); difftest: the creating thread (lib_dht.rs:188); utils_ev deleter :179 | K1: while `running` is on another thread (:1046-1048, Condvar, `state` released); never on the loop thread itself | none while waiting; queue and events dropped after the last unlock (:1049-1051); fd deregistration under `state` (epoll_ctl, non-blocking, :1025-1031) | OK, drop point (4). In production never cross-thread while the loop runs |
| evcompat event (`event_new` C callback, `EvCb::Many`) | any thread, `event_new` :1499-1518 | caller of `event_del`/`event_free` (:1595-1606) or `free` | `wait_not_running(Event(id))` (:974-996) | none: `del` waits on the guard it passed in and drops it before the wake; `free_event` drops the removed `EvEvent` after the guard (:991-995) | OK, drop points (2), (9) |
| evcompat once / loopexit-tv (`EvCb::Once` / `EvCb::Exit`) | `event_base_once` :1530-1578, `event_base_loopexit` :1464-1481 | L at its turn (`take_turn` :515-524 moves the closure out, removes an emptied entry), or `free` | n/a at the turn; `free` as above | the entry removed under `state` holds `Once(None)` or `Exit`: no closure dropped under the lock | OK |
| `Activation::Once` (`once_now`, `event_base_once` NULL tv) | any thread: `EvLoop::once_now` :1262, `ev_loop::once_now` :1282-1287 | L (consumed by `call`, :543) or `free` (queue taken, dropped after unlock :1050); refused on a freed core: dropped by the caller after `state` (parameter outlives the guard, `push_activation` :888-901) | `free` waits for it: `Running::Once` set in the popping section (:718-721) | none | OK (K1) |
| `ActiveEvent` (session work event) | M in the constructor, session_thread.rs:373-380 | M after the join, session_thread.rs:448 (`free_event`, :1308-1312) | none in production (loop joined); `Running::Event(id)` otherwise | none; its closure (a `Weak<Shared>`) is dropped after the unlock, so `Arc::get_mut` at :452-453 holds | OK, drop point (3) in S2 form |
| `EvTimer` (via `EvTimerHandle`, `Box<dyn Timer>`) | owner thread (session timers on M in `new_with_rpc_func` session.rs:8520-8524; most others on S; daemon watchdir on M) | owner thread: S for the session's timers (`closeImplPart1` session.rs:6726-6731; save timer queued to S :6829 or drained on M); M for `ip_cache_` (field drop, already stopped by `try_shutdown` ip_cache.rs:577-584 on S) | `disarm_timer` = `free_event` (timer_ev.rs:404-409 -> 541-543 -> ev_loop.rs:1084-1086) | none; the entry's closure captures only `timer as usize` (timer_ev.rs:532-538): nothing of note dropped | OK. Self-drop from its own callback: no wait (same thread), BUG-83 flag (timer_ev.rs:353-363, 410-415) |
| `FdWatch` (BoundSocket session.rs:4565, tr_udp.rs:67, tr_lpd.rs:902, rpc_conn.rs:287, watchdir_inotify.rs:215) | S (session base) / M (daemon watchdir) | S: `bound_ipv*_`, `lpd_`, `rpc_server_` in `closeImplPart1` (session.rs:6731-6737), `udp_core_` in `closeImplPart2`; M for the daemon watchdir (daemon.rs:872) | `remove_watch` waits only for its own ids on another thread (ev_loop.rs:1182-1184) | none; removed closures dropped after the unlock (:1190). Every user drops the watch BEFORE closing the fd (session.rs:4581-4587, tr_udp.rs:534-545, tr_lpd.rs:602-610, rpc_conn.rs:120-122/202, watchdir_inotify.rs:132-142) | OK, drop point (2) |
| `IoWatch` (rpc_conn.rs:441 per connection; peer_io.rs:1160) | S | rpc_conn: S (`home` assert, rpc_conn.rs:266-273); peer_io: S normally, any thread when the last `SharedPtr<tr_peerIo>` drops elsewhere (handshake_test) | `remove_watch` of both ids | peer_io: **session lock held** (peer_io.rs:1112 then `close()` :1122 -> :1245): X2. rpc_conn: none | OK; X2 recorded |
| evcompat event of the daemon: `SigGuard` poll-fd event, status `TimerEvent` | M | M after `dispatch` returned: `live.status = None` daemon.rs:873, `live.sig = None` :874; error paths drop the same guards in field order (`Live` :158-165: status, sig, base) | none (L = M, loop returned) | none; `SigState` freed by `Box::from_raw` after `event_free` returned, outside any bridge lock (daemon_posix.rs:130-147) | OK, drop point (6) in S2 form (S4a's `SendPtr` form is not reviewed here) |
| `StopHandle.waker` (daemon's own mio Waker) | M, daemon_posix.rs:168-173 | M with the `DaemonRt` Box | none | none | OK: a wake after the inner Poll closed writes its own eventfd (daemon.rs:180-188) |
| work items (`Box<dyn FnOnce + Send>` in `Shared.work_queue_`) | any thread, `queue` session_thread.rs:483-497 | S (run, `on_work_available` :604-626) or M in the drain after the join and the work-event free (:451-455) | none | `work_queue_` lock only for the `mem::take`; closures run and drop with no lock (:615-624, :454) | OK, session_thread.012; X7 (info) |
| `Arc<Shared>` | M | M: `drop(shared)` :451, field `shared_` last (:686) | none | none. Other holders: the thread closure `args` (gone with the join), the `once_now` closure (consumed in the first pass; the constructor waits for it, :395) | OK |
| `Bridge` (`Arc<LoopCore>` wrapper) | per EvTimer/FdWatch/IoWatch, `Bridge::find` timer_ev.rs:512-515 | with its owner | none | none | OK |
| evbase/event `EvOwned` handles (utils_ev.rs:98-146) | owner | owner only (`NonNull` field: `!Send`) | as `event_base_free` / `event_free` | none | OK |

## 2. Shutdown paths

1. **Session close** (`tr_sessionClose`, M): `run_in_session_thread(closeImplPart1)` (session.rs:6874-6889), wait on the
   promise (:6890). On S: part 1 drops timers, rpc server, dht, lpd, port forwarding, bound sockets (each a same-thread
   removal, no wait); part 2 runs inside `save_timer_`'s own callback, stops it (same thread: `free_event` does not wait,
   the turn's `EvFn` clone keeps the closure), hands the handle to the queue (:6825-6830), drops announcers, peer manager,
   udp core, sets the promise. M then drops the session Box (:6894): fields in declaration order (session.rs:3681-3752),
   `session_thread_` near the end; its Drop (session_thread.rs:413-456): `loopexit` (immediate Exit), Deadline wait on the
   Condvar (mutex released while waiting), unlock (BUG-84), second `loopexit` (a cross-thread `push_activation`: the
   wake protocol wakes a polling loop, ev_loop.rs:888-901), join with no lock held, work event freed (no wait: joined),
   `Arc::get_mut` + drain on M; then `evbase_` (EvLoop drop = `free`, no wait: joined) drops what is still registered
   on M. No lock is held across the join or any wait. OK.
2. **`tr_session_thread` drop** (tests, the constructor's owner): the same body; `p6_session_thread_tests` cover queued
   work run or dropped (session_thread.rs:768-782). OK.
3. **Daemon stop by signal**: `tr-signals` writes the self-pipe -> the daemon base reports the inner Poll fd -> `poll_fd_cb`
   on M (daemon_posix.rs:92-121) -> `rt.stop()` -> `request()` (flag + same-thread inner Waker write) -> flag seen ->
   `event_base_loopexit(state.base, NULL)` on M: a same-thread `push_activation` (no wake needed, the loop is not
   polling). Dispatch returns; `start()` drops watchdir, status, sig, base, then closes the session (daemon.rs:872-876).
   No other thread touches the base. OK.
4. **Daemon stop by RPC (fix A, D-19041)**: S's `on_rpc_callback` does one atomic store (daemon.rs:644-652,
   `request_deferred` :190-192). M's status tick (`periodic_update_cb` :635-642, a timer turn on M) calls `request()`;
   the inner eventfd write makes the inner Poll ready, the outer fd is reported on the next poll, `poll_fd_cb` loop-exits
   on M. Unchanged by S2 apart from the loop under it. OK.
5. **Daemon stop by error**: `SigGuard::new` failure -> the partial guard drops inside `new` (event del/free if made,
   then the state, daemon_posix.rs:179-193), `start` returns `Err(Init)` and `Live` drops base after sig (field order);
   contended config dir -> `tr_sessionClose` then `Live` drop; `event_new`/`event_add` failure or `dispatch == -1` ->
   `run` returns, normal shutdown order. All on M. OK.
6. **Base free with live events**: `free` (ev_loop.rs:1020-1052) sets `freed`, deregisters fds, clears heap/armed,
   takes queue and events in ONE section, wakes a polling loop (K2), waits for a cross-thread turn (K1), drops after the
   last unlock; every producer refuses on `freed` (:891, :928, :1069, :1093, :1113, :1133) and `run_loop` returns -1 at
   the top of the next pass (:597-600). Later removals by surviving owners (EvTimer, FdWatch, IoWatch, ActiveEvent,
   evcompat keys until the `EV_KEYS` retain :1430) find no entry and do nothing. Freed from a callback of the base
   itself: no wait, the rest of the pass finds nothing (take_turn, step 4 `fds.get` :801, `fire` empty heap), -1. OK.

## 3. Points asked

- **Callback drops its own registration or the base.** Own evcompat event / ActiveEvent: `free_event` on the loop thread
  does not wait (`wait_not_running` compares the thread, :381); the closure lives on the turn's clone until `call`
  returns (:531-545; the clone drops before `RunGuard` clears the marker). Own timer: BUG-83 alive flag
  (timer_ev.rs:353-363) - `handleTimer` touches nothing of the timer after a self-drop. Own IoWatch: peer_io's closure
  holds the strong reference across the callback, so the io's Drop runs on L inside its own window (peer_io.rs:1194-1220),
  `remove_watch` does not wait. Own base: as path 6. No deadlock, no use after free.
- **Arc cycle.** No production closure on a loop holds a strong handle of its own loop: EvTimer entry = `usize`;
  FdWatch/IoWatch closures = `usize` addresses (tr_udp, tr_lpd, BoundSocket, watchdir) or `Weak`/`WeakPtr` (rpc_conn,
  peer_io); work event = `Weak<Shared>`; `once_now` = `Arc<Shared>` (holds no loop handle, consumed in pass 1). The header
  rule (ev_loop.rs:23-25, review S1-r2 P3) allows a cycle through a bridge watch and breaks it in `free`; both owners of
  a base (`EvLoop` drop, `event_base_free`) always run `free`, so no cycle survives the owner. The loop thread itself is
  never kept alive by an Arc: it ends by Exit, emptiness or `freed`.
- **Posted after loop exit (session_thread.012).** A `queue` after loop 2 returned pushes to `work_queue_` and appends an
  `Activation::Event` that no loop runs; after the join M frees the work event, then drains: the closures are dropped on
  M, never run (session_thread.rs:445-455). The stray activation (no closure) goes with `free`. Holds.
- **Registry removal order (PD-7 (3)).** S2 has no `SessionLoops` registry (S4c, design 2.7); the order in S2 is join ->
  work event -> drain (session_thread.rs:443-455), with the S4c slot marked at :445-446 ("the registry removal of S4c goes
  before it"), as S2-handoff.md says. Consistent with the stage; S4c's review checks the real order.
- **Registry miss per caller (S2 form).** `Bridge::find` miss (null, unknown, freed key; timer_ev.rs:512-515): EvTimer
  never starts and logs (timer_ev.rs:207-210; X3 for a base freed after `new_raw`); `FdWatch::new`/`IoWatch::new` None:
  BoundSocket logs an error (session.rs:4567-4569), tr_udp closes the socket (tr_udp.rs:70-78), tr_lpd leaves it unwatched,
  rpc_conn `start` returns None / accept returns and the socket closes, watchdir reports the failure, peer_io keeps
  `io_watch_` None (TR_ASSERTs at peer_io.rs:1752-1797 catch a later enable in debug builds); `Bridge::for_base` panics
  (test-only caller). `ev_loop::once_now` miss: -1, closure dropped on the caller (X1). evcompat: -1 / null / no-op as
  documented (:1426-1623); daemon ignores a loopexit -1 (unreachable, M owns the live base). `queue_session_thread`/
  `run_in_session_thread` on a session whose thread object is gone: still `unwrap()` (session.rs:1947, 1961): P4,
  homed to S4c's miss rule, not changed by S2.
- **Blocking call under a lock (PD-7 (4)).** `epoll_ctl` under `state` (non-blocking); `poll` with no lock (Poll taken out,
  :586, :626-636); every `Waker::wake` after the unlock (:897, :922, :967, :981, :992, :1042, :1077, :1150, :1187); all
  waits on the Condvar (`state` released); closure drops after the unlock (F5, sec. 1 table). `call` holds the event's own
  `cb` mutex across its callback (:540): taken nowhere else, one loop thread per base (`running_loop`), so it is never
  contended and orders before `state` only (cb -> state; nothing takes state -> cb). Session close: no lock across the
  join or the Deadline wait (BUG-84 kept). Daemon: `SigState` (signal-hook half-lock) freed after `event_free`, outside any
  loop lock. One site waits under a lock: X2.

## 4. DEV daemon.257 (cross-thread loopexit race), D-19029 (6)

**Gone by construction in S2.** (a) No thread but M can reach the daemon base: `EventBase` is `!Send` (raw pointer,
daemon.rs:106-108); `StopHandle` (the only object S gets, as RPC user data) holds an `AtomicBool` and a `mio::Waker`, no base
key (daemon.rs:173-176); the key in `SigState.base` is read only by `poll_fd_cb` on M. (b) The only `event_base_loopexit`
on the daemon base is M's, inside M's own poll-fd callback (daemon_posix.rs:117-120). (c) New with S2: even a
cross-thread `event_base_loopexit` would now be sound - it is a `push_activation` under the loop's `state` with the
invariant-W wake (ev_loop.rs:888-901, 1464-1475), and on a freed key it is a registry miss returning -1 (:1465), never
a call on freed memory or on a non-notifiable base. (d) A late `StopHandle::request` writes the Waker's own eventfd,
live as long as the `DaemonRt` Box. The libevent race the row describes (loopexit from another thread on a base that is
not notifiable or already freed) cannot be written any more. The DEV row rewording is S5's (design sec. 6).

## 5. Findings

| id | severity | where | finding | required change |
|---|---|---|---|---|
| X1 | minor | session_thread.rs:567-568 (wait at :395) | The `once_now` result is ignored. On -1 the `toggle_looping` closure is dropped unrun, `is_looping_` never turns true and the constructor's wait at :395 (no timeout) blocks forever. Unreachable today (the base is live and owned by the waiting constructor; `push_activation` refuses only a freed core), but the silent ignore hides the invariant; upstream's `event_base_once` result was also unchecked, the Rust form has a clear miss value | `TR_ASSERT!`/`debug_assert_eq!(.., 0)` with a message on the result, or a one-line comment why it cannot miss (S4c, or S5 note) |
| X2 | minor (pre-existing, not widened) | peer_io.rs:1112 + :1122 -> :1245 -> ev_loop.rs:1182-1184 | `tr_peerIo::drop` takes the session lock (`unique_lock`) and then drops the IoWatch, whose `remove_watch` waits while the loop thread runs one of the watch's turns: a blocking wait under a lock (PD-7 (4)). Bounded: such a turn finds the io's strong count 0, its `weak.lock()` fails and it returns without taking any lock (peer_io.rs:1194-1201; `call` takes only the event's own `cb` mutex, ev_loop.rs:540). In test builds the RW-31c io pause/hold hooks (ev_loop.rs:548-560) run first, so a test can stretch the wait (by design). Same as the RW-31c bridge (its `remove_io` waited the same way) | none for S2; the S5 record lists it as the single blocking-under-lock site with this bound, so the PD-7 (4) answer reads "one, bounded" |
| X3 | minor | timer_ev.rs:207-215, ev_loop.rs:1069-1071 | An EvTimer made while its base was live (`Bridge::find` hit at `new_raw` :127) and started after the base was freed: `arm_timer` refuses (no entry, no closure: memory-safe), but `start` still sets `is_running_ = true`, so `isRunning()` reports a timer that never fires; DEV timer_ev.001 says `is_running_` is set only when armed. No production path starts a timer after its base is freed (the session base is freed last, after every owner's teardown) | let `arm_timer`/`Bridge::arm` return whether it armed and set `is_running_` only then (granted range 476-630 plus line 212-215 needs a grant), or state the dead-core case in the new timer_ev DEV row ("never starts") |
| X4 | nit | ev_loop.rs:1066-1072 | `arm_timer`'s `make` is moved into `or_insert_with`; when the entry exists it is dropped there, under `state`. Harmless for the one caller (`Bridge::arm`'s `make` captures a `usize`), but it is the one place a caller-supplied closure can drop under the lock, against the "closures dropped after unlock" rule (F5) | call `make()` (or drop it) outside the section, or a doc line: "`make` must own nothing whose drop takes a lock" |
| X5 | nit | daemon.rs:105, 111, 121, 802-803; daemon_posix.rs:5-6, 89-93, 123-124, 133, 183 | Stale libevent wording after the flip: "Owns the libevent base", "Call `tr_evthread_init` first so the base is lock-enabled", the daemon.258 comment "lock-enabled and notifiable" (the call is a no-op now), "libevent passes arg / never nests it", `self.0`. Behaviour is right; the text is not | reword in S4a (it rewrites these blocks) or S5 (daemon.258 withdrawn) |
| X6 | info (upstream semantics) | session_thread.rs:427-443, ev_loop.rs:584 | If loop 1 is still inside one callback when the 5 s Deadline expires, the second `loopexit` can be consumed by loop 1 too; loop 2 (`run(0)`, `got_term` reset at entry) then runs until empty, and an armed timer or a live watch keeps the join waiting. libevent behaves the same (`event_gotterm` reset at `event_base_loop` entry, event.c:1954; NULL-tv loopexit is a once activation). S2 neither adds nor removes the window | none (S5 may note it with the .013 row) |
| X7 | info (pre-existing, upstream order) | session_thread.rs:451-455, session.rs:3681-3752 | The .012 drain runs inside `drop(Box<tr_session>)` (session.rs:6894) after the fields declared before `session_thread_` (`session_mutex_`, `peer_mgr_`, `torrents_`, ...) are dropped. A leftover work closure whose own drop touches the session (e.g. one holding the last `SharedPtr<tr_peerIo>`, whose Drop calls `unique_lock(session_)`, session.rs:2024) would read a dropped field. Upstream has the same order (`session_thread_` is the first C++ member, destroyed last). Only C can post that late (P4); S2 does not change it | none for S2; S4c's miss rule (drop on the caller after `REG`) removes the late post; S4c's review rechecks |

Counts: blocker 0, major 0, minor 3 (X1-X3), nit 2 (X4, X5), info 2 (X6, X7).

## 6. Not reviewed here
S4a (`SendPtr`, `SigGuard` key check, native daemon form), S4c (`SessionLoops` registry, miss rules, `unique_lock`), the
RES-1/BUG-95 thread-bound timer captures listed in S2-record.md sec. 5 (pre-existing, recorded there; the closures run on
the same thread as under libevent, and each owner stops its timers on S before any off-thread drop: ip_cache
`try_shutdown`, ip_cache.rs:577-584).
