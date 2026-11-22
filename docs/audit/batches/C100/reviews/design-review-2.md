# RW-31f design r2: independent design review 2 (worker 100-RV2, opus; review only, no code, no build)

Reviewed: `docs/audit/batches/C100/RW-31f-design.md` r2 at 1bee6d8a (branch C100-RV2), against review 1
(`reviews/design-review-1.md`, F1-F14) and D-10600 / D-10601 (grant in target/sched/inflight-C.txt). Code: `port`
94df0eef in the worktree; A98-RW c8a872f2 by `git show`/`git diff --stat`. libevent 2.1.12 C:
`upstream/third-party/libevent/event.c`, `evmap.c`, `test/regress.c` (read only). vendor/mio 1.2.5
(`src/sys/unix/selector/epoll.rs:45-58`, `src/sys/unix/waker/eventfd.rs`). Design lines are cited as "d:NNN".

## Verdict: ACCEPT WITH CHANGES

r2 fixes the r1 blocker and most majors: per-fd registration exists, loopexit/once(NULL) are activations exactly as
event.c:2076-2098 does, the wake invariant is written and holds, S1 is honest, the shutdown order and miss rules are
stated, the regress tests are migrated. What is left are local corrections of the API and loop specification, but
two are soundness (G1, G2) and one would break level-triggered persistent writes that a migrated test uses (G3).
The changes below go into r3 and are checked by the COORD against this list before S1 starts (no third full
review needed unless r3 changes more than these points). Count: 0 blocker, 6 major, 5 minor.

## 1. Review 1 findings: status

| F | status | note |
|---|---|---|
| F1 two events on one fd | partly | per-fd entry, union interest, newest-first fan-out, goldens F1a-F1d, grep result correct (only `test_combined`, port02c_timer_regress.rs:833-880). Open: level behaviour only for persistent READ (G3); deletion/re-add of a sibling during the fan-out (G5); sources added during the pass (G4) |
| F2 loopexit/once(NULL) | resolved | `Activation::Once/Exit`, drain to empty, break at the top: matches event.c:1960-1963, 2076-2098, 1642-1748 (gotterm is not checked inside the queue, only `event_break`, 1736). L5 rewritten, L5b added. Mutation text of L5 wrong (G7) |
| F3 S1 scope | resolved | native ctor, branches named, `for_base` libevent-only, thread cases native from S2. Stale-native-key guard missing (G9) |
| F4 soundness | partly | `event_new`/`event_base_once` unsafe, ZST keys sound (a `&mut` to a ZST at a non-null aligned address covers no bytes). But safe functions still dereference caller `*const timeval` (G2), and the safe loop entry on forgeable keys moves the "which thread runs the callbacks" obligation out of unsafe code (G1) |
| F5 SigState | resolved | guard owns the state, closure has a `NonNull` + base key, no `Arc<Bridge>` capture, drop after unlock, rule in sec. 5. S4a cannot use `FdWatch` from the daemon crate as written (G6) |
| F6 wake protocol | resolved | invariant W (d:276-292) is correct: producer and loop serialise on `state`; a wake after unlock and before `epoll_wait` leaves the eventfd edge pending (mio eventfd.rs `wake`, never read except on overflow); `wake_pending` cleared after the poll; spurious wakes cost one empty pass, no busy loop; mio rounds sub-ms timeouts up (epoll.rs:47-58), so the fire gate cannot spin. Poll guard, waker token, fire gate, T11 present |
| F7 tests | partly | R1-R15 chosen well (I checked R1 1993, R4 2796, R9 2162, R10 1812, R14 669 against regress.c: all inside the subset with the stated translation). Mutation defects: L12 not killed by its old-code mutation, T11 = T6, L5 effect misdescribed (G7); no golden pins the pre-poll-first order (G4) |
| F8 link.rs | resolved | per D-10600 Q3; option K costed as Q-A. L9 must move `on_timer` (link.rs:4-6) with the body (G10) |
| F9 shutdown | resolved | removal after join, then work-event free (needed: `Arc::get_mut` also fails while a `Weak` exists, so the order d:381-382 is required, and correct), then drain; post under `REG`. Inline `run` under `REG` is a deadlock trap (G8) |
| F10 inventory | resolved | u10d lock, root Cargo.toml:14, README, `tr_evthread_init` callers, difftest blocks, lib_regress all listed; 14 + 2 test lines match my grep exactly |
| F11 ranges | resolved | tr_udp ctor 344, blocks 428-431/507-510, `event_callback` 208 |
| F12 deviations | resolved | rpc_server.rs:2138 row, `Bridge::find` = None |
| F13 small gaps | resolved | no mpsc; mio 1.2.5 from vendor/mio/Cargo.toml:16; registry miss on a freed key |
| F14 / Q1 | resolved | RW-19c entry in S5 |

## 2. Findings

### G1 (major, soundness D-19045 / D-685) safe `event_base_loop` on a forgeable key runs thread-bound callbacks on any thread
- Evidence: keys are `without_provenance_mut(KEY_BASE | id)` from a counter (d:332-334), so safe code can forge one.
  `event_base_loop`/`event_base_dispatch` are safe (d:345-347). The loop runs callbacks that are not `Send`:
  `Timer::set_callback(Box<dyn FnMut()>)` (timer.rs:95, timer_ev.rs:222, 396; port02c tests use `Rc` in them,
  port02c_timer_regress.rs:162-172), the daemon watch closure with an `AssertSend` whose SAFETY is "the closure runs
  only on main, the only thread that runs the daemon loop" (d:410-412), and `event_new` C callbacks whose contract is
  "called on the thread that runs the base's loop" (d:340-341), which the caller of `event_new` cannot control. Today
  every loop entry is an `unsafe` libevent call, so the obligation sits in unsafe code; r2 moves it into a safe
  function (D-685). `running_loop` only stops concurrent runs, not a later run from another thread.
- Required: bind each native loop to one thread (the thread of its first `run`; the session base is created on the
  caller of `tr_session_thread_impl::new` and first run on the session thread, the daemon and test bases on their
  creator), and make `run` on any other thread return -1 with a warning (event.c:1934-1939 form). Write the binding
  into the `AssertSend` SAFETY note, the `event_new` contract and `EvLoop::run`; add an ev_loop unit test (second
  thread's run returns -1 and runs no callback). Alternative: keep `event_base_loop`/`event_base_dispatch` `unsafe fn`
  with that contract; then recount S2/S4a (difftest blocks stay).

### G2 (major, soundness) safe functions read a caller-supplied `*const timeval`
- Evidence: d:345-353 lists `event_add(ev, tv)` and `event_base_loopexit(base, tv)` as safe; they must read `*tv`
  (bindgen signature kept so test bodies stay byte-identical, d:330-331). Non-null `tv` callers exist:
  watchdir_test.rs:220 (`&tv as *const libc::timeval as *const tr_libevent_sys::timeval`), daemon.rs:919, R2, R3, R5,
  R12-R14, L9. A safe fn that dereferences an arbitrary raw pointer is unsound. `event_pending(ev, what, tv)` says
  "tv must be null" without saying what happens otherwise (libevent writes it, event.c:2397-2402).
- Required: `event_add` and `event_base_loopexit` are `unsafe fn` ("`tv` is null or valid for reads") with SAFETY
  notes at their one read; `event_pending` never touches `tv` (non-null ignored, or returns 0 and logs), stated.
  Recount: S1 +2 declarations; S4a keeps the daemon closure's loopexit block (daemon_posix -6, not -7); sec. 2.8 point 4
  and sec. 2.5 "+4" updated.

### G3 (major) level-trigger emulation only for persistent READ; EV_WRITE|EV_PERSIST loses libevent's behaviour
- Evidence: d:310-311 "if a persistent READ source is still on the fd, MOD once". libevent's epoll backend is
  level-triggered for every direction without EV_ET, so an `EV_WRITE|EV_PERSIST` event fires on every pass while the
  socket is writable. port02c `test_persistent` uses exactly that (port02c_timer_regress.rs:697-705, writer of 128 bytes
  per call, `multiple_write_cb` 609-648) and must pass unmodified from S2, when it moves from libevent's epoll into the
  edge-triggered bridge Poll. With READ-only re-MOD it would progress only on write-space edges caused by the reader,
  a different mechanism (timing-dependent), not libevent's.
- Required: after the fan-out of an fd, if any persistent source on it is still armed for any direction, `sync_fd` with
  a MOD of the full union (READ and/or WRITE), done under `state` after checking the fd entry still exists (today's
  re-register at timer_ev.rs:959-963 runs under the `running` marker instead; with the per-fd form the entry check under
  `state` is what keeps a concurrently removed and closed fd from being re-registered). Golden F1e: a persistent
  EV_WRITE event on a socket with no reader fires on N consecutive passes (old-code mutation: epoll.c `EPOLLET` added to
  the write registration; N: re-MOD for READ only).

### G4 (major) order within a pass: pseudo-code contradicts the text, the key order has no golden, the fan-out admits late sources
- Evidence: the `run` pseudo-code (d:208-226) goes poll, `dispatch_ready_events`, `fire`, drain. The text (d:233-237)
  then fixes it to "[pre-poll activations] [fd] [timers] [in-pass activations]", which is libevent's (event.c:1967-2006:
  pre-poll actives are at the head of the queue). No golden pins the pre-poll-first part: L5 lets C ("made active
  before the loop ran") run anywhere, L3/L4/T2 test other orders, so a worker who follows the pseudo-code passes every
  golden. Second: the fan-out collects "every (source, direction) armed for a ready direction" when it reaches the fd
  (d:306-310). With one shared `FdEntry.token`, a source added by an earlier callback of the same pass (pre-poll
  activation, or a callback of another fd) on a fd that is in this batch runs in this pass. libevent does not run it
  (it was not active when the queue was built), and neither does today's bridge (each source has its own token, so a
  new source is not in the batch, timer_ev.rs:925-927).
- Required: write the top-of-pass drain into the pseudo-code as a snapshot (the entries present at the post-poll
  critical section only; their callbacks' activations go to the end), with `n` counting it. Bound the fan-out like the
  timer batch: record `fan_seq = st.seq` in the post-poll section and run only sources whose (re)arm sequence is
  <= `fan_seq`. Goldens: L13 "C made active before the run, fd A readable: C runs before A" (old-code mutation: in
  evmap.c:434-436 fd activations go to the head of the active queue, i.e. `event_active_nolock_` from
  `evmap_io_active_` uses `TAILQ_INSERT_HEAD` instead of event.c:3393's tail insert, distinct from L3's which changes
  every activation; N: top-of-pass drain removed); F1f "a READ event added
  on a ready fd by an earlier callback of the pass runs in the next pass, not this one" (N: fan-out without the seq bound).

### G5 (major) deletion and re-add during dispatch are unspecified for evcompat events
- Evidence: libevent takes a deleted event off the active queue (event_del) and deletes a non-persistent event only at
  its own turn (event.c:1647-1650). The bridge reproduces the first for io sources with an `active` flag checked in
  `run_io` (timer_ev.rs:540, 975-978) and the second not at all: fired one-shot directions are disarmed before any
  callback (timer_ev.rs:933-944), recorded as DEV timer_ev.007 for IoWatch only. r2 adds `SourceKind::Ev` and says only
  "run them one by one" (d:309-310); it does not say that an evcompat event has an active flag that `event_del` /
  `event_free` clears, nor which `running` marker an `Activation::Event` callback sets (so that a cross-thread
  `event_del` waits for it, d:350-351, L10). Eager disarm also changes a sibling on the same fd: in libevent, callback A
  doing `event_add(B)` on a sibling one-shot that is still inserted and active is a no-op and B is not pending after its
  own run (regress.c:2141-2160 `re_add_read_cb` pattern, same-fd variant); with eager disarm B is re-armed and stays
  pending. R9 uses two fds, so it passes either way.
- Required: per Ev source result bits `active: i16` set at fan-out, cleared by `event_del`/`event_free`, checked before
  its callback; `Running::Event(id)` (or the source token) set for activation-queue callbacks; then either lazy deletion
  of evcompat one-shots at their own turn (keep the union until then) or the DEV timer_ev.007 row widened to evcompat
  with a golden pinning the chosen behaviour (two one-shot READ events on one fd, A re-adds B).

### G6 (major) S4a cannot build as written: `FdWatch` is `pub(crate)`
- Evidence: `pub(crate) struct FdWatch` (timer_ev.rs:1045); `crates/daemon` uses no FdWatch today. S4a makes
  `SigGuard { watch: Option<FdWatch>, .. }` in crates/daemon (d:409-416).
- Required: S4a (or S1) makes `FdWatch` and `FdWatch::new` `pub` (inside the granted 476-1105) with a doc comment on
  the Drop wait, and says so in the S4a file list; or Q-D's alternative (keep evcompat `event_new` in daemon_posix).

### G7 (minor) mutation table defects
- L12: the old-code mutation `deadline > due_by + 30 ms` (timer_ev.rs:731) cannot kill it: on the old code `fire` runs
  only from `on_timeout` when libevent's single timer event expires at the earliest deadline (timer_ev.rs:764-768), so
  a socket wake at 25 ms never reaches `fire`. Use "on_poll calls `fire()` after `dispatch_ready`, and `due_by = now +
  30 ms`", or mark L12 as new-loop-only with the reason.
- T11 uses T6's mutation (event.c:2752-2755); the task asks for distinct mutations. Give T11 its own (for example
  event.c:2759 notify only when `res != -1 && notify` is replaced by a notify on every second call, or the
  `is_notify_pending` early return in `evthread_notify_base` made unconditional after the first wake). T8's "N" is the
  same line as its old mutation; add a new-loop one (for example `fire` takes `now` before the poll).
- L5: removing the event.c:2076-2081 `activate` branch makes `event_add_nolock_(ev, NULL)` insert nothing, so the exit
  never fires and the loop hangs; it does not "serve E in one more pass". Either mutate to `event_add_nolock_` with a
  zero timeval (gives the described effect) or state the hang and run L5 under a watchdog bound.

### G8 (minor) registry details
- d:376-379 "a lookup never hands a clone out; post while holding REG". `SessionLoops::run` on the loop thread runs
  `f` inline: that must happen after `REG` is released (std `Mutex` is not re-entrant; any nested
  `queue_session_thread` inside `f` would deadlock). State it.
- `unique_lock` clones the mutex `Arc` under `REG` and must release `REG` before locking it (a holder of the session
  mutex may call `queue_session_thread`, which takes `REG`). Add "session mutex -> REG allowed, REG never held while
  blocking" to the lock order.
- Key = session address: say why a stale caller of a freed session cannot hit a new session at the same address (the
  curl thread is joined in `tr_sessionClose` before the free), or add a generation to the key.

### G9 (minor) S1 guards
- `for_base` in S1 on a native key whose bridge is gone (Weak dead, e.g. a test that frees the base and then makes a
  watch) falls through to libevent `event_new` on a fake pointer (timer_ev.rs:659-660): UB. Add
  `assert!(key & KEY_BASE == 0)` before the libevent branch.
- `have_events` "any registered source" (d:228): say "any source" (an IoWatch with nothing armed keeps the loop
  alive today, timer_ev.rs:825-830; T5 and the session's second `run(0)` depend on today's rule).

### G10 (minor) API and loop details to state
- `event_new` with `EV_SIGNAL`, `EV_ET` or `EV_CLOSED` bits, or a `None` callback: result (null, -1) not stated; the
  constants are exported (d:328-329). No caller uses them (grep: none outside `//|`).
- `event_new` contract: add "and `arg` may be used on the loop's (bound, G1) thread".
- Non-zero-tv loopexit: the timer callback appends `Exit`, so `event_base_got_exit` turns true only when the queue
  reaches it; libevent sets `event_gotterm` in the timer callback itself. Harmless (no caller reads it mid-pass); say so
  in the ev_loop DEV row.
- `fire` samples `now` at its own start (timer_ev.rs:719-721), after the fd callbacks; libevent's `timeout_process`
  uses the time after the dispatch (event.c:2001-2003), so a timer that becomes due during long fd callbacks fires one
  pass earlier than in libevent. Pass the post-poll `now` into `fire` (one call-site change) or add it to the new DEV row.
- L9 move: `on_timer` (link.rs:4-6) moves with the body; record both ranges.

### G11 (minor) test hooks that read the moved field
`registered_for_test` (timer_ev.rs:1093-1100) reads `IoSource.registered`, which moves to `FdEntry`. Its users
rw31c_bridge_io.rs:105-109 and rpc_conn.rs:346 assert per-source interest. With one source per fd the union is the
same, so they pass unmodified; list the hook in the S1 delta (d:316-319) and keep its per-source meaning (armed
directions of that source) so the assertions keep their sense.

## 3. Checks requested

1. F1-F14: table in section 1.
2. Per-fd registration: union, ADD/MOD/DEL, one token per fd never reused, waker token filtered, newest-first order
   (evmap.c:346, 434 checked), drop after unlock: sound. Gaps: G3, G4 (late sources), G5.
3. Order of effects: activation-based loopexit/once and drain-to-empty match event.c; timers armed in a callback wait
   (batch_end before the fd callbacks, event.c:2003 before 2005); persistent `deadline + every` with catch-up matches
   event_persist_closure; re-entrant run -1 (event.c:1934-1939). Gaps: G4 (pre-poll order), G10 (`now`).
4. Wake: no lost wake-up (all producer decisions and the loop's pre-poll write under `state`; eventfd edge survives
   the unlock-to-`epoll_wait` gap), no busy loop (rounding up of sub-ms timeouts, `wake_pending`, fire gate). Holds.
5. Drop and shutdown: removal-then-drain, Weak in the work closure, Poll guard, closures dropped outside locks, no
   strong self-capture rule, SigState freed after the watch outside any bridge lock, miss rules per caller: hold, with
   G8. `event_base_free` racing a run on another thread is sound (the loop holds its own clones), and G1 makes it
   impossible from another thread.
6. Unsafe: ZST keys and `free_old` sound; `event_new`/`event_base_once` unsafe with a contract; G1 and G2 open.
7. Test-first: R1-R15 and link migrated, passing on libevent in S0; 14 + 2 test lines listed and match the grep;
   nothing removed (D-10600 Q3). Mutations: G7. Missing goldens: G3 (F1e), G4 (L13, F1f), G5.
8. Stages: S0, S1, S2, S3 each build alone as specified; S4a needs G6. Files and lines: all inside the D-10600 grant
   plus D-10601 adds (timer_ev.rs:127, u10d lock, README 54-57, root Cargo.toml 4/14); tr_udp 363-409 not granted and
   the note already recommends leaving the twin out (Q-B). Nothing touches peer_mgr.rs, torrent.rs, web.rs or
   session.rs ~4404 (S2 touches only session.rs 4539 inside the 4524-4590 driver range).
9. PD-7 (D-19029 (4)-(6)): lock-enabled bases while libevent exists (S0/S1), a drop review per stage, no blocking call
   under a lock (closure drops moved out, `REG` held only for push + producer step), 90 hang loops with the C97 script,
   rw13a stop rule, DEV daemon.257 gone by construction (a stray cross-thread loopexit is a registry miss on a never
   reused key): met. G1 strengthens (6): with thread binding even a forged key cannot run the daemon loop elsewhere.

## 4. Required for r3 (summary)
G1 thread-bound loops (or unsafe loop entry); G2 `event_add`/`event_base_loopexit` unsafe, `event_pending` tv rule,
recount; G3 re-MOD every persistent direction + F1e; G4 pseudo-code snapshot drain, fan-out seq bound, L13 + F1f;
G5 Ev active bits, running marker for activations, same-fd re-add rule + golden; G6 `FdWatch` visibility in S4a;
G7-G11 as listed.
