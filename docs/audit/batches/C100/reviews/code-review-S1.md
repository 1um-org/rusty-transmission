# RW-31f S1 part 1: code review (worker 100-RV4, opus; review only, no code, no build)

Reviewed: `git diff 93effa3c f4ef70f1` (branch C100-RV4): new `crates/libtransmission/src/ev_loop.rs` (1216 lines),
its lib.rs block, `tests/rw31f_ev_loop_unit.rs` (18 tests), one tests/mod.rs line, one LEDGER row, ci-logs/C100-S1-*.
Spec: design r4 `docs/audit/batches/C100/RW-31f-design.md` (sec. 2.1-2.5, 3.5, 4 S1; change tables), D-10600..D-10606,
reviews 1-3. C reference: libevent 2.1.12 `upstream/third-party/libevent/event.c` (1625-1700 active queue, 1923-2025
loop, 2051-2109 once, 2600-2712 add, 2790-2900 del, 2920-2955 active), `evmap.c`, `epoll.c`. S0 goldens read with
`git show C100-S0:<path>` (e815cbaa). Line numbers below are ev_loop.rs at f4ef70f1 unless named.

## Verdict: FIX

The loop core is a faithful, readable transcription of the r4 rules: the pass order, `fan_seq`/`batch_end` bounds,
lazy one-shot deletion, the `event_add` no-op rule (event.c:2647-2648), the timeout-active unqueue (2692-2704), the
level re-arm for every ready fd with the token check (H2), and the one critical section per turn (H6) in all three
turn sites (`run_active` 568-595, fan-out 629-633, `fire` 662-696) are as specified. The wake protocol matches
invariant W. The Poll take-out and restore is correct on return and unwinding. `event_active` with an `Option<i16>`
active flag is right (event.c:2934-2950: `case 0: ev->ev_res = res` (2946-2947) then queues the event, so `event_active(ev, 0, 0)`
runs it with res 0). All names and signatures the S0 goldens use are exported compatibly (K5 has the caveat).

One soundness hole must be fixed before part 1 lands (K1: a safe `event_base_free` from another thread lets a C
callback run after the event_new/event_base_once contract says it can no longer run). Four major findings follow:
a lost wakeup when the last fd event is removed from another thread or the base is freed (K2), the G9 `for_base`
guard missing while native keys are now issued by a `pub` safe API (K3), the parallel `LoopCore` that the design
does not have and that S1 part 2 / S2 cannot inherit without a design note (K4), and the S0 adapter flip that is not
one import line (K5).

Counts: blocker 1, major 4, minor 6, nit 1.

## Findings

### K1 (blocker) `event_base_free` does not wait for a callback running on another thread; once callbacks have no running marker
ev_loop.rs:826-842 (`free`), 1019-1024 (`event_base_free`), 581/597-600 (`Activation::Once` run without marker).
`event_base_free` is a safe fn. Thread T calls `event_base_free(base)` while the loop thread L is inside an
`event_new` callback C: `free()` takes the events out and returns at once; T then calls `event_free(ev)`, which is now a
registry miss and returns at once; T frees `arg`, as the `event_new` contract allows ("`arg` valid until
`event_free(ev)` returns", 1086-1089). C is still running on L with the freed `arg`: use after free reached by safe
calls plus a correctly used `unsafe fn` (D-19045). The same for `event_base_once`: its contract ends "until it ran or
the base was freed" (1118-1120), but an `Activation::Once` runs with no `running` marker, so nothing could wait for it
even if `free` tried. libevent has no such path only because `event_base_free` there is an `unsafe` C call.
Required: (a) `Activation::Once` (and every turn) sets `running` in the section that pops it, as H6 says for once
callbacks ("in ONE `state` critical section ... the moved-out `Box<dyn FnOnce>` for `Activation::Once`", design 2.2);
(b) `free()` sets `freed`, takes the state out, then waits (Condvar `idle`, lock released) while `running` is
`Some((_, t))` with `t != current thread`, before returning; (c) a unit test in rw31f_ev_loop_unit.rs: a looper runs
a callback that blocks on a barrier, the test thread calls `event_base_free` + `event_free` and asserts the callback has
returned (epoch form of the H6 test), for an `event_new` event and for a once(NULL) callback. Keep the closure-drop
after unlock.

### K2 (major) no wake when the last fd event is removed from another thread or the base is freed; a freed base's loop keeps running
ev_loop.rs:791-807 (`del`, `free_event`), 826-842 (`free`), 462-488 (top of pass).
libevent `event_del_nolock_` notifies the loop thread when evmap changed the backend or when the base has no events
left: event.c:2864-2878 (`if (!event_haveevents(base) && !N_ACTIVE_CALLBACKS(base)) notify = 1;` then
`evthread_notify_base`). Here a cross-thread `event_del`/`event_free` (or `ActiveEvent` drop) of the last inserted fd
event while the loop sleeps with an infinite timeout leaves it in `epoll_wait` forever, where libevent returns 1 from
`event_base_loop(base, 0)`. Design 2.3 lists only producers of work; removal is missing from invariant W. In the same
way `free()` does not wake the loop and `run_loop` never looks at `freed` after its entry check, so a base freed while
a `EVLOOP_NO_EXIT_ON_EMPTY` loop polls hangs that loop (only the waker is registered).
Required: in `del`/`free_event`/`remove_fd` callers, under `state`: when `polling && !wake_pending &&
!have_events() && active.is_empty()`, set `wake_pending` and wake after unlock (the W rule with "nothing left" as its
condition); `free()` wakes a polling loop; the top-of-pass section breaks with `retval = -1` (or 1; say which and why)
when `freed`. A unit test: a looper runs `event_base_loop(base, 0)` with one fd event; the test thread `event_free`s
it; the loop returns 1 within a bound. Add the removal rule to the S1 record as a design 2.3 delta.

### K3 (major) G9 `for_base` guard missing while native keys are now `pub`
timer_ev.rs:635-660 (unchanged), ev_loop.rs:854-863.
Design 2.4 and 4 S1 put `assert!(base as usize & KEY_BASE == 0)` at the top of `Bridge::for_base`'s libevent branch "in
S1". Part 1 adds `pub fn EvLoop::base()` (safe) and `evcompat::event_base_new` (safe), so safe code can now do
`EvTimerMaker::new(EvLoop::new()?.base() as *mut _)` (or `FdWatch::new`), and `for_base` calls libevent
`event_new` on a key that is not an address (timer_ev.rs:658-660): a crash or UB from safe code. A forged pointer could
already do this (the G1 forgeable-key point), but part 1 hands out real native keys through a public API.
Required: either add the one-line G9 assert (granted range 476-1105) and its `#[should_panic]` test in part 1, or
land part 1 on `port` only together with part 2 (state which in the record).

### K4 (major) parallel loop core instead of the bridge: part 2 / S2 need a design note
ev_loop.rs:1-11, 162-237 (`FdEntry`, `CoreState` with its own heap, `armed`, `running`), 240-251 (`LoopCore` with its
own Poll, Waker, `state`, `idle`), 656-701 (own `fire`).
The design has one loop object: `EvLoop` holds `Arc<Bridge>` of a native bridge (`Bridge::new_native`), `LoopSched` is a
field of `BridgeState` under the one bridge `state` mutex (2.1, 2.3: "so it is guarded by the one bridge `state`
mutex"), the per-fd table is in the bridge (2.4, timer_ev.rs 476-1105, granted for S1), evcompat timers are a
`TimerTarget::Event` in the bridge heap (2.2), and `Running::Event(id)` is a new variant beside `Timer`/`Source`. Q6 /
D-10600 only forbids moving existing code into ev_loop.rs; it does not forbid the granted bridge changes, so the
worker's reading ("Q6 forbade moving existing code in S1") does not explain the split. As committed, `LoopCore`
duplicates the bridge's Poll, heap, `fire`, fan-out, running marker and Condvar. If both stay, S2 ends with two
mutexes (invariant W fails: a bridge `EvTimer::start` producer would not see `LoopCore.polling`/`sleep_until`), two
heaps (no common deadline-then-arming order between an `EvTimer` and an evcompat timer), and two running markers (a
cross-thread `EvTimer` drop would not wait for an evcompat turn and vice versa).
Required before part 2 code: a short design note (r4 addendum, reviewed) that says which way the merge goes, (a)
`LoopSched`, `fds`, the Ev events and the turn rules move into `BridgeState` and `LoopCore` is deleted, or (b) the
bridge's sources and timers become `LoopCore` entries and timer_ev.rs's section shrinks (this changes design 2.4's
structure and the S1/S2 file lists); in either case one `state` mutex, one heap with one arming sequence, one
`running` slot with all variants, `Fd`/`Io` source kinds with DEV timer_ev.007 kept for IoWatch, the epoll call
sequence for one source per fd unchanged (design 4 S1). This review covers part 1 only; the S1 code review is repeated
on part 2 in full, and part 1's unit tests are re-run on the merged structure.

### K5 (major) the S0 adapter flip is not one import line; no native instance yet
C100-S0:crates/libtransmission/src/tests/rw31f_golden.rs (adapter `ev`), design 3.5 / 3.6.
Names: the goldens (rw31f_loop_cases.rs, rw31f_migrated.rs) use `event_base_new/free/loop/dispatch/loopexit/once,
event_base_got_exit/got_break, event_new/add/del/free/active/pending, timeval, EV_TIMEOUT/READ/WRITE/PERSIST,
EVLOOP_ONCE/NONBLOCK/NO_EXIT_ON_EMPTY`; `event_assign`/`event_set` appear only in `//|` lines and strings. evcompat
exports every one with the bindgen signature (checked against `out/bindings.rs`: `event_base_loop(*mut, c_int)`,
`event_base_loopexit(*mut, *const timeval)`, `event_active(*mut event, c_int, c_short)`, constants `u32`,
`evutil_socket_t = c_int`, `event_callback_fn` identical); `timeval = libc::timeval` has the same public field names, so
the struct literals in the cases compile; safe evcompat fns inside the cases' `unsafe` blocks only raise the allowed
`unused_unsafe`. Daemon's `&zero as *const libc::timeval as *const _` (daemon.rs:1089, 1130) fits too.
But the adapter declares `event_pending`, `event_base_got_exit`, `event_base_got_break` as local `extern "C"` items
next to `pub(crate) use tr_libevent_sys::*;`. Local items shadow glob imports without an error, so an adapter that
only swaps the glob to `crate::ev_loop::evcompat::*` keeps calling libevent's C `event_pending` on a native key (a
dereference of a non-address). `watch_read`/`timer_maker` call `FdWatch::new`/`EvTimerMaker::new`, which need the part 2
bridge on native keys (K3).
Required: the native adapter (design 3.5 "`mod native` of the loop cases") and the S2 flip remove the `extern "C"`
block (listed in the 3.6 table as changed test lines with this reason); until part 2, a native instance of the cases
that use neither `watch_read` nor `timer_maker` and of R1-R15 runs as soon as S0 is on the branch, since it is the
main behavioural evidence for this module and none of it has run on evcompat yet.

### K6 (minor) pre-poll snapshot is a count, not a boundary
ev_loop.rs:510 (`pre = active.len()`), 519, 561-573, 228-236 (`unqueue` retains out of the middle of the queue).
If a snapshot callback (or another thread) `event_del`s a later snapshot entry, the queue shrinks and
`run_active(Some(pre))` pops an entry appended after the snapshot (e.g. an `event_active` made by the first callback),
which then runs before the fd callbacks; libevent puts it after the fd and timer activations (event.c:3393; the fd
events were activated in `evsel->dispatch`). Required: mark the boundary instead of counting (e.g. the activation
sequence at the post-poll section stored per entry, or decrement `pre` in `unqueue` for removed snapshot entries); a
unit test (C deletes X and activates Y; a ready fd event F; order C, F, Y).

### K7 (minor) a panicking fan-out callback leaves the other collected events active and unqueued
ev_loop.rs:611-638. Step 1 sets `active = Some(bits)` on every collected event of the fd; when an earlier callback
panics, the rest keep `active` with `queued == false`. Afterwards `event_add` on them is a no-op (767-768),
`event_active` only ORs bits (725-728) and never queues, and a collected one-shot stays inserted with its edge consumed,
so it never runs. Required: an unwind guard over the fd's `order` that clears `active` of the entries not yet taken
(or re-queues them), and a line in the poll-restore test that a sibling fd event still runs after the panic.

### K8 (minor) obligation in safe private fns; SAFETY/doc text
ev_loop.rs:440-442 (`run_loop`), 430-436 (`call`), 871-872, 1006, 1014.
`run_loop` is a safe fn whose callers must hold the loop-thread contract (its comment says so); D-685's rule is that
no obligation lives in a safe helper. Required: make `run_loop` an `unsafe fn` with `# Safety` = the loop-thread
contract (+1, the three entry fns call it without a block under `unsafe_op_in_unsafe_fn` allowed), or state in the S1
record why a module-private safe fn reachable only from the three `unsafe fn`s is accepted (COORD rules). The `EvLoop::run`
note "it enters the loop with a raw base key" is not true (it takes `&self`); reword to the callbacks' thread
obligation. `event_base_new` says "(never null)" but returns null when `LoopCore::new` fails (1014).

### K9 (minor) `event_base_once` deviations to record
ev_loop.rs:1144, 1155-1159. (a) A pure timeout once with NULL/zero tv passes the caller's `fd` to the callback; libevent
uses `evtimer_assign` (ev_fd = -1, event.c:2074) and passes -1, as this code's own non-zero-tv path does (1150, fd -1).
Pass -1. (b) An fd once with any tv (also a zero tv) returns -1; libevent arms fd and timeout together
(event.c:2086, 2098). No caller (grep: daemon.rs:1089/1130 and session_thread.rs:650 are pure timeouts; R4 uses a
NULL tv), so -1 is acceptable for the subset, but it goes into the ev_loop DEV row with the event.c lines.
`EvLoop::new` returning `io::Result` is fine (libevent returns NULL); the S2 session constructor states what it does
on `Err`.

### K10 (minor) mutation evidence
ci-logs/C100-S1-mut-H2.log, C100-S1-mut-H6.log. Both are credible kills (H2: re-arm MODs 0 vs 1; H6: 62 of 576 callback
runs after `event_free` returned, 0 of 2586-5131 in the three clean runs), but the panic lines (`rw31f_ev_loop_unit.rs:513`,
`:633`) do not match the committed file (the assertions are at 636-640 and 794-797), so they ran on an earlier
layout; neither log records the mutation itself; the queued-activation H6 variant has no mutation run. Required: in the
S1 record, the diff of each mutation, the run on the committed test file, and a mutation for the queued variant (e.g.
`running` set in a second section in `run_active`). The design 2.3 mutations ("wake skipped", "`sleep_until` written
outside the critical section", "`wake_pending` never cleared") belong to the native goldens (T6/T9/T11/L6) and are
still owed (K5).

### K11 (minor) accounting and placement
ev_loop.rs:984-986; tests/mod.rs:449; ci-logs/C100-S1-count-unsafe.log:12, 94.
ev_loop.rs counts 10 (design +9): the extra one is the textual `unsafe` in the `event_callback_fn` alias, which the
bindgen signature needs; accepted, record it in the D-10603 per-file table. Tests +36 against "about +6": every
`unsafe fn` call has its own block (the registry test alone has 8 in its loop). Accepted under per-file counting, but
record it, and consider test-local helpers (`add_tv`, `once`, `loopexit`, as `add`/`run`/`new_event` already are) to
cut it. The tests are wired by a tests/mod.rs line instead of design 3.5's `#[path]` from rw31f_golden.rs (S0 is not on
this branch): acceptable; when S0 lands, move it under rw31f_golden.rs and drop the mod.rs line (or record why not).

### K12 (nit)
ev_loop.rs:1053-1060, 1175-1182: `tv.as_ref()` needs an aligned pointer; "valid for reads" in `# Safety` does not
say aligned. Say "null, or aligned and valid for reads of one `timeval`" (a C `struct timeval *` always is).

## Checked and found right (no finding)
- Pass order and bounds: snapshot drain, fan-out with `arm_seq <= fan_seq`, `fire` with `seq <= batch_end` and the
  post-poll `now`, final drain to empty; ONCE/NONBLOCK exits as event.c:2007-2012; got_term checked at the top only.
- Per-fd table: union ADD/MOD/DEL, forced MOD on a one-shot insert, no epoll call on a persistent re-add with an
  unchanged union, entry removed with its last event, token never reused, newest-armed first (evmap.c:346, 434).
- H2: step 4 for every ready fd, entry looked up by fd and token, only when a persistent event is inserted; the unit
  test reaches the "no callback ran" case (C's del/add pairs never empty the union, so no ADD re-reports the fd).
- H6: check, `active` take, one-shot deletion, marker and `Arc` clone in one section at all three sites; `event_del`/
  `event_free` wait in `wait_not_running` with the lock released; a callback freeing its own event does not wait and
  runs on its clone; closures are dropped after `state` (also on the `freed` early returns: parameters drop after the
  guard).
- Wake protocol: polling/sleep_until/wake_pending only under `state`; producers wake after unlock; no wake while
  `polling` is false; edge-triggered eventfd never read, waker token skipped; no busy loop (persistent timers re-armed
  past `batch_end`; level MOD only re-queues a still-ready fd).
- Poll take-out/restore and `running_loop`/`loop_thread` reset by `PollGuard` on return and unwind; re-entrant and
  concurrent runs return -1 without touching the Poll.
- No Arc cycle that survives `free` (closures may hold an `ActiveEvent`; `free` takes `events` out and drops them after
  the lock); registries hold no lock while a loop `state` is taken; `epoll_ctl` is the only syscall under `state`.
- Loop-thread contract text on the three loop entries is the r4 H1 wording; event_new/event_base_once closures are the
  only callers of `cb`, reached only through `call`.
- 18 unit tests pin what their names say; the H6 races do reach the turn (25-50 % of rounds run the callback).
