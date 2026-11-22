# RW-31f design r3: verification review 3 (worker 100-RV3, opus; review only, no code, no build)

Reviewed: `docs/audit/batches/C100/RW-31f-design.md` r3 at 13c7a7e1 (branch C100-RV3) against review 2
(`reviews/design-review-2.md`, G1-G11) and the F1/F4/F7 rests. Code: `port` in the worktree (= 94df0eef code);
libevent 2.1.12 C `upstream/third-party/libevent/event.c`, `evmap.c`, `epoll.c` (read only). Unsafe counts:
`scripts/count-unsafe.sh .` on the worktree (daemon_posix.rs 14, daemon.rs 23, session_thread.rs 21, timer_ev.rs 9,
utils_ev.rs 7, tr_udp.rs 12, tr_lpd.rs 12: the r3 bases match). Design lines are cited as "d:NNN".

## Verdict: ACCEPT WITH CHANGES

r3 answers every G point and the new choices are mostly sound: the pass snapshot, `fan_seq`, lazy one-shot deletion
and the `event_add` no-op rule match event.c:1642-1650, 2647-2648, 3393 and evmap.c:434-436 as the tests use them;
the new goldens L13, F1f, F1g and the L12/T11 mutations pass on the old code and are killed by their old-code mutations.
Left: the loop-thread contract is worded so that the session thread cannot discharge it and its SAFETY text is false
(H1); the level re-arm has a lost-wakeup hole when a ready fd runs no callback (H2); two mutation-table defects and
three small precision/accounting items. Count: 0 blocker, 2 major, 5 minor. The COORD checks r4 against this list; no
fourth full review needed unless r4 changes more than these points.

## 1. Review 2 findings and F rests: status

| item | status | evidence |
|---|---|---|
| G1 safe loop entry | partly | `event_base_loop`/`event_base_dispatch`/`EvLoop::run` `unsafe fn` (d:235-249, 460-461); runtime-binding rejection is right (verified: rw31c_bridge_io.rs:46-55 creates on the test thread and runs `waitFor__3` on a spawned looper; port02c_timer_regress.rs:1171-1175 same). But the contract cannot be discharged for the session base and the session SAFETY text is false (H1); safe wrappers that enter the loop are not listed (H5) |
| G2 `*const timeval` | resolved | `event_add`, `event_base_loopexit` `unsafe fn` with "null or valid for reads" (d:454-459); `event_pending` never touches `tv` (d:466-468); recount daemon_posix 14 -> 10 with the loopexit block kept (d:564-569) checked line by line (below) |
| G3 level re-arm | partly | full-union MOD for any persistent direction under `state` with fd+token check (d:392-401), F1e added. Hole: step 4 runs only "after the last callback of the fd" (H2); F1e READ half has no killing mutation (H4) |
| G4 pass order, late sources | resolved | snapshot `pre` in the post-poll section, `run_active(pre)` before the fan-out (d:261-271), `fan_seq` bound (d:263, 381-384), L13, F1f. Matches event.c:1967-2006 (pre-poll actives at the queue head; fd activations appended by evmap.c:434-436 through event.c:3393) |
| G5 delete / re-add | resolved | `active` bits, `event_del` removes the queued activation, lazy one-shot deletion at its turn (event.c:1647-1650), `event_add` no-op when inserted or active (event.c:2647-2648 verified), `Running::Event(id)`. Mutation defect in F1g's N (H3); marker/check same-section rule not written (H6) |
| G6 `FdWatch` visibility | resolved | timer_ev.rs:1045-1064 is `pub(crate)`; S4a makes it `pub` inside the grant; `timer_ev` is `pub mod` (lib.rs:357 verified) |
| G7 mutations | resolved | L12 (H: see sec. 4), T11 own (event.c:2759 verified), L5 text (event.c:2091-2094: without `activate` the pure-timeout once goes to `event_add_nolock_(ev, NULL)`, which inserts nothing: hang, watchdog). T8's N is reasoned (same shared line); acceptable |
| G8 registry | resolved | inline run after `REG` release, `unique_lock` releases `REG`, lock order, address reuse: `Drop for tr_web` joins the curl thread (web.rs:801-809), session freed at session.rs:6893 after the field drops |
| G9 S1 guards | resolved | `assert!(key & KEY_BASE == 0)`, `have_events` = any source (timer_ev.rs:825-830 confirmed) |
| G10 API details | resolved | `event_new` null on unsupported bits/None, contract names loop thread, `got_exit` DEV row, `fire(now)` post-poll (event.c:2001-2003), `on_timer` move |
| G11 test hook | resolved | per-source meaning kept (d:413-416) |
| F1 rest | partly | via G3/G4/G5; H2 remains |
| F4 rest | partly | via G1/G2; H1 remains |
| F7 rest | resolved except H3, H4 | |

## 2. Findings

### H1 (major, soundness) the loop-thread contract is not dischargeable for the session base; the session SAFETY text is false
- Evidence: d:235-240 the caller of the loop entry vouches that "the calling thread may run every callback registered on
  this base ... (`Timer` callbacks, which are not `Send`, ...)"; d:248 and d:487-489 give the session thread's SAFETY as
  "every `Timer` and watch callback of the session base is made for it" / "every `Timer` on it is made and run there".
  That is not true: `tr_session::new_with_rpc_func` creates `now_timer_`, `queue_timer_`, `save_timer_`
  (session.rs:8446-8450, `timerMaker().create__2(Box::new(move || ..))`) on the constructor's caller (main), and they run
  on the session thread. The underlying gap: `EvTimerMaker::new(base)` (timer_ev.rs:42), `create`, and
  `EvTimer::set_callback(Box<dyn FnMut()>)` (timer_ev.rs:222, timer.rs:95) are safe and accept non-`Send` closures from
  any thread, so safe code anywhere can register a callback that the loop thread then runs. The `unsafe` caller of the
  loop entry cannot vouch for callbacks it never sees; the claims "the unsafe entry keeps the obligation in unsafe code"
  (d:246) and "no obligation moved into a safe wrapper" (d:829-831) overstate what the change achieves. The gap is
  pre-existing (identical with libevent today) and not widened by RW-31f; S2 even closes the forged-key branch
  (`Bridge::find` miss instead of libevent `event_new` on a fake pointer).
- Required: (a) word the contract as what the loop-entry caller can actually check: "every callback registered on this
  base may be run on the calling thread (what it captures may be used there), and no other thread runs the base at the
  same time"; (b) rewrite the two session SAFETY notes from what the session timers capture (`this: *mut tr_session`,
  used under tr_session's own session-thread contract; the closures carry no thread-bound state such as `Rc`), not "made
  there"; (c) record the residual explicitly (DEV ev_loop row or a PLAN UNS item): `Timer` callbacks are `!Send` and
  registered by safe code on any thread; candidate fixes (a `Send` bound on `set_callback`, or a creation-thread check
  in `EvTimer::start`) are outside RW-31f because they change the timer.h mirror; (d) drop or qualify d:246 and d:829-831.

### H2 (major, lost wakeup) level re-arm skipped when a ready fd runs no callback
- Evidence: d:392 "after the last callback of the fd ... `sync_fd` with a MOD of the full union". mio registers
  edge-triggered; the poll consumed the fd's edge. A fd can be in the batch and run no callback: two persistent READ
  events A, A2 on fd X (union READ); a pre-poll activation C (snapshot) does `event_del(A); event_add(A)` and the same
  for A2. Each `event_del` leaves the sibling, so the union stays READ and `sync_fd` makes no epoll call (d:377-379: MOD
  only when the union changed or a one-shot direction was re-armed; a persistent re-add is neither); both get arm
  sequences > `fan_seq` and are skipped (d:381-384); no callback of X runs, so step 4 never runs; X keeps its unread data
  and no new edge comes: A and A2 never fire again unless more data arrives. libevent (level-triggered epoll) reports X
  again on the next pass and runs both. The same happens when every collected Ev source of X lost its `active` bits to
  an `event_del` from an earlier fd's callback and was re-added.
- Required: run step 4 once for every ready fd entry of the batch after its fan-out, whether or not a callback ran (the
  fd+token check unchanged), or make every arming that renews a source's arm sequence (persistent re-add included) a
  MOD. Add golden F1h (old code: passes on libevent; old-code mutation: EPOLLET on the read registration, epoll.c:284-285;
  N: step 4 only after a callback): two persistent READ events on a readable socket, a pre-run `event_active(C)` whose
  callback deletes and re-adds both; pass 1 runs C only (neither A nor A2), pass 2 (`EVLOOP_ONCE|EVLOOP_NONBLOCK`) runs
  both.

### H3 (minor) F1g's new-loop mutation is not killed
- Evidence: d:669 N "evcompat one-shots disarmed eagerly before the callbacks (IoWatch rule): A's `event_add(B)`
  re-arms B, B stays pending". With the design's own `event_add` rule (no-op when the event is inserted OR active,
  d:333-335, 402-406), eager disarm leaves B active (bits set at fan-out), so `event_add(B)` is still a no-op, B runs,
  ends not pending, and F1g passes under the mutation. Only eager disarm together with the IoWatch arming rule
  (`set_armed` re-arms whenever `!armed`, timer_ev.rs:846-851) changes the result.
- Required: N = "eager disarm and the `event_add` no-op test on `armed` only (IoWatch `set_armed` rule)", or another
  observable mutation; record it as run.

### H4 (minor) F1e READ half has no killing mutation
- Evidence: d:667 both columns target WRITE only: epoll.c `EPOLLET` with write interest, N "re-MOD for READ only".
  The persistent READ half passes under both.
- Required: add for the READ half: old code `EPOLLET` on the read registration (epoll.c:284-285 for `read_change`);
  N: step 4 removed (or reduced to WRITE).

### H5 (minor, D-685) safe functions that enter the loop are not named
- Evidence: production `EventBase::dispatch` (daemon.rs:120-123, a safe private fn; r3 only says "the dispatch block
  stays", d:169); tests `waitFor__3` (test_fixtures.rs:220-241, `pub fn` taking any `*mut event_base`) and `run_loop`
  (port02c_timer_regress.rs:56-59). The tests are unmodified by rule, so their SAFETY notes ("`evb` is a live
  event_base") stay and under-state the new contract. Also `SigGuard::new` (daemon_posix.rs:179) is a safe
  `pub(crate)` fn taking a raw base key; the S4a `SendPtr` argument (d:554-563) depends on every caller passing the key of
  an `EventBase` made and run on the calling thread.
- Required: list these wrappers in sec. 2.1/4 with their discharge (EventBase: `!Send`, key not published, all callers on
  the creating thread, verified daemon.rs:1083-1092, 1123-1135; test helpers: test-only, byte-identical rule, recorded in
  the S2 record as stale SAFETY text); for `SigGuard::new` either a cheap runtime check (the keys made by
  `EventBase::new` on this thread in a thread-local, asserted in `SigGuard::new`, no signature change) or an explicit
  crate-private invariant note checked by the S4a drop review.

### H6 (minor, use after free if implemented literally) check and running marker in one critical section
- Evidence: d:387-391 and d:333-339 say "re-check under `state` ... then call" and "sets `running`"; they do not say
  the marker is set in the same critical section as the existence/`active` check. If not, a cross-thread
  `event_free(ev)` between the check and the marker returns without waiting, and the callback then runs with a freed
  `arg`. Today's code does it in one section (run_io timer_ev.rs:971-980; fire 752-753). Also not stated for
  `Activation::Event`/`Once`: the callback runs on a clone (as `SourceCb`, timer_ev.rs:520, 1000-1002), so an
  `event_free` of the event inside its own callback does not drop the closure under the call.
- Required: state both rules for the Ev fan-out, `Activation::Event` and once callbacks; add the S1 unit test
  "cross-thread event_free racing the turn of a collected Ev source never runs the callback after it returned".

### H7 (minor) unsafe accounting
- (a) d:867-868 daemon.rs "-6 ... offset by the `#[cfg(test)]` extern C shim kept for the tests, counted under tests
  +1": count-unsafe.sh counts per file and the in-crate tests live in daemon.rs (`periodic_update_cb` is used by the
  unmodified test at daemon.rs:1124), so the kept decl stays in daemon.rs's count: daemon.rs -5, S4a -9 (not -10).
  The Q-D comparison still holds (AssertSend -9 vs C-callback -6, lower by 3).
- (b) S4c tr_udp -1 (d:883): the one block in `watch_udp_socket` (tr_udp.rs:66-67) also covers the closure's call of
  `event_callback`, which S4b turns into `unsafe fn on_readable` (d:154); after the registry lookup the block stays for
  that call: tr_udp 0, S4c -6.
- Required: correct S4a, S4c and the total (about -39; still inside -36..-46). Tests about +55 is plausible (S0 +15
  landed, about +35 for R1-R15 and the r3 goldens with C callbacks in `unsafe` blocks, S1 about +5).

## 3. Soundness of the new choices (task point 2)
- Loop entries `unsafe fn` under one contract: right shape (keys forgeable; creator binding breaks unmodified tests),
  but see H1 (wording, session SAFETY false, residual) and H5 (safe wrappers). Difftest lib_dht.rs:183 and the daemon
  in-crate tests (base, guard and dispatch on one spawned thread, daemon.rs:1078-1092, 1115-1135) discharge it as
  written.
- `event_add`/`event_base_loopexit` `unsafe fn` with `*const timeval`: sound; lib.rs:26 allows
  `unsafe_op_in_unsafe_fn`, so the read is not a block of its own (no count change), as stated.
- Q-D AssertSend: daemon_posix.rs unsafe sites 37, 50, 92, 94, 96, 119, 134, 146, 182, 184, 189, 209, 218, 225 = 14.
  AssertSend form drops 92, 94, 134, 182, 184, 189 (-6), adds `unsafe impl Send` and the closure's state deref (+2),
  keeps 96, 119, 146: 10. C-callback form drops only 134: 13. Both verified. The create/use/drop-on-one-thread
  argument holds given H5's `SigGuard::new` note.

## 4. Run pseudo-code vs event.c (task point 3)
- Entry/exit: `running_loop` -1 (event.c:1934-1939), `got_term` reset at entry (1954), top-of-loop check (1960-1963),
  timeout 0 with actives or NONBLOCK (1967-1979), exit on empty (1981-1986), ONCE (2007-2010): match. NONBLOCK break
  "n == 0" vs libevent "no active callbacks" (2011-2012): differs only for skipped stale activations, which libevent
  never queues (event_del removes them); harmless.
- Snapshot: cross-thread activations made during `epoll_wait` fall into `pre` and run before the fd callbacks; in
  libevent they were inserted before `evmap_io_active_` appended the fd events: same order.
- `fan_seq`, `batch_end`: a pre-poll or fd callback that adds a source, re-adds a persistent event, or arms a timer
  waits for the next pass, as libevent; an `event_active` on a not-yet-fanned sibling runs once (the later queued
  activation is skipped by its cleared `active`), as libevent's OR into an active event. No double run found.
- Lazy deletion: union keeps the one-shot until its turn, then disarm + `sync_fd`; same result as event.c:1647-1650.
- Wake: invariant W unchanged from r2 and still holds; level re-arm is a per-fd MOD, never on the waker token, so no
  busy loop beyond libevent's own (a persistent WRITE on a writable socket spins in libevent too).
- Lost wakeup: H2. Use after free: H6 (if implemented literally). Deadlock: none found (callbacks run with no bridge
  lock; cross-thread waits on `idle` with `state` released; `REG` rules of 2.7).

## 5. New goldens and mutations (task point 4)
| id | passes on old code | old-code mutation kills | N kills |
|---|---|---|---|
| L13 | yes: C queued before run, fd A appended by evmap_io_active_ -> [C, A] | yes: head insert for fd activations -> [A, C] | yes |
| F1e WRITE | yes: level-triggered write, 5 x ONCE|NONBLOCK -> 5 | yes: EPOLLET write -> 1 | yes -> 1 |
| F1e READ | yes | no (H4) | no (H4) |
| F1f | yes: B added by C not active; X still readable in pass 2 (A must not read; B newer runs first) | yes: B activated at add -> runs in pass 1 | yes |
| F1g | yes: A (head, newer) runs first; `event_add(B)` no-op on inserted+active B; both deleted at their turns | yes: remove-active-only keeps A, B inserted -> `event_pending` != 0 | no (H3) |
| L12 | yes: socket at ~25 ms, timer at >= 49 ms | yes: `on_poll` calls `fire` with `due_by = now + 30 ms` -> timer at ~25 ms | yes |
| T11 | yes | yes: every second needed notify skipped -> the 2nd arm sleeps on the 30 s timer; T6 (single arm) still passes, so distinct | yes (race; stress) |

## 6. Unsafe estimate (task point 5)
Bases match the counter. S1 +9 (6 decls + 2 callback blocks + `EvLoop::run`), S2 -24 (session_thread 21 -> 4,
timer_ev 9 -> 6, utils_ev 7 -> 3; difftest is outside the counter), S4a -9 (H7a), S4b -2 (tr_lpd: 902, 964, 970 go,
closure deref block +1), S4c -6 (H7b), S4d -7: production about -39, inside the stated range. Tests about +55:
plausible.
