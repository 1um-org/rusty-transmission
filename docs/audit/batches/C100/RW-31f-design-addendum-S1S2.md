# RW-31f design addendum for S1/S2: answer to the S1 code review (C100, worker 100-D5 opus; design only, no code)

Answers `docs/audit/batches/C100/reviews/code-review-S1.md` (worker 100-RV4, FIX: K1 blocker, K2-K5 major, K6-K11
minor, K12 nit) at design level, so that one fixer can write the S1 part 1 fixes, S1 part 2 and S2 with no further
design work. It amends design r4 (`RW-31f-design.md`, accepted D-10605) only where named (sec. 9); everything else in
r4 stands. Inputs: r4, D-10600..D-10606, S1 part 1 code `git show C100-S1:crates/libtransmission/src/ev_loop.rs`
(f4ef70f1; "ev_loop.rs:N" below = that file), `git show C100-S1:crates/libtransmission/src/tests/rw31f_ev_loop_unit.rs`
("unit:N"), the bridge `crates/libtransmission/src/timer_ev.rs` 476-1105 (port 94df0eef = this branch; "timer_ev.rs:N"),
the S0 goldens `git show C100-S0:docs/audit/batches/C100/S0-goldens.md` and `.../tests/rw31f_golden.rs` (d20943fa),
libevent 2.1.12 `upstream/third-party/libevent/event.c` ("event.c:N"), `evmap.c`, `include/event2/event.h`.

## 0. Decisions

| finding | decision | sec. | stage |
|---|---|---|---|
| K4 | `ev_loop.rs` owns the one lock, the one deadline heap, the one running slot, the Poll and the Waker of a native base (`LoopCore`, review option (b)). The bridge in timer_ev.rs becomes a forwarding shell: S1 part 2 adds a native branch at the top of each bridge method, the libevent path stays byte-identical; S2 deletes the libevent path. Q6 holds | 1 | S1 p1 (core), S1 p2 (branches), S2 (deletion) |
| K1 | `event_base_free` stays safe and waits, with no lock held, while any callback of the base runs on another thread; `Activation::Once` gets the running marker | 2 | S1 p1 |
| K2 | removal wake (event.c:2870-2878) for fd-part and io-watch removal; `free` wakes a polling loop; top of pass returns -1 on a freed base | 3 | S1 p1 |
| K3 | the G9 guard, in its native form: `for_base` routes a native key to its live loop and panics on a dead one; the libevent branch is never reached with a native key. `EvLoop::base()` stays `pub` | 4 | S1 p2 (land part 1 only together with part 2) |
| K5 | adapter-only: the native adapter re-exports evcompat with no `extern "C"` block; at S2 the S0 adapter's import line and its `extern "C"` block change together (listed test lines) | 5 | S1 p2, S2 |
| K6 | fix: snapshot boundary by activation sequence | 6 | S1 p1 |
| K7 | fix: unwind guard re-queues the collected entries and re-arms the batch's remaining fds | 6 | S1 p1 |
| K8 | fix: `run_loop` becomes `unsafe fn` (+1); doc texts corrected | 6 | S1 p1 |
| K9 | (a) fix (fd -1); (b) accept for the subset, DEV ev_loop row; `EvLoop::new` Err rule written by S2 | 6 | S1 p1, S2 |
| K10 | fix in the S1 record (diffs, re-runs, queued-variant mutation); 2.3 mutations on native L6 (S1 p2) and T6/T9/T11 (S2) | 6, 7 | S1 p1/p2, S2 |
| K11 | accept with record; test helpers cut the count; tests move under rw31f_golden.rs by `#[path]` once S0 is on the branch | 6 | S1 p2 |
| K12 | fix: "null, or aligned and valid for reads of one `timeval`" | 6 | S1 p1 |

Order: S1 part 1 fixes (K1, K2, K6-K12 and the `LoopCore` additions of sec. 1.3-1.4), then S1 part 2 on top of S0
(rebase onto C100-S0 d20943fa), one S1 code review over both parts (as K4 asks), then S2. Part 1 does not land on
`port` without part 2 (K3).

## 1. K4: one loop object per base

### 1.1 Decision and why
End state after S2, per native base: ONE `state: Mutex<CoreState>` (ev_loop.rs:246), ONE deadline heap
`CoreState.heap` with ONE arming sequence `CoreState.seq` (ev_loop.rs:186-188), ONE running slot `CoreState.running`
(ev_loop.rs:191) with its Condvar `LoopCore.idle` (247), ONE Poll and ONE Waker (ev_loop.rs:244-245), all owned by
`LoopCore` in ev_loop.rs. EvTimer, FdWatch, IoWatch and the evcompat events are entries of that one `CoreState.events`
map; their callbacks run as turns of the one loop (`take_turn`/`call`, ev_loop.rs:403-436).

Why (b) and not (a) (`LoopSched`, the fd table and the turn rules moved into `BridgeState`):
- (b) is already written: ev_loop.rs:162-842 has the per-fd table, the fan-out, `fire`, the turn rules and the wake
  protocol, reviewed as a faithful transcription of r4 ("Checked and found right"). (a) would move about 600 lines of
  that code into timer_ev.rs and re-review them there; (b) adds a bridge-facing API of about 120 lines (sec. 1.4).
- (b) leaves the live libevent bridge path byte-identical through S1: native bases use `LoopCore`, libevent bases the
  old bridge, so every existing bridge test passes on S1 by construction, and S2 is the deletion of one branch per
  method (sec. 1.6). Under r4 and (a), S1 had to rework the live libevent bridge (per-fd registration, drop after
  unlock: r4 4 S1 "Not additions only ... Risk: medium").
- (b) keeps timer_ev.rs closer to its upstream mirror: its Rust-only section shrinks instead of growing.
Cost of (b): r4's structure statements in 2.1-2.4 change (sec. 9), and the libevent bridge keeps one epoll
registration per source until S2 deletes it. That costs nothing: on libevent bases a FdWatch and an `event_new`
event on one fd sit in two different epolls (the bridge's and libevent's), which is why F1a-F1h pass on libevent
today (S0 record); the one-registration-per-fd rule is needed only where both live in one epoll, i.e. in `LoopCore`.

### 1.2 Who owns what after S2
| item | owner after S2 | today (bridge) |
|---|---|---|
| lock, Condvar | `LoopCore.state`, `.idle` | `Bridge.state`, `.idle` (timer_ev.rs:602-603) |
| heap, arming sequence, `armed` | `CoreState.heap/seq/armed` | `BridgeState.heap/seq/armed` (569-574) |
| running slot | `CoreState.running: Option<(Running, ThreadId)>`, `Running { Event(u64), Once }` | `Running { Timer, Source }` (563-567) |
| Poll, Events, Waker | `LoopCore.poll/waker` (taken out by `run_loop`) | `Bridge.poll` + libevent `poll_ev` (599-600) |
| per-fd registration | `CoreState.fds/fd_by_token`, `sync_fd` | one registration per source (780, 861-871) |
| ids | `CoreState.next_id`, one counter for evcompat events, EvTimer ids and watch entries | `Bridge.next_id` (604) + source tokens `st.seq` |
| registry of bases | `LOOPS` (ev_loop.rs:65) | `BRIDGES` (615) |
| `EvTimer::handleTimer` call and its SAFETY | timer_ev.rs, inside the timer entry's closure (sec. 1.4) | timer_ev.rs:758-759 in `fire` |

### 1.3 Entry kinds in `LoopCore` (S1 part 1 adds `kind` and the Io rules)
`EvEvent` (ev_loop.rs:131-145) gets `kind: Kind { Ev, Io }`. FdWatch and EvTimer need no kind of their own:
- **Ev** (evcompat `event_new`/once/loopexit-tv, `ActiveEvent`, FdWatch, EvTimer): the rules as written (lazy one-shot
  deletion at the event's own turn, event.c:1647-1651; `add` is a no-op on an inserted or active event,
  event.c:2647-2648; a timeout-active re-arm unqueues, 2692-2704).
  - FdWatch = an Ev entry `what = READ|PERSIST`, inserted at creation (ADD); its callback `Box<dyn FnMut(i32) + Send>`
    is wrapped `move |fd, _res| cb(fd)`. Today's re-register after each callback (timer_ev.rs:959-963) is step 4 (level
    re-arm, ev_loop.rs:639-652): the same MOD for one source per fd. An ADD error returns `Err` (as timer_ev.rs:780-783).
  - EvTimer = an Ev entry with no fd part (`fd -1, what 0`), created by `arm` when absent and freed by `disarm`
    (sec. 1.4), armed with an explicit `repeat` (EvTimer's first delay and interval are given separately,
    timer_ev.rs:211-212). `fire` (ev_loop.rs:658-701) already has the bridge's rules (deadline then arming order, 1 ms
    `due_by`, `seq <= batch_end`, `deadline + every`, marker in the taking section).
- **Io** (one IoWatch direction; DEV timer_ev.007, design r4 2.4 step 2): an IoWatch is TWO Io entries on one fd, a
  non-persistent READ entry (`on_read`) and a non-persistent WRITE entry (`on_write`), which is libevent's own model of
  tr_peerIo (two events on one fd, peer-io.cc:204-205). Rules that differ from Ev, each reproducing today's bridge:
  1. eager disarm: in fan-out step 1, after collecting, every collected Io entry of the fd gets `inserted = false`,
     then ONE `sync_fd(fd, force)` for the fd, before any callback (timer_ev.rs:930-940);
  2. arm while active: `set_io_armed(id, true)` inserts the fd part even when the entry is active (today's
     `set_armed(on)` ignores `active`, timer_ev.rs:846-851; an active direction re-armed by its sibling runs at its turn
     and stays armed); a no-op only when already inserted (keeps its arm sequence, 847-851);
  3. `set_io_armed(id, false)` = delete the fd part and clear `active`, never waits (timer_ev.rs:837-838, 852-855);
  4. force: every `sync_fd` of an fd that holds an Io entry is made with `force = true` (today's `sync_io` re-registers
     whenever registered and something stays armed, timer_ev.rs:866), so the epoll call sequence of one IoWatch per fd
     is today's: ADD at the first arm, MOD at every `set_armed` and every fan-out that leaves a direction armed, DEL when
     nothing is armed;
  5. keep-alive: `CoreState.io_watches: usize` counts live IoWatches (increment in `add_io_watch`, decrement in its
     removal); `have_events` (ev_loop.rs:225-227) becomes `!armed.is_empty() || !fds.is_empty() || io_watches > 0`
     (an IoWatch with nothing armed keeps `loop(0)` alive, timer_ev.rs:822-830, r4 G9);
  6. test hooks `io_pause`/`io_hold` (timer_ev.rs:605-610, 876-888, 984-999) move to `#[cfg(test)]` fields of
     `LoopCore` and run in `call` for an Io turn, after the marker is set and `state` released (the same point as
     `run_io` today).
- Heap compaction on removal: `delete`/`free_event` call the heap `compact` when they removed an `armed` entry, as
  `Bridge::disarm` does (timer_ev.rs:694-697); today `LoopCore` compacts only in `arm_at` (ev_loop.rs:217-222). Without
  it the unmodified `timer_test.rs:1050-1055` (`queued_for_test() <= 3` after 50 start/stop) fails at S2.

### 1.4 Bridge-facing API of `LoopCore` (S1 part 1; `pub(crate)`, safe, no new `unsafe`)
| fn | meaning | replaces (timer_ev.rs) |
|---|---|---|
| `loop_of(key) -> Option<Arc<LoopCore>>` (exists, made `pub(crate)`) | native key lookup | `lookup` 670-672 |
| `reserve_id() -> u64` | an id from `next_id`, no entry | `next_id` 673-675 |
| `arm_timer(id, delay, repeat, make: impl FnOnce() -> EvFn)` | creates entry `id` (fd -1, Ev) with `make()` when absent, then arms it at `now + delay` with `repeat`; invariant W producer step | `arm` 686-690 |
| `disarm_timer(id)` | `free_event(id)`: delete, compact, wait for `Running::Event(id)` on another thread, drop the closure after unlock | `disarm` 692-700 |
| `watch_fd(fd, cb) -> io::Result<u64>` | FdWatch entry, inserted | `add_source` 771-795 |
| `add_io_watch(fd, on_read, on_write) -> (u64, u64)` | two Io entries, nothing armed, `io_watches += 1` | `add_io` 823-836 |
| `set_io_armed(id, on)` | Io rules 2-4 | `set_armed` 839-857 |
| `remove_watch(ids: &[u64], io: bool)` | `free_event` of each (each waits for its own running turn), `io_watches -= 1` when `io`, removal wake (sec. 3) | `remove_source`/`remove_io` 797-818, 873-875 |
| test: `heap_len()`, `io_registered(read_id, write_id) -> Option<(bool, bool)>`, `set_io_pause/hold`, `epoll_log()` | `queued_for_test`, `registered_for_test` (G11: entry's registered interest AND the watch's inserted directions), the RW-31c hooks, the epoll call log of sec. 7.2 | 1006-1008, 1093-1099, 879-888 |

The EvTimer callback closure is written in timer_ev.rs (bridge section) and handed to `arm_timer` as `make`:
`move |_fd, _res| unsafe { EvTimer::handleTimer(timer as *mut EvTimer) }` with today's SAFETY text of timer_ev.rs:758,
reworded to the guarantee it now relies on: "`LoopCore` runs this closure only as a turn of the timer entry `id`;
`EvTimer` Drop calls `disarm_timer(id)`, which removes the entry and waits while another thread runs the turn
(ev_loop `free_event`), so `timer` is live for the whole call". This is the r4 2.5 pattern of `event_new` (the closure
body is the only caller; the guarantee is the crate's own `LoopCore` code, not an obligation on any caller, D-685).
The closure captures `timer as usize` only, so it is `Send`; the `!Send` user callback inside the EvTimer is RES-1 /
BUG-95 (D-10604), unchanged.

### 1.5 S1 part 2 in timer_ev.rs 476-1105 (granted range; the libevent path unchanged)
- `Bridge` gains `native: Option<Arc<LoopCore>>`; `poll` becomes `Mutex<Option<(Poll, Events)>>` (r4 already had this;
  `None` for a native bridge; `dispatch_ready` 898-899 returns on `None`); a native bridge's `registry` is a
  `try_clone` of the core's registry and is never used; `poll_ev`/`timer_ev` stay null (Drop/`free_events` are no-ops
  on null, 1016-1020). No extra epoll fd per native base.
- `for_base` (635-668): first the registry lookup (638-640, unchanged), then `if key & KEY_BASE != 0 { match
  ev_loop::loop_of(key) { Some(core) => register and return Bridge::new_native(core), None => panic!(..) } }`, then
  the libevent branch unchanged (sec. 4).
- One native branch at the top of each of `next_id`, `arm`, `disarm`, `add_source`, `remove_source`, `add_io`,
  `set_armed`, `remove_io`, `queued_for_test`, `set_io_pause_for_test`, `set_io_hold_for_test`, and of
  `IoWatch::registered_for_test`: `if let Some(core) = &self.native { return core.<api>(..) }` (sec. 1.4). IoWatch keeps
  `token` (= the read entry id on a native bridge) and gains `token_w: usize` (write entry id; 0 on libevent);
  `set_armed(dir, on)` picks the id by `dir`.
- Not changed in S1: `fire`, `dispatch_ready` (apart from the `Option`), `run_io`, `sync_io`, `ev_ctl`,
  `rearm_timer_event`, `remove_source`'s drop-under-`state` (F5 holds in `LoopCore`), DEV timer_ev rows.

### 1.6 S2: the switch-over in timer_ev.rs (deletion, no new logic)
Deleted: `ev_ctl` (499-518), `SourceCb`/`SourceKind`/`IoSource`/`BridgeSource`/`io_interest`/`Armed`/`Running`/
`BridgeState` (520-595), the libevent fields of `Bridge` (`key`, `registry`, `poll`, `poll_ev`, `timer_ev`, `state`,
`idle`, `next_id`, the two hook fields), `BRIDGES`, `INITIAL_NEVENT`/`MAX_NEVENT`, `timeval_of`, `RunGuard`, the
libevent branch of `for_base` and `lookup`, `wait_not_running`, `rearm_timer_event`, `fire`, `on_timeout`, the
libevent bodies of the methods of 1.5, `sync_io`, `on_poll`, `dispatch_ready`, `run_io`, `free_events`, `Drop for
Bridge`. `Bridge` becomes `pub(crate) struct Bridge { core: Arc<LoopCore> }`; `for_base` = `find` or panic (r4 1.1,
only caller timer_test.rs:1050); `Bridge::find(key) -> Option<Arc<Bridge>>` = `loop_of(key)` wrapped; `release_base`
goes with the utils_ev deleter change (utils_ev.rs:182, granted 175-219). Kept: the forwarding methods, FdWatch,
IoWatch, the EvTimer closure. Lines outside 97, 127, 476-1105 unchanged: `new_raw` 128 (`next_id`), `stop` 174, `start`
212, field 401, Drop 408 keep calling the same `Bridge` methods.

### 1.7 Q6
D-10600 Q6: "the new loop and evcompat go into a new module ev_loop.rs; nothing existing is moved; timer_ev.rs and
utils_ev.rs keep mirroring upstream". (b) honours it: ev_loop.rs's code is the new loop written in S1 (no existing
line is moved into it); the bridge's existing libevent-driven machinery is deleted in S2, not moved (r4 already deletes
`ev_ctl`, `on_poll`, `on_timeout`, `free_events` there); timer_ev.rs changes only at 97, 127 and inside its Rust-only
section 476-1105, and its 1:1 timer-ev.cc part is untouched. No OWNER question on Q6. The addendum does change the
structure of accepted design r4 (sec. 9), so its acceptance is a ruling like D-10605 (COORD, or OWNER if the COORD so
decides). The DEV rows that cite bridge lines (timer_ev.004, .005, .007, .008) get their file/line column moved to
ev_loop.rs in S5.

## 2. K1: `event_base_free` vs a callback running on another thread

libevent: `event_base_free_` takes no lock (event.c:842-843 "XXXX grab the lock?"); it calls `event_del` on every
inserted fd event (`evmap_delete_all_`, event.c:872; evmap.c:666-672) and every timer (event.c:874-877), and
`event_del` is AUTOBLOCK (event.c:2786-2790), which waits on `current_event_cond` while another thread runs THAT
event's callback (event.c:2887-2894; broadcast at 1727-1733). It does not wait for a callback whose event is no
longer inserted: a one-shot is `event_del_nolock_`'d before its call (event.c:1648-1651) and a once event before
`event_once_cb` runs (2028-2037); the once storage is freed at 918-922. So in C, freeing a base while its loop runs on
another thread is the caller's obligation (an `unsafe` C call).

Here `event_base_free` is safe (keys only, r4 2.5), so it must discharge that itself (D-19045 soundness first; D-685
no obligation in a safe fn). Sound form chosen: wait with no lock held. Rejected: `unsafe fn event_base_free` with the
contract "no callback of this base runs on another thread": it adds a declaration and keeps the daemon, utils_ev and
difftest free blocks that S2/S4a remove (+4 against the plan), and the contract is not checkable by those callers any
better than by the loop.

Rule (ev_loop.rs `free`, 826-842, and `run_active`, 561-603):
1. `run_active` sets `running = Some((Running::Once, me))` in the section that pops an `Activation::Once` (H6 for
   once callbacks, r4 2.2); the callback runs under the existing `RunGuard`. `Running::Once` is new; `event_del`/
   `event_free` keep waiting for `Event(id)` only.
2. `free`: in ONE section: `freed = true`; take out `events`, `fds` (deregistered as now), `armed`, `heap`, the active
   queue; `io_watches = 0`; decide the K2 wake. Release, wake if decided. Then wait on `idle` (lock released by the
   Condvar) while `running.is_some_and(|(_, t)| t != me)`. Then drop the taken-out queue and events after the last
   unlock (as today).
3. Why it is enough: after step 2's section no new turn can start: every turn is taken in a section that finds its
   entry in `events` or pops from the queue (H6), both now empty; `push_activation`/`new_event` refuse on `freed`
   (705-719, 744-753); `fire` finds no heap entry; fan-out `take_turn` finds no entry. A turn taken before that section
   has its marker set in the taking section, so the wait sees it. When `event_base_free` returns, no callback of the
   base runs or will run; `event_free(ev)` on a key of that base is then a registry miss and the caller may free `arg`.
4. Same thread (a callback freeing its own base): no wait; the loop finishes the callback on its clone and returns -1
   at the top of the next pass (sec. 3). `free` from another thread while that thread's free already removed the key:
   registry miss, returns (no double wait).
5. Doc text of `event_base_free` and `EvLoop` Drop: "waits while a callback of this base runs on another thread (as
   libevent's event_del, which event_base_free applies to every pending event, event.c:874-877, 2887-2894); it must
   not be called on a thread that holds something such a callback waits for". `event_base_once`'s contract text
   "until it ran or the base was freed" then holds as written (1118-1120): "freed" = `event_base_free` returned.
The closure drop after unlock (K1 "keep") stays.

## 3. K2: wake on removal; a freed base's loop
libevent `event_del_nolock_` (event.c:2859-2878): when an INSERTED fd/signal event is removed and the base then has no
events and no active callbacks, it notifies the loop thread (2870-2873, 2877-2878); a deleted timeout never notifies
(2843-2850: the loop wakes at the old deadline, finds nothing, and `loop(0)` returns 1 then).
Rule (invariant W gains a removal producer; r4 2.3 delta):
- In the section of `del`, `free_event`, `set_io_armed(.., false)` and `remove_watch`, after the removal: when an
  inserted fd part was removed or an IoWatch was removed, and `polling && !wake_pending && !have_events() &&
  active.is_empty()`, set `wake_pending = true`; call `wake()` after the guard is dropped (after `wait_not_running`
  returned; while the loop polls no callback runs, so the wait returns at once). Not for a timer-only removal
  (`disarm_timer`, `del` of an event with no fd part): libevent does not notify there (2843-2850), and today's bridge
  does not either (its `event_del_noblock(timer_ev)` is a timeout-only delete).
- `free` (sec. 2 step 2) wakes a polling loop: `if polling && !wake_pending { wake_pending = true; wake after unlock }`.
- `run_loop` top-of-pass section (ev_loop.rs:463-488) first checks `freed`: `retval = -1; break`. -1, not 1, because
  the loop ended neither by exit nor by emptiness but because the base is gone, which libevent reports as an error
  (-1) everywhere else (reentrant 1934-1939, dispatch error 1994-1998), and `run_loop` already returns -1 on a freed
  base at entry (ev_loop.rs:446). `got_term` is not set.
The S1 record states the removal rule as the r4 2.3 delta ("producers" now includes removal of the last fd event or
io watch, and free).

## 4. K3: native keys and `Bridge::for_base`
Chosen: the G9 guard (not hiding the key): evcompat `event_base_new` is `pub` and safe and returns native keys anyway,
so hiding `EvLoop::base()` would not close the hole. S1 part 2 `for_base` (sec. 1.5): native key with a live loop ->
native bridge (EvTimerMaker, FdWatch, IoWatch then work on native bases, needed by the native goldens L12, F1a, F1d
and `evhttp_new_succeeds`); native key with no live loop -> `panic!("Bridge::for_base: native base key {key:#x} has no
live loop")`; libevent `event_new` (timer_ev.rs:658-660) is never called with a native key. Forged non-native addresses
still reach libevent until S2 (the G1 forgeable-key point, closed by S2's `Bridge::find`). Part 1 lands on `port`
only together with part 2 (the S1 record says so).

## 5. K5: the evcompat instance of the S0 cases (adapter-only)
The cases files (rw31f_loop_cases.rs, rw31f_thread_cases.rs, rw31f_migrated.rs) stay byte-identical. They name the
subset through `super::ev` (loop cases) or `super::super::rw31f_golden::{ev, loop_cases}` (migrated).
- S1 part 2, appended to tests/rw31f_golden.rs (S0 file, granted):
  ```
  pub(crate) mod native {
      pub(crate) mod rw31f_golden {
          pub(crate) mod ev {
              use crate::timer_ev::{EvTimerMaker, FdWatch};
              pub(crate) use crate::ev_loop::evcompat::*;   // no extern "C" block: evcompat's event_pending,
                                                           // event_base_got_exit, event_base_got_break are used
              pub(crate) fn watch_read(base: *mut event_base, fd: i32, cb: Box<dyn FnMut(i32) + Send>) -> Option<FdWatch> { FdWatch::new(base, fd, cb) }
              pub(crate) fn timer_maker(base: *mut event_base) -> EvTimerMaker { EvTimerMaker::new(base) }
          }
          #[path = "<loop cases>"] pub(crate) mod loop_cases;
      }
      #[path = "<migrated>"] mod rw31f_migrated;
  }
  ```
  `super::ev` in `native::rw31f_golden::loop_cases` and `super::super::rw31f_golden` in
  `native::rw31f_migrated::regress` resolve to the native items. `#[path]` inside inline modules of a non-mod-rs file is
  relative to `tests/rw31f_golden/native/rw31f_golden/` resp. `tests/rw31f_golden/native/` (Rust Reference, "path
  attribute": inline module blocks), so the paths are `"../../../rw31f_loop_cases.rs"` and `"../../rw31f_migrated.rs"`;
  the build confirms. `EvTimerMaker::new`/`FdWatch::new` take the evcompat `event_base` type only from S2 (timer_ev.rs
  imports tr_libevent_sys until then): the two adapter fns cast `base as *mut tr_libevent_sys::event_base` (a key, never
  dereferenced on a native bridge; S2 removes the cast with the import flip).
- The thread cases T1-T9, T11 use `tr_session_thread`, which runs on libevent until S2: their native instance is the
  S2 flip itself (r4 3.5). So S1 part 2 runs 40 of the 50 S0 tests natively (L1-L13 with L5b: 14; F1a-F1h with
  F1e-W/F1e-R: 9; R1-R15: 15; link: 2) and S2 runs all 50 on the new loop.
- S2 (r4 3.6 row "rw31f_golden.rs adapter `ev`"): the S0 adapter's import line flips AND its `extern "C"` block
  (rw31f_golden.rs:14-23 at d20943fa: comment, `extern "C" {`, 3 declarations with their comments, `}`) is removed;
  both listed in the 3.6 table, reason: "evcompat exports the three names; a local item would shadow the glob import
  and call libevent". The `native` module is then removed (it duplicates the flipped instance) and recorded as such.
  Cases files unchanged in both stages.

## 6. Minors
| id | decision | what |
|---|---|---|
| K6 | fix | `LoopSched.active: VecDeque<(u64, Activation)>` with `act_seq` (incremented per push, under `state`); the post-poll section stores `snap_end = act_seq`; `run_active(Some(snap_end))` pops while the front's seq `<= snap_end`; `unqueue` needs no change. Test sec. 7.1 |
| K7 | fix | `dispatch_ready_events`: a drop guard over (the current fd's remaining `order`, the remaining ready entries of the batch); on unwind, under `state`: each remaining collected entry that still has `active` and is not queued gets `queued = true` and is pushed at the FRONT of the active queue in fan-out order (it is on libevent's active queue already); then `sync_fd(fd, true)` for the current fd and every remaining ready fd whose entry still has its token (their edges were consumed by the poll: without the MOD they are lost, the same reason as H2). The existing panic test is extended (sec. 7.1) |
| K8 | fix | `run_loop` becomes `unsafe fn` with `# Safety` = the loop-thread contract (+1); the three entries call it without a block (lib.rs:26 `allow(unsafe_op_in_unsafe_fn)`). `run_active`, `dispatch_ready_events`, `fire`, `call` stay safe module-private fns, each with the line "called only from `run_loop` (unsafe fn: loop-thread contract)"; recorded in the S1 record as the accepted form (one contract at the entry of the loop machinery, not repeated on each private step). `EvLoop::run` SAFETY: "the callbacks registered on this base run on the calling thread; only the caller can vouch that this is allowed (loop-thread contract)". `event_base_new` doc: "null when the poll cannot be created (libevent returns NULL)" |
| K9 | (a) fix, (b) accept | (a) the NULL/zero-tv pure-timeout once calls `call(-1, EV_TIMEOUT)` (event.c:2074 `evtimer_assign`, ev_fd = -1), ev_loop.rs:1144. (b) fd once with a tv stays -1 (no caller: daemon.rs:1089/1130, session_thread.rs:650 are pure timeouts, R4 NULL tv); DEV ev_loop row cites event.c:2086, 2098. `EvLoop::new` `Err`: the S2 session constructor states its rule (today `make_event_base` passes a null base on; S2 keeps the same observable outcome or panics with a message, the S2 record says which) |
| K10 | fix | S1 record: each mutation as a diff, run on the committed test file, panic line matching the file; plus the queued H6 variant's mutation (`running` set in a second section in `run_active`). The design 2.3 mutations: "wake skipped" on native L6 at S1 part 2; "`sleep_until` written outside the critical section" and "`wake_pending` never cleared" on T6/T9/T11 at S2 |
| K11 | accept, record | ev_loop.rs's alias `unsafe` (+1) goes into the D-10603 per-file table; test-local helpers `add_tv`, `once`, `loopexit_tv`, `free_base` cut the tests' count (measured in the record); after the rebase onto S0, rw31f_ev_loop_unit.rs is included by `#[path]` from rw31f_golden.rs and the tests/mod.rs line goes (r4 3.5) |
| K12 | fix | `# Safety` of `event_add`, `event_base_loopexit`, `event_base_once`: "`tv` is null, or aligned and valid for reads of one `timeval` for the duration of the call" |

## 7. Tests

### 7.1 New unit tests (tests/rw31f_ev_loop_unit.rs; each with its mutation, run alone with `--exact` and in the filter run, Linux container)
| test | pins | mutation (must fail the test) |
|---|---|---|
| `ev_loop_event_base_free_waits_for_running_event_callback` | K1: a looper runs an `event_new` callback that signals "entered", then waits on a gate nobody opens with `wait_timeout(300 ms x k)` and sets `returned`; the test thread, after "entered", calls `event_base_free` then `event_free`, then asserts `returned` | M-K1a: `free` returns without the wait |
| `ev_loop_event_base_free_waits_for_running_once_callback` | K1 for `event_base_once(.., NULL tv)` | M-K1a; M-K1b: `Activation::Once` popped without the marker (kills this test only) |
| `ev_loop_cross_thread_free_of_last_fd_event_ends_loop_0` | K2: looper `event_base_loop(base, 0)` with one persistent READ event on an idle socket; test thread `event_free`; the loop returns 1 within 1 s x k (`recv_timeout`) | M-K2a: removal wake skipped |
| `ev_loop_event_base_free_wakes_a_polling_loop` | K2: looper `event_base_loop(base, EVLOOP_NO_EXIT_ON_EMPTY)`, nothing pending; test thread `event_base_free`; the loop returns -1 within 1 s x k | M-K2b: `free` does not wake; M-K2c: top of pass ignores `freed` |
| `ev_loop_removal_of_last_io_watch_ends_loop_0` (S1 p2) | K2 for an IoWatch with nothing armed dropped from another thread | M-K2a |
| `ev_loop_for_base_on_dead_native_key_panics` (S1 p2, `#[should_panic]`, no unsafe) | K3: `EvTimerMaker::new(key_of_freed_base).create()` | M-K3: native branch removed, the key falls to the libevent branch (the test does not panic or the binary dies by SIGSEGV inside the container: both are a kill; never run on the host) |
| `ev_loop_snapshot_is_a_boundary_not_a_count` | K6: pre-poll activations C, X; C `event_del`s X and activates Y; a ready persistent READ event F; one `EVLOOP_ONCE` pass logs `C, F, Y` | count-based `pre` (today's code) |
| `ev_loop_poll_restored_after_panicking_callback` (unit:126, extended; listed as a changed line of a new test) | K7: + a sibling READ event of the panicking one on the same fd and an event on a second ready fd both run in the next `EVLOOP_ONCE` run | guard removed |
| `ev_loop_ev_timer_and_event_timer_share_one_heap` (S1 p2) | K4: an EvTimer and an evcompat timer with the same deadline on one native base fire in arming order, both orders | two heaps (EvTimer entries kept in a second heap fired after the first) |
| `ev_loop_ev_timer_start_from_another_thread_wakes` (S1 p2) | K4 / invariant W for the bridge producer: a looper sleeps on a 30 s timer; another thread starts a 20 ms EvTimer; it fires within 1 s x k | `arm_timer` skips `wake_needed` |
| `ev_loop_ev_timer_drop_from_another_thread_waits` (S1 p2) | K4 / one running slot: the EvTimer callback blocks as in the K1 test; a cross-thread drop returns only after it | `disarm_timer` without the wait |
| `ev_loop_watch_epoll_sequences_match_bridge` (S1 p2) | K4 / r4 4 S1 "epoll call sequence for one source per fd unchanged": the `epoll_log` test hook (op, fd, interest) for (i) FdWatch add, two readable passes, drop; (ii) IoWatch arm READ, fire, re-arm READ+WRITE in the callback, disarm WRITE, drop; asserted equal to the sequence today's bridge makes (timer_ev.rs:780, 962, 807; 865-867, 940), written out in the test | Io rule 4 (force) dropped |
| `ev_loop_io_watch_rearm_while_active_runs_and_stays_armed` (S1 p2) | Io rule 2 (DEV timer_ev.007): READ and WRITE fire together; the first callback re-arms the second's direction; the second runs this pass and is armed after it | the Ev `add` no-op applied to Io |
| `ev_loop_io_watch_with_nothing_armed_keeps_loop_0_alive` (S1 p2) | Io rule 5 | `io_watches` left out of `have_events` |

### 7.2 S1 part 2: the evcompat instance and the N mutations
1. Rebase C100-S1 (part 1 + fixes) onto C100-S0 d20943fa; the K11 move (unit tests by `#[path]`, mod.rs line dropped).
2. Native adapter (sec. 5) and the timer_ev.rs native branches (sec. 1.5).
3. Runs: `scripts/dev.sh cargo test -p libtransmission --lib rw31f`, 3/3 consecutive green: 50 libevent instance + 40
   native instance + the unit tests. Every existing bridge test also runs once (rw31c_*, timer_test, port02c,
   session_thread) unchanged and green (libevent path untouched).
4. N mutations of the 23 L/F goldens (S0 record "New-loop mutations"), each applied alone to ev_loop.rs, run with the
   filter `rw31f_golden::native`, recorded with its diff and the native golden(s) it fails, then reverted (`git diff
   --stat` clean). Mapping to the code: L1 478-480 `retval = 0`; L2 529 drop `empty &&`; L3 `push_front` in
   `push_activation`/`activate`; L4 `fire` before `dispatch_ready_events` (520-524); L5 `loopexit(NULL)` as an
   `EvCb::Exit` entry armed with a zero tv; L5b `break` after `got_term = true` in `run_active`; L6 `push_activation`
   never wakes; L7 once(NULL) as an `EvCb::Once` entry with a zero tv; L8 478 `== 0` -> `!= 0`; L9 `fire` skips entries
   with no fd part; L10 `del` without `wait_not_running`; L11 `active.clear()` at run entry; L12 `if due` removed and
   `due_by = now + 30 ms`; L13 `run_active(Some(..))` removed; F1a `sync_fd` with only the last-inserted entry's
   interest; F1b ascending sort at 624; F1c `remove_fd` DELs although sources remain; F1d the same for the FdWatch
   entry's removal; F1e-W step 4 MOD with READABLE only; F1e-R step 4 removed (and "WRITE only", recorded); F1f drop
   `arm_seq <= fan_seq` at 619; F1g Ev treated as Io (eager disarm and the add test on `inserted` only; r3's eager
   disarm alone recorded "not killed, by design"); F1h step 4 only when a callback of the fd ran.
   Plus the design 2.3 "wake skipped" mutation on native L6, the K10 re-runs, and the sec. 7.1 mutations.
5. T1-T9, T11 N mutations: on the S2 head (S2 worker), with "`sleep_until` written outside the critical section" and
   "`wake_pending` never cleared" on T6/T9/T11.

## 8. Unsafe per file (scripts/count-unsafe.sh; S1 part 1 measured 10 / 36, the rest estimates the records replace)
| file | base | S1 (r4) | S1 (this addendum) | S2 (r4) | S2 (this addendum) | after |
|---|---|---|---|---|---|---|
| ev_loop.rs | 0 | +9 | +11: 6 `unsafe fn` decls, 2 C-callback blocks, `EvLoop::run`, the `event_callback_fn` alias (K11), `run_loop` (K8) | 0 | 0 | 11 |
| timer_ev.rs | 9 | 0 | +1: the EvTimer closure block of the native `arm` (sec. 1.4) | -3 | -4: `ev_ctl` 509, `for_base` `event_new` 658, `free_events` 1020, `fire`'s 759 | 6 (as r4) |
| other production files | | | 0 (K1-K3 add none: waits and guards are safe code) | | as r4 | |
| tests/rw31f_ev_loop_unit.rs | 0 | about +6 | 36 measured at part 1; helpers (K11) are expected to bring it to about 15-20 with the sec. 7.1 tests (they call the helpers); measured in the record | 0 | 0 | |
| tests/rw31f_golden.rs | (S0) | | 0 (native adapter has no `unsafe`; the cases files are counted once) | | 0 (extern block removal adds or removes no `unsafe` keyword) | |
Production total about -37 (r4 -39; +2 = alias and `run_loop`; timer_ev.rs ends at 6 either way). D-10603: the S1
record keeps the sentence on why the evcompat entries and `run_loop` are `unsafe fn`.

## 9. Deltas to design r4 (for the acceptance ruling)
- 2.0/2.1: `EvLoop` holds `Arc<LoopCore>` (not `Arc<Bridge>`); `LoopSched` is a field of `LoopCore`'s `CoreState`
  (not of `BridgeState`); `Bridge::new_native` wraps a `LoopCore` (sec. 1.5).
- 2.2: no `TimerTarget` / `Armed.target`; EvTimer and evcompat timers are entries of one heap; `Running { Event(u64),
  Once }` replaces `Timer/Source/Event`; K1 wait in `event_base_free` (sec. 2).
- 2.3: removal producer and `free` wake; -1 on a freed base (sec. 3).
- 2.4: the per-fd table, fan-out, level re-arm and Io rules live in `LoopCore`; the libevent bridge keeps one
  registration per source until S2 deletes it; `registered_for_test` reads `LoopCore` (G11 meaning kept).
- 4 S1: timer_ev.rs changes are the native branches, `for_base`'s native branch and `poll: Option` only; the libevent
  path is unchanged (risk lower than r4's "medium" for the live bridge); production +12. 4 S2: the deletion list of
  sec. 1.6; production -25.
- 3.5/3.6: native adapter layout (sec. 5); the S0 adapter's `extern "C"` block is a listed S2 test-line change.
- 6: DEV ev_loop row adds K9 (b) and the -1 return of a loop whose base was freed; DEV timer_ev.004/.005/.007/.008
  move to ev_loop.rs lines in S5.
