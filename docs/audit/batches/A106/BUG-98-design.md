# BUG-98 design r1: EvTimer's own state is shared with the loop thread unsynchronized (A106, worker 106-D98 opus; no code, no build)

Base: 15212a09 (C100-R). Lines are of that base, `crates/libtransmission/src/` unless named (port cb88b9ee: the same
lines -1 in timer_ev.rs). This note is BUG-95's finding F-1 (BUG-95-design.md sec. 7) made a unit. Its fix replaces
the "candidate fix" written there. Read: timer_ev.rs (whole), ev_loop.rs 496-545 (take_turn/call), 970-1000
(del/free_event), 1060-1090 (arm_timer/disarm_timer); timer.rs; BUG-95-design.md; upstream timer-ev.cc, timer.h,
session.cc, session-thread.cc, torrent.cc, peer-mgr.cc, announcer.cc, ip-cache.cc, webseed.cc; scripts/miri.sh,
scripts/asan.sh; C100 S4c-record.md sec. 5 and its 104-M1 row.

## 0. The race, precisely

The EvTimer is reached two ways. The owner thread uses `EvTimerHandle::with`, which forms `&mut EvTimer` from the root
pointer (timer_ev.rs:435-438). The loop thread calls `EvTimer::handleTimer(root)` from the loop entry's closure
(timer_ev.rs:532-541). LoopCore runs that closure with no lock held (ev_loop.rs:529-545 `call`). The `state` lock
(ev_loop.rs:1068-1090) orders only the queue (entry, deadline, running marker). Nothing orders the EvTimer's own fields:

| field | loop thread (handleTimer) | owner thread |
|---|---|---|
| `is_running_` (396) | W 341 | R 165, 188, 303 (applyChanges), 373; W 178 (after disarm), 216 (after arm) |
| `is_repeating_` (395) | R 341 | R 211, 243, 265, 275; W 282 |
| `interval_` (394) | none | R 197, 204, 211-212, 234, 247; W 254 |
| `callback_` (397) | R 348; W 351 (`take`), 361 (put back) | W 225 (`set_callback` replace, drops the old Box there) |
| `running_alive_` (399) | R 343; W 355, 358 | R 413 (Drop, after disarm: ordered by `state`, see 2.3) |
| the whole struct | raw-pointer accesses, statement-scoped | `&mut EvTimer` for each call (`with`, 437); `&mut self` of `Drop` (406) through `Box::from_raw` (431) |

Three distinct defects:
- **D1 (data race on flags and callback).** Any owner-thread call above can run while handleTimer runs, with no
  happens-before. For `callback_` it is not just a race on a value. `Option<Box<dyn FnMut()>>` is two words. A
  concurrent `take` (351) and replace (225) can both see the old Box, so it is dropped twice, or one side sees a
  torn fat pointer.
- **D2 (lost wake-up, logic).** `start` arms (212) and only then stores `is_running_ = true` (216). A single-shot timer
  with a small delay can fire on the loop thread between the two: handleTimer stores `false`, then the owner stores
  `true`. The timer is then marked running but has no deadline, and every later `start()` is a no-op (188). Upstream
  has the same order (timer-ev.cc:68-70).
- **D3 (aliasing in the drop).** `EvTimerHandle::drop` rebuilds the Box (431), and `EvTimer::drop(&mut self)` only then
  disarms (408-410). While the loop thread is inside handleTimer, the disarm waits (ev_loop.rs:987-996). During that
  wait the owner already holds a protected `&mut EvTimer`, and the loop thread still writes `running_alive_` (358) and
  `callback_` (361) through the raw pointer. This is UB under Stacked and Tree Borrows. `with` (437) has the same shape
  for every setter.

## 1. Reach: production timer operations off the owning loop thread

Method: every `start_repeating(`, `start_single_shot(`, `.start()`, `.stop()`, `.set_interval(`, `.set_repeating(`,
`.set_callback(`, `create__2(` hit in crates/ and tools/ outside tests (73 hits; the BUG-95 caller table, sec. 2, is
the same set seen from the callback side). Each hit was traced to the thread it runs on. tr_sessionSet* and the
tr_torrent* setters reach timers only through `run_in_session_thread` (session.rs:1604; e.g. port forwarding
7078-7083, tr_torrentStart torrent.rs:4419-4442, setSettings__2 via 5605-5618, the web response via 4062-4069). So
the off-loop sites are the constructors that run on the caller's thread, while the session thread's loop is
already running (it starts in `tr_session_thread::create`, session.rs:8002):

| # | site (base lines) | thread | timer ops off-loop | armed / repeating at that moment? | fields that can collide |
|---|---|---|---|---|---|
| 1 | session.rs:8100, 8102, 8104 (now/queue/save `create__2`), 8111, 8113, 8115 (`start_repeating` 1 s, 1 s, 360 s) | caller of tr_sessionInit / `tr_session::new` (session.rs:4544) | create + set_callback, then set_repeating, set_interval, start | Not armed until each start. After it, the timer is repeating and the loop may fire it 1 s later. | `is_running_`: owner W 216 vs loop W 341 at the first fire. Also `with`'s `&mut` (D3 shape) during the start. |
| 2 | ip_cache.rs:530 (set_callback x2), 532 -> 189 (`start_repeating` 30 min) | same (session.rs:8086) | set_callback, start_repeating | as 1 | as 1 (and BUG-95 sec. 3.1: the Rc/Weak counts) |
| 3 | announcer.rs:632 (set_callback), 638 (`start_repeating` 500 ms) | same (session.rs:8094) | set_callback, start_repeating | as 1, first fire after 500 ms | as 1 |
| 4 | peer_mgr.rs:3663, 3667, 3674 (`create__2` x3), 3683, 3685, 3687 (`start_repeating` 500 ms, 1 min, 10 s) | same (session.rs:8095 `tr_peerMgrNew`) | create + set_callback, start_repeating | as 1, first fire after 500 ms | as 1 |
| 5 | webseed.rs:403 (`create__2`), 417 (`start_repeating` 2 s) | caller of `tr_torrentNew` (torrent.rs:5324) -> `init` 5235 -> `addTorrent` session.rs:8183 -> `tr_peerMgrAddTorrent` peer_mgr.rs:4804 -> `tr_swarm::new` 2192 `rebuild_webseeds` -> `create_for_swarm` webseed.rs:780. Production caller off the session thread: the daemon's watchdir `onFileAdded` on main (crates/daemon/src/daemon.rs:359); any C-API client thread | create + set_callback, start_repeating, under the session lock (`init_dirs_`) | as 1, first fire after 2 s (one timer per webseed, per torrent added) | as 1. The session lock does not help: handleTimer writes `is_running_` before the callback takes that lock. |
| 6 | timer drops on the tr_sessionClose caller thread (session.rs:6503: `ip_cache_` and the fields not reset in closeImplPart1/2) | closer | Drop | No: stopped on the loop thread before (ip_cache try_shutdown, 580-583; now/queue/save reset at 6335-6339) | none in practice; D3 shape only |

Not off-loop (owner thread == loop thread, so handleTimer and the operation are serialized; a call from inside the
callback is the BUG-83 re-entrant case):
- daemon status timer: daemon.rs:936-941, on main before the dispatch on main at 944;
- watchdir_generic.rs:66, 71 and watchdir_base.rs:81, 251: the daemon base's thread;
- port_forwarding.rs:296-364 (via run_in_session_thread);
- ip_cache.rs:198, 582, 792, 862, 904: the timer callback, the web response hop, try_shutdown on the session thread;
- session.rs:4640 (inside on_now_timer), 6383-6386 (closeImplPart1);
- announcer, tr_lpd.rs:562-583, handshake.rs:225-231, peer_msgs.rs:2669-2679, peer_io.rs:985 and 1937
  (`flush_outbuf_soon`, 0 ms single shot), tr_dht.rs:550-974, rpc_server.rs:2141-2165, rpc_conn.rs:299 and 674,
  webseed.rs:458, tr_utp.rs:326 and 402, peer_mgr.rs:3730 (`rechokeSoon`, from `on_torrent_started` after the
  start hop) and 3784: all on the session thread;
- tools/difftest lib_dht.rs:86-92: a MockTimer, not an EvTimer.

**Result: 5 production site groups (13 timer starts per session, plus 1 per webseed of a torrent added off-thread),
all of one shape: a fresh timer is created, given its callback and started from the caller thread.** No production
path stops, re-arms, or sets the interval or callback of an already armed timer from a thread other than the loop thread. So:
- **Collision in production:** the start's `is_running_ = true` (216) against the first handleTimer write (341), at
  least 500 ms later. In practice the caller has long since released a lock the loop acquires before it fires. For
  1-4 that is the initImpl queue push right after the constructor (session.rs:4550-4556). For 5 it is any later arm.
  That makes the race formally unordered but not observed. With D3, these accesses are still undefined behaviour in
  the Rust model, and a safe API (`EvTimerMaker::new(base).create()` on any thread) reaches them.
- **D1 for callback_ and D2:** only reachable through the safe API (tests, future code, a C-API client). Not
  reachable through today's production paths.

## 2. Upstream comparison

- timer-ev.cc:159-162: plain `bool`, `std::chrono::milliseconds` and `std::function` members. stop (44-54), start
  (56-71), the setters and applyChanges (73-139) touch them on the caller thread. handleTimer (146-152) touches them on
  the loop thread. libevent's lock (`evthread_set_lock_callbacks`, session-thread.cc:119-124) covers only
  `event_add`/`event_del` inside them, not the members. libevent runs the callback with the base lock released.
- The same off-loop starts: the tr_session constructor runs on the tr_sessionInit caller thread (session.cc:607). It
  makes the timers (2287-2289) and starts them (2291-2293). ip-cache.cc:152-153, announcer.cc:126-129 and
  peer-mgr.cc:1190-1192 also run in that constructor. webseed.cc:177-184 runs via tr_torrentNew (torrent.cc:1067) ->
  init (900) -> session.cc:2320 `tr_peerMgrAddTorrent`. The loop already runs.
- So upstream has the same C++ data race: `is_running_` written at timer-ev.cc:70 on the caller thread and at :148 on
  the loop thread, with no happens-before in the webseed case. It is formally UB ([intro.races]) and benign in
  practice there for the same timing reason. Upstream's applyChanges also calls `event_assign` (131) on an event that
  may be pending on another thread, which libevent forbids. Upstream reaches that only by an off-loop
  `set_interval`/`set_repeating` on an armed timer, which no upstream production path does. D2 is in upstream too
  (70 after 68).
- **UPSTREAM_BUGS row: yes.** Proposed `UB-timer_ev-001` (sec. 5), kind race, status "fixed in port (BUG-98)", as
  UB-peer_mgr-001.

## 3. Decision: (B) the timer's own state is safe to share, plus two ordering fixes; no marshalling

### 3.1 The form

1. Field types (struct at 391-404, with the `//|` member lines 377-383 kept):
   - `interval_: AtomicI64` (milliseconds count);
   - `is_repeating_: AtomicBool`, `is_running_: AtomicBool`;
   - `callback_: Mutex<Option<Box<dyn FnMut() + Send>>>` (the `+ Send` comes from BUG-95);
   - `running_alive_: AtomicPtr<Cell<bool>>`.
   `self_`, `base_`, `bridge_` and `id_` are written only in `new_raw` (before the pointer is shared) and stay plain.
   All atomics use `SeqCst`. No data is published through them; the orders that matter come from the loop `state`
   lock (arm/disarm) and the callback mutex. SeqCst keeps the review simple, and the cost is nil at timer rates.
2. Every inherent EvTimer method takes `&self`: stop 162, start 185, set_callback 223, interval 232, set_interval 241,
   is_repeating 263, set_repeating 272, applyChanges 299, isRunning 371. Each body line keeps its `//|` line. Only the
   access changes, for example `if self.is_running_.load(SeqCst)`. `EvTimerHandle::with` (435-438) passes `&EvTimer`
   (`&*self.root`). The `Timer` trait (timer.rs, timer.h 1:1) keeps `&mut self`, so callers do not change.
3. handleTimer (339-366) stays an `unsafe fn` on the raw pointer (DEV timer_ev.002/006 unchanged in substance). Every
   access is statement-scoped, and no reference to the timer is held across `callback()`:
   - 341: `(*this).is_running_.store((*this).is_repeating_.load())`;
   - 343: `running_alive_.load().is_null()`;
   - 348/351: one lock, `is_some` and `take`, unlock;
   - 355: store `&alive`;
   - 358: store null;
   - 360-361: one lock, put back if `None`, unlock.
   The old Box is dropped after the guard is released. If a new callback was set meanwhile, the old one is dropped
   outside the lock as now.
4. `set_callback` (225): `let old = replace(&mut *lock, Some(cb)); drop(guard); drop(old);`. The old closure is
   dropped outside the mutex, because its drop may drop timers or take the session lock.
5. **D2 fix:** start sets `is_running_` to true after the no-bridge early return (207-210) and before `bridge.arm`
   (212), not after it. The `//|` lines keep upstream's order (214-216 stays under `evtimer_add`'s block, as a
   comment). The Rust store moves above `bridge.arm`, with the tag `[deviation: timer_ev.011]`. A fire between the
   arm and the end of start now stores `false` last, which is correct. The freed-core case of DEV timer_ev.009 is
   unchanged: the store still happens, and the arm is a no-op.
6. **D3 fix:** `EvTimerHandle::drop` (428-433) first disarms through a shared access,
   `let t = &*self.root; if let Some(b) = &t.bridge_ { b.disarm(t.id_) }`. That waits for a run of the callback on
   another thread, or does not wait from inside the callback (BUG-83). Only then does it call `Box::from_raw`.
   `EvTimer::drop`'s own disarm (408-410) stays (a second `free_event` of a gone id is a no-op that does not wait),
   and the running_alive_ step (412-416) loads the AtomicPtr.

### 3.2 Why B (and not A or C)

- **Soundness.** A data race is reachable from safe code today: `EvTimerMaker::new(base).create()`, start or stop or
  set_callback on any thread while the base's loop runs elsewhere (all safe fns; BUG-95 makes the closure Send, not
  the timer state). Only B makes the type itself sound. A (marshalling) makes the production call sites correct but
  leaves the safe API racy, so it would need a `# Safety` contract on safe functions, which is the BUG-95 rejected
  option A again.
- **Order of effects.** B keeps every operation synchronous, as upstream. A would make an off-loop start run later.
  These callers and tests rely on synchronous effects:
  - `stop` must have taken effect when it returns: BUG-83's drop-waits-for-a-running-callback guarantee,
    ip_cache try_shutdown then drop (BUG-95 sec. 3.1);
  - timer_test BUG16a_failedEventAddKeepsTimerStopped reads `isRunning()` right after `start`;
  - rw31f T6/T11 (rw31f_thread_cases.rs:224-256, 368+) measure the fire from an off-loop `start`, and the golden
    "timer started from another thread wakes a sleeping loop" would no longer test anything;
  - the daemon status timer starts before its loop runs, where there is nothing to marshal to.
  A would also re-order upstream's constructors (rejected for BUG-95 as option D).
- **1:1 shape (D-695, D-19050).** B keeps every upstream function and line order except one moved store (D2), which
  has a DEV row. The `//|` lines stay. A adds hops that upstream does not have, at 5 call-site groups in 4 files.
- **Deadlock.** B adds one lock, the callback mutex, as a leaf. It is never held across `callback()`, a closure drop,
  `arm`/`disarm`, or another lock. LoopCore's `state` is never held while handleTimer runs (`call`, ev_loop.rs:529).
  So no cycle is possible. Re-entrancy inside the callback (stop, start, set_interval, set_callback on its own timer;
  the session's on_now_timer at 4640 does `set_interval`) takes the mutex only for statement-scoped steps, which are
  free at that point. Drop of the timer by its own callback: the D3 pre-disarm does not wait on the loop thread
  (ev_loop.rs:379-383 compares thread ids), and handleTimer reads `alive` before touching `this` again, as now.
  One existing risk is not changed: `stop()` or drop off-loop while holding a lock that the running callback wants (the
  session lock) waits forever. That is libevent's EVENT_DEL_AUTOBLOCK, and upstream has it too; no production site
  does an off-loop stop (sec. 1).
- **C (a mix).** It is not needed: B covers every caller, and no production site needs a hop. Marshalling the 5
  constructor groups as well would only re-order upstream.
- **Rejected inside B:** one Mutex over all the state, held across `arm`/`disarm`. A disarm waits for the running
  handleTimer, and handleTimer would need that mutex for 341/361, so this deadlocks. Atomics plus a callback-only
  mutex avoid it.

### 3.3 Interaction with BUG-95 (same API, same file)

- Both edit timer_ev.rs: 212 (the arm call, narrowed by BUG-95 sec. 3 item 4), 223, 397 and 447 (BUG-95: `+ Send`).
  BUG-98 edits 161-375, 391-418, 428-438. These overlap at 212, 223 and 397.
- Order: **BUG-95 first, then BUG-98**, as two commits by one coder in one worktree (no two agents on timer_ev.rs).
  BUG-98's `Mutex<Option<Box<dyn FnMut() + Send>>>` is the type that BUG-95 leaves behind. BUG-95's `Bridge::arm(&self,
  timer: &EvTimer, ..)` already reads through `&EvTimer`, which fits BUG-98's `&self` methods.
- One note or two: **two**. They have different defects, tests and reviews, and BUG-95's note has its own grant (Q1)
  and locked-test churn, while BUG-98 has none. The two link to each other: BUG-95 sec. 7 F-1 points here, and this
  note replaces F-1's "candidate fix". One opus review may cover both timer_ev.rs commits together.

## 4. Tests first (new file `src/tests/bug98_regress.rs`; plus one appended line in src/tests/mod.rs)

The loop is the real one, with no unsafe: `<dyn tr_session_thread>::create()` runs a loop on its own thread L, as
rw31f_thread_cases.rs:35-37 does. The test thread M owns the timers made with `EvTimerMaker::new(st.event_base())`.
Callbacks capture only `Arc<Atomic*>`/`Arc<(Mutex, Condvar)>` (Send), so no `unsafe` is needed in the file.
Iterations: native 2000, `cfg(miri)` 20 (Miri is slow, and its detector does not need many rounds).

- **R98a (D1, flags):** start_repeating(1 ms). Then M loops: `set_interval(1 ms <-> 2 ms)` (applyChanges reads
  `is_running_`, stops, starts), `stop()`, `start()`. Assert that fires > 0 and that the timer still fires after the
  loop. Base under Miri: "Data race detected between non-atomic write ... (timer_ev.rs:341) and non-atomic read
  (165/188/303)", or a retag error on `with`'s `&mut` (437).
- **R98b (D1, callback):** a 1 ms repeating timer. M calls `set_callback` 2000 times with closures that each own a
  `DropCounter` (Arc<AtomicUsize>). After the drop of the timer, assert drops == closures made (no double drop, no
  leak). Base: Miri reports the race on `callback_` (225 vs 351/361). ASan may report a double free or heap use after
  free on the rare torn interleaving.
- **R98c (D2, deterministic):** a `#[cfg(test)]` hook in `EvTimer::start` right after `bridge.arm` (a static
  `Mutex<Option<(Sender<()>, IoGate-like gate)>>`, the pattern of `Bridge::set_io_hold_for_test`, timer_ev.rs:568). M
  calls `start_single_shot(0)` with the hook set. The hook signals and blocks M until L has fired (the callback opens
  the gate). Then M checks: `start_single_shot(0)` again must fire a second time within 2 s. Base + hook: the second
  start is a no-op, so the test fails natively and under any tool. After: passes. The hook lands in its own first
  commit with the test (no behaviour change), so "fails before" is a plain native run.
- **R98d (D3):** the callback signals M and then blocks on a gate. M drops the timer, which waits in disarm. A
  helper thread opens the gate after 50 ms. Assert that the drop returns after the gate opened and the closure is
  dropped once. Base under Miri: a Stacked Borrows error, or a race between `Box::from_raw`'s `&mut` retag and the
  loop thread's writes at 358/361. After: clean.
- Tools:
  - **Miri** (`MIRI_ONLY=bug98 scripts/miri.sh tests::bug98_regress`, and again with `MIRI_TREE=1`) catches R98a, b
    and d on the base. Its vector-clock detector flags any two conflicting non-atomic accesses with no happens-before
    that occur in the run, whether or not they overlap in time. Feasibility: C104 ran a session-thread test (spawn,
    Rust loop, mio epoll and eventfd) under this miri.sh with no unsupported operation (S4c-record 104-M1, "1 passed").
    miri.sh appends to ci-logs/miri-p4.log, which is restored after the run (C104 note).
  - **ASan** (`scripts/asan.sh test tests::bug98_regress`; the group is found automatically, asan.sh:157-161)
    catches only R98b's double free, and only probabilistically. The flag races (R98a) and the retag (R98d) touch no
    invalid memory, so ASan cannot see them.
  - **TSan:** not in the toolset (no `sanitizer=thread` in scripts/). It would need `-Zbuild-std`.
  - **R98c** needs no tool.
- **Host safety (D-19004):** on the base, R98b can abort with a malloc double-free error. The "before" runs of R98a/b/d
  are only Miri and ASan, both in the Linux container. Natively on the macOS host only R98c runs before the fix.
  After the fix all four run anywhere.
- To run after the fix: bug98_regress (native, ASan group, Miri SB and TB); timer_test, bug83_regress,
  port02c_timer_regress, rw31f_thread_cases, rw31f_loop_cases, rw31f_ev_loop_unit (timer cases), ip_cache_test,
  bug95_regress; ASan groups timer_test, bug83_regress, bug98_regress.

## 5. Edit list (base 15212a09), unsafe delta, records

Production, timer_ev.rs only:
- 4-6: `use std::sync::atomic::{AtomicBool, AtomicI64, AtomicPtr, Ordering::SeqCst}` (Mutex is already imported at 498).
- 129-139 (`new_raw` initialisers).
- 161-180 stop; 184-218 start (D2 move: store above 212; 215's X3 comment reworded "has set"; the R98c test hook
  after 212 under `#[cfg(test)]`); 222-227 set_callback; 231-236, 240-258, 262-267, 271-286, 298-327, 370-375 (loads
  and stores).
- 337-366 handleTimer (sec. 3.1 item 3).
- 391-404 field types (+ DEV tags); 405-418 Drop (AtomicPtr load); 428-433 EvTimerHandle::drop (D3 pre-disarm);
  434-438 `with` -> `&EvTimer`.
- ev_loop.rs:1065-1066: comment only ("sets `is_running_` before the arm").

Tests: new src/tests/bug98_regress.rs, and the line `pub mod bug98_regress;` appended to src/tests/mod.rs. No locked
test line changes: timer_test.rs:689-695 calls `(*timer).set_callback/start/isRunning` through the raw pointer, and
auto-ref works with `&self`.

Unsafe (scripts/count-unsafe.sh; timer_ev.rs base 6):
- production delta **0**:
  - `with` keeps its block (`&*` instead of `&mut *`);
  - the pre-disarm folds into the existing `Box::from_raw` block of EvTimerHandle::drop, whose SAFETY text gains
    "disarm first: after it no other thread touches the timer";
  - handleTimer, Drop, new_raw and the arm closure keep their blocks;
- tests **0**.
Each touched SAFETY line names the new fact: handleTimer's says "the loop thread forms no reference across the
callback; the fields it shares with the owner thread are atomics or behind callback_'s mutex".

Records (written by the paperwork worker on the unit branch):
- **DEV timer_ev.010** | timer_ev.rs | 391-404 | p6-fix | libtransmission/timer-ev.cc:44-152, :159-162 | BUG-98:
  EvTimer's members are shared with the loop thread. `interval_`, `is_repeating_` and `is_running_` are atomics,
  `callback_` is behind a Mutex (still taken out for the call, DEV timer_ev.006), and `running_alive_` is an
  AtomicPtr. The inherent methods take `&self`, and EvTimerHandle forms only `&EvTimer`. Upstream has plain members
  (UB-timer_ev-001). Behaviour is unchanged.
- **DEV timer_ev.011** | timer_ev.rs | (start, the moved store) | p6-fix | libtransmission/timer-ev.cc:68-70 |
  BUG-98: start sets `is_running_` before arming (upstream after `evtimer_add`), so a fire on the loop thread between
  the arm and the store cannot leave a fired single shot marked running, with every later start a no-op.
- **DEV timer_ev.012** | timer_ev.rs | 428-433 | p6-fix | libtransmission/timer-ev.cc:42 | BUG-98: the owner handle
  disarms (and waits for a run of the callback on another thread) before it rebuilds the Box, so no `&mut EvTimer`
  exists while the loop thread still touches the timer.
- CORRECTION timer_ev.006: `callback_` is behind a Mutex. The take-for-the-call and put-back are each one locked
  step, with no lock held across the callback.
- **UPSTREAM_BUGS UB-timer_ev-001:**
  - upstream: libtransmission/timer-ev.cc:70, :148;
  - rust: timer_ev.rs (anchor `// [upstream-bug: UB-timer_ev-001]` at handleTimer);
  - kind: race;
  - what: EvTimer's plain members are written by start/stop/the setters on the caller thread and by handleTimer on the
    loop thread. Timers are started off the session thread by the tr_session constructor (session.cc:2291-2293 on the
    tr_sessionInit thread, :607), ip-cache.cc:153, announcer.cc:129, peer-mgr.cc:1190-1192, and webseed.cc:184 via
    tr_torrentNew;
  - why-bug: a data race, because libevent's lock covers only the event, not the members. A start racing a fire also
    loses the wake-up (is_running_ stored after evtimer_add);
  - translated-as: not faithful (DEV timer_ev.010/011);
  - status: fixed in port (BUG-98).

## 6. Risks

- **R1.** R98a/b/d prove "fails before" only under Miri. If Miri cannot run the session-thread loop in this test
  (C104 ran a simpler one), the fallback is a small model test in the same file: an `EvTimer` with a null base
  (`new_raw(null)`, as timer_test.rs:689) whose handleTimer M2 calls directly through the root pointer while M calls
  the setters. This needs `pub(crate)` on handleTimer for tests (+1 test unsafe).
- **R2.** SeqCst atomics and a lock per fire cost about two uncontended atomic operations per callback. Negligible.
- **R3.** BUG-95 must land first. If BUG-95 is refused (its Q1 grant), BUG-98 still builds with
  `Mutex<Option<Box<dyn FnMut()>>>`, but the closure's transfer to the loop thread stays unsound. The flag/callback
  race is fixed either way.
- **R4.** The R98c test hook is test-only code in a production file. That is the existing precedent (io_pause,
  io_hold), but it is still a new `#[cfg(test)]` item.
- **R5.** The behaviour of an off-loop `set_interval`/`set_repeating` on an armed single shot that fires at the same
  moment is unchanged: possibly one extra fire, as with upstream's libevent. No production path does this (sec. 1).

## 7. Questions for the OWNER

- **Q1.** Accept form B with the D2 store move (DEV timer_ev.011, one Rust line moved above upstream's line order) and
  the D3 pre-disarm (DEV timer_ev.012)?
- **Q2.** Order and staffing: BUG-95 then BUG-98, one coder, two commits (plus R98c's hook-and-test commit first), one
  opus review covering both timer_ev.rs commits?
- **Q3.** Accept the `#[cfg(test)]` start hook for the deterministic R98c, or rely on Miri-only evidence for D2?
- **Q4.** UPSTREAM_BUGS UB-timer_ev-001: one row for both the race and the lost wake-up (proposed), or two?
