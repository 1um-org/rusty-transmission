# RW-31f S1 code review, round 2 (worker 100-RV6, opus; review only, no code, no build)

Reviewed: `git diff fb84fd42 bb7959c4` on branch C100-RV6 (rebased onto port 34b6d4e3): 02ea2512 "S1 part 1", 62050cf7
"S1 fix", bb7959c4 "S1 part 2". Files: `crates/libtransmission/src/ev_loop.rs` (1613 lines, "ev_loop.rs:N" below),
`timer_ev.rs` (`git diff port bb7959c4`; "timer_ev.rs:N" = bb7959c4 lines), `tests/rw31f_ev_loop_unit.rs` ("unit:N"),
`tests/rw31f_golden.rs`, lib.rs, the record `S1-native.md`, `ci-logs/C100-S1b-*`. Spec in precedence order: D-10607;
`reviews/design-review-addendum.md` (M1-M12, M3 = (a)); `RW-31f-design-addendum-S1S2.md` ("add. N");
`reviews/code-review-S1.md` (K1-K12); design r4. libevent 2.1.12 `event.c` read for 1640-1735, 2051-2109, 2600-2712,
2786-2900; S0 cases `rw31f_loop_cases.rs` L2, L7, F1a, F1g read in full.

## Verdict: ACCEPT

Every K1-K12 and M1-M12 item is resolved in code or, where the spec allows it, in the record. The loop core and the
bridge branches are sound: no safe path reaches a callback after `event_base_free`/`event_free`/a watch drop returned
on another thread, one lock / heap / arming sequence / running slot / Poll / Waker per base, the Poll is restored on
return and unwind, every closure removal is dropped after `state` is released, and no native key reaches libevent.
Q6 holds (timer_ev.rs hunks only inside port 476-1105; 97 and 127 untouched). The cases files are byte-identical and
the libevent instance is unchanged. The findings are test gaps and text: none blocks S1; P1-P3 are to be done in S2 (or
a follow-up commit before S2's gate), P4-P7 when convenient.

Counts: blocker 0, major 0, minor 3, nit 4.

## Findings

### P1 (minor) L7's bug class "once(NULL) is a timer, not an activation" is pinned by no test on the new loop
ev_loop.rs:1537-1546; S0 cases L7 (rw31f_loop_cases.rs:376-396); unit:918-986. The record shows N-L7 (once(NULL) as a
0 ms heap timer) survives all 23 native goldens, and its reason is right (a 0 ms timer armed before the run is due at
the first post-poll `fire`, ev_loop.rs:644, 850). The substitute N-L7b (`EV_TIMEOUT` -> `EV_READ`) is a real instance of
what L7 also pins (`whats == [EV_TIMEOUT]`, the S0 mutation of L7, event.c:2096), so L7 is killed by a distinct N. But
the activation-vs-timer difference is observable on this loop and nothing checks it: (a) a once(NULL) made inside a
callback runs in the same pass as an activation (final drain, ev_loop.rs:662) and one pass later as a timer
(`seq > batch_end`, 850); (b) a once(NULL) made before the run precedes a ready fd event as an activation (snapshot,
655) and follows it as a timer (659). Required: one unit test in rw31f_ev_loop_unit.rs, e.g. "a callback calls
once(NULL); one `EVLOOP_ONCE|EVLOOP_NONBLOCK` run logs both" or "once(NULL) + a ready persistent READ event F; one
`EVLOOP_ONCE` run logs once, F", with N-L7 as its recorded mutation.

### P2 (minor) F1a's bug class (union interest lost) not shown killed by a run
ev_loop.rs:394; record sec. 4 row F1a. N-F1a (`sync_fd` with only the last source's interest) survives the native
goldens because F1a loops until both fired (the write one-shot is deleted at its turn and the union comes back). The
substitute N-F1a3 (a second source of an fd is a second ADD: EEXIST) is a real instance of the per-fd registration
class r4 2.4 / add. 1.1 put into `LoopCore` (two registrations of one fd in one epoll), and F1a catches it at
rw31f_loop_cases.rs:673, so the golden is killed by a distinct N. The text's own class (an inserted direction missing
from the registration) is by inspection killed by `ev_loop_watch_epoll_sequences_match_bridge` (unit:1428: the
IoWatch's READ and WRITE entries share fy, `last()` would log `MOD (false, true)`), but that run was not made (the N
runs used the filter `rw31f_golden::native` only). Required: run N-F1a with the filter `rw31f_golden::ev_loop_unit`
and add the row (or name the test that kills it) to the record.

### P3 (minor) the "no strong handle of the loop in a closure" rule is no longer true
ev_loop.rs:23-24 ("no closure registered on a loop holds a strong handle of that loop"); timer_ev.rs:615 (`native:
Option<Arc<LoopCore>>`). A native `Bridge` holds `Arc<LoopCore>`, so any callback that captures an FdWatch, IoWatch or
EvTimer of the same base holds a strong handle: LoopCore -> events -> closure -> watch -> Bridge -> LoopCore (the M2 and
M4 tests do exactly this, unit:1394-1412, 1448-1464). Not a soundness issue and not a leak on the owner path:
`free()` takes the events out (ev_loop.rs:1039) and drops them after the lock (1049-1050), which breaks the cycle; an
evcompat base that is never freed leaks anyway (LOOPS owns it). Required: reword the rule to what holds ("a closure may
hold a handle of its loop through a bridge watch; `event_base_free` / `EvLoop` drop breaks the cycle by taking the
events out"), and S2 (where `Bridge { core: Arc<LoopCore> }` becomes the only form, add. 1.6) keeps the sentence.

### P4 (nit) the record understates the libevent-path lines touched
S1-native.md sec. 1, timer_ev.rs row: "every libevent-branch line unchanged except the two `poll` Option lines". Also
changed on the libevent path: `native: None` in the libevent `Bridge` literal (timer_ev.rs:678), `token_w: 0` in
`IoWatch::new` (1168), the token pick in `IoWatch::set_armed` (1172, behaviour on libevent unchanged: `self.token`),
and the native key check placed BEFORE the BRIDGES lookup (645-651, M9/M6) rather than after it as add. 1.5 reads. All
are inside 476-1105 and harmless; list them so S2's deletion list matches.

### P5 (nit) M6 refusals partly untested
unit:1213-1223. The doc comment says "that EvTimer's start on the freed core is a no-op", but the test asserts only the
panic of the second `for_base`. `watch_fd` Err and `add_io_watch` None on a freed core (ev_loop.rs:1092-1094,
1112-1114) have no test (they are reachable only through a bridge registered before the free, or through the race
between `loop_of` and BRIDGES in `for_base` 641-655, where a just-freed core gets a native bridge whose calls all
refuse). Suggested: take the core with `loop_of` before the free and assert `heap_len() == 0` after the start, and
`watch_fd(..).is_err()`, `add_io_watch(..).is_none()`.

### P6 (nit) `Bridge::new_native` panics on a failed descriptor dup
timer_ev.rs:696 `core.registry_clone().expect(..)`: an EMFILE in `for_base` panics, for a field that is never used.
The libevent branch has the same `expect` (667), so no regression; M12's other form (`registry: Option`) would avoid
both the extra descriptor and the panic. Leave to S2, which deletes the field.

### P7 (nit) logs predate the rebase
S1-native.md header: "Branch C100-S1 on f118a9f4". The final runs, N runs and unit mutation runs were made before the
rebase onto port 34b6d4e3; the record should name the commit the logs ran on. The COORD's post-batch gate covers the
re-run.

## Checks asked for

### 1. K1-K12, M1-M12
| item | resolved where | evidence |
|---|---|---|
| K1 | `free` sets `freed`, takes events/queue/heap/fds in one section, waits on `idle` (lock released) while `running` is another thread's (ev_loop.rs:1019-1051); `Running::Once` set where an `Activation::Once` is popped (719) | unit:1061, 1069; K1a kills both, K1b only the once test (logs: panics at unit:1050, the committed line) |
| K2 | `removal_wake` (253-259) in `del` 978, `free_event` 988, `set_io_armed(off)` 1147, `remove_watch` 1180; `free` wakes 1035-1043; top of pass `freed` -> -1 (596-599); wake always after unlock | unit:1077, 1105, 1506; K2a, K2a-io, K2b, K2c killed |
| K3 | `for_base` routes native keys to `loop_of`, panics on a dead one before BRIDGES (timer_ev.rs:641-651) | unit:1207 (K3: SIGSEGV in the container when removed), 1217 (M6) |
| K4 | one `LoopCore` per base; bridge methods forward (timer_ev.rs native branches); EvTimer/FdWatch/IoWatch are entries of the one `events` map | unit:1228 (one heap, both orders), 1266 (wake), 1305 (one running slot); K4heap/K4wake/K4wait killed |
| K5 | native adapter re-exports evcompat with no `extern "C"` block (rw31f_golden.rs:51-71) | 23/23 native goldens in each final run |
| K6 | `act_seq` boundary (ev_loop.rs:95-98, 125-128, 646, 704-708) | unit:1149; K6 killed |
| K7 | `catch_unwind` + `fan_out_unwound` (790-793, 818-834): front re-queue with seq 0 (M10), forced MOD of current and remaining fds | unit:161-208; K7 killed (panic at unit:198) |
| K8 | `run_loop` `unsafe fn` (571) with the one-contract note; private steps say "called only from run_loop"; `EvLoop::run` SAFETY and `event_base_new` doc reworded | read |
| K9 | (a) once(NULL/zero) gets fd -1 (1541); (b) fd once with tv -1, in the record's DEV list for S5 | read |
| K10 | each mutation's diff at the top of its log, runs on the committed test file (panic lines match), H6q added | logs read |
| K11 | unit tests by `#[path]` from rw31f_golden.rs, tests/mod.rs line gone; count recorded (43, deviation 3) | diff |
| K12 | "null, or aligned and valid for reads of one timeval" on all three (1450, 1516, 1573) | read |
| M1 | EvTimer entry `what = PERSIST` (1071); `Armed.repeat` alone re-arms | unit:1331; M1 killed |
| M2 | `take_turn` skips lazy deletion for `Kind::Io` (505) | unit:1443; M2add, M2lazy killed |
| M3 | (a): no native `rw31f_migrated`; record counts 23 | record sec. 3 |
| M4 | `set_io_armed` always a forced sync (1146); sync_fd forces for Io (397); test has the two extra steps | unit:1430-1431; M4 killed |
| M5 | own-base free: no wait, -1 next pass | unit:1126; M5 (self-deadlock, watchdog) and K2c killed |
| M6 | every bridge-facing fn refuses on `freed` (1068, 1092, 1112, 1132); dead native key panics also with a registered bridge; `expected = "has no live loop"` | unit:1217 (see P5) |
| M7 | SAFETY of the closure names the `Bridge::arm` condition (timer_ev.rs:730-742, SAFETY at 738); record sec. 6 lists the pre-existing D-685 item | read |
| M8 | (a) DEV sub-item in the record; (b) collected Io entries leave `sources`, then one forced sync (768-776); (c) native IoWatch Drop removes both ids in one `remove_watch` (timer_ev.rs:1196-1198) | read |
| M9 | `loop_of` before BRIDGES; LOOPS comment states the order (ev_loop.rs:64-66) | read |
| M10 | `Turn::Now` through `call` (316-317, 542); front re-queue seq 0 | read |
| M11 | recorded for S5 | record sec. 6 |
| M12 | `registry_clone` doc names the extra descriptor (1217-1221) | read (P6) |

### 2. Soundness of ev_loop.rs and the timer_ev.rs native branches (D-19045, D-685)
- `unsafe fn`s (8: `run_loop`, `EvLoop::run`, evcompat loop/dispatch/loopexit/new/once/add) each carry a `# Safety`
  that is the obligation their body cannot discharge (loop-thread contract, or caller's tv/cb/arg); the two callback
  blocks rely only on those contracts plus the crate's own guarantee that the closure runs only as a turn and that
  `event_free`/`event_base_free` wait for another thread's turn. No obligation is left in a safe fn except the
  pre-existing `Bridge::arm` usize (M7, recorded).
- Safe evcompat fns (`event_base_free`, `event_del`, `event_free`, `event_active`, `event_pending`) and the safe
  bridge API cannot reach UB: keys are registry lookups, never dereferenced; after `free`'s first section no turn can be
  taken (events, queue, heap empty; `new_event`/`push_activation`/`arm_timer`/`watch_fd`/`add_io_watch`/`set_io_armed`
  refuse), and a turn taken before has its marker, so the wait covers it.
- Loop-thread contract: only the loop thread sets `running`; `run_loop` refuses re-entrant and concurrent runs before
  taking the Poll; `call` holds the per-callback mutex only, which nothing else locks.
- Waits: `wait_not_running`, `free`, `remove_watch` all wait on `idle` with `state` released; a wait on the loop thread
  itself never blocks (`t != me`). A wait while the loop polls returns at once (no turn runs), so the K2 wake decided in
  the section and sent after the wait is not lost.
- Wakes: every producer decides under `state` and calls `Waker::wake` after unlocking (push_activation, activate, add,
  del, free_event, arm_timer, set_io_armed, remove_watch, free). An fd ADD/MOD while the loop is in `epoll_wait` needs no
  wake (epoll reports it).
- Locks: LOOPS and EV_KEYS are never held with another lock (the LOOPS guard in `event_base_free`'s let-else is a
  temporary of that statement); `PollGuard` takes `poll` and `state` one after the other; for_base holds BRIDGES only
  across `registry_clone` (a dup). The only syscalls under `state` are `epoll_ctl` and the eventfd-free deregisters.
- Drops: closures leave the maps only in `free_event` (dropped after the wait), `remove_watch` (after the block),
  `free` (after the wait), `watch_fd`'s failure path (after the block), `take_turn` (a taken `Once(None)` or `Exit`:
  nothing to drop). Rejected arguments (`new_event`, `push_activation`, `arm_timer` on a freed core) are parameters,
  dropped after the guard.
- Poll take-out/restore: `PollGuard` restores the Poll and clears `running_loop`, `loop_thread`, `polling`,
  `sleep_until` on return and unwind; `RunGuard` clears `running` and notifies on both. The K7 `catch_unwind` re-raises
  the same payload after re-queuing.
- Arc cycles: see P3 (doc only; broken by `free`).
- EvTimer native closure: captures `timer as usize` only; EvTimer Drop -> `disarm_timer` -> `free_event` waits for
  another thread's turn; a drop from its own callback runs on the `Arc` clone held by `call`. Sound given M7.

### 3. timer_ev.rs libevent path
`git diff port bb7959c4 -- crates/libtransmission/src/timer_ev.rs`: hunks only at port 596-1100, i.e. inside 476-1105;
97 and 127 unchanged. Every native branch is the first statement of its method (`next_id`, `arm`, `disarm`,
`add_source`, `remove_source`, `add_io`, `set_armed`, the three test hooks, `IoWatch::new` after `for_base`,
`registered_for_test`, `Drop for IoWatch`). The libevent path differs only in the lines of P4; its behaviour is
unchanged (the existing bridge tests pass in the three final runs).

### 4. The OWNER's questions
Substitutes (each judged against what the golden pins and its S0 mutation):
- L2: the addendum text (drop `empty &&`) is an equivalent mutant on this loop: `run_active(None)` (ev_loop.rs:662,
  699-740) returns only with the queue empty, and only the loop thread can add to it in between on this path, so `empty`
  is always true there. N-L2b (final drain skipped + ONCE exit ignores the queue) is the bug class L2 pins (ONCE
  returning before the activations made in the pass ran; S0's `done = 1` removal) and kills L2 at its assertion
  `["e1","e2"]` vs `["e1","e2","e3"]`. Accepted.
- L7: N-L7b is a real instance of half of L7 (the `what` assertion; it is L7's own S0 mutation). The text's class
  (once(NULL) delayed as a timer) is not pinned on this loop: P1.
- F1a: N-F1a3 is a real instance of the per-fd registration class that only `LoopCore` has (two registrations of one
  fd in one epoll), caught by F1a's `add == 0`. The text's class (lost interest) is not killed by F1a because F1a waits
  over several passes; by inspection a unit test kills it: P2.
- F1g: N-F1g-full = the text (eager disarm + `event_add` test on `inserted` only) + the third Io rule M2 added (no
  lazy deletion at the turn), i.e. "Ev treated as Io" with all three Io rules, which is what the text meant before M2
  existed. F1g fails with "B pending after its run", the same assertion S0's F1g mutation (event.c:1647-1650, no
  `event_del_nolock_` at the turn) failed. The kill needs both parts (eager disarm alone leaves `add(B)` a no-op on an
  active B; with the `inserted`-only test B is re-inserted and stays so without lazy deletion). Accepted; the text's
  two-part form is caught by F1e-W, F1e-R and F1f, as recorded.
Deviations:
- `include!` of rw31f_loop_cases.rs: accepted. The cases files are byte-identical (`git diff fb84fd42 bb7959c4` on
  rw31f_loop_cases.rs, rw31f_thread_cases.rs, rw31f_migrated.rs, tests/mod.rs is empty); rw31f_golden.rs is only
  appended to (no removed line), so the libevent instance (lines 1-42) is unchanged. The cases file has no inner
  attributes, `super::ev` resolves to `native::ev`, panic locations keep the cases file's lines (the N logs show
  `rw31f_loop_cases.rs:238`, `:391`, `:673`, ...). The reason given (rustc resolving `..` through a non-existent
  directory for `#[path]` in nested inline modules) is correct.
- add_io/remove_io without a native branch: accepted. The only caller of `Bridge::add_io` is `IoWatch::new`
  (timer_ev.rs:1167), reached only after the native return at 1163-1166; the only caller of `remove_io` is `Drop for
  IoWatch` (1199), reached only after the native return at 1196-1198 (grep of crates/libtransmission/src). `add_io`
  itself also returns Err on a native bridge (888-892), and `remove_io`'s body `remove_source` has its own native
  branch. No native key or native token reaches libevent's `ev_ctl`/`event_new`; `Drop for Bridge` -> `free_events`
  works on null pointers (no-op), `dispatch_ready` returns on `poll == None`, and `on_poll`/`on_timeout`/`fire`/
  `rearm_timer_event`/`wait_not_running` are reachable only from the libevent events a native bridge never creates.

### 5. Tests and logs
- Final runs: 3 x `438 passed; 0 failed; 7 ignored` of 445 (ci-logs/C100-S1b-final-run1..3.log; 436/436/431 s); the 7
  ignored are the existing `DISABLED_` lpd/timer/watchdir tests. In run 1: 50 libevent rw31f + 23
  `native::loop_cases` + 34 `ev_loop_unit` = 107. Credible.
- Native goldens 23/23; N runs: 19 texts kill, 4 substitutes kill (judged above). Each log has the applied diff at
  its top, the command, the failing assertion at a line of the committed file, and the runner reverts and checks the
  tree clean.
- New-test mutations 22/22 (record sec. 4): every log read shows the named test failing (K3 by SIGSEGV in the container,
  M5 by the watchdog), and K1b kills only the once test, as specified.
- Test quality: each new test pins what its name says and is bounded by a watchdog. Gaps: P1, P2, P5. The K7 extension
  relies on epoll reporting x before y (registration order), which holds on Linux; acceptable.

### 6. Unsafe per file
ci-logs/C100-S1b-count-unsafe.log vs -before: ev_loop.rs 10 -> 11 (= add. 8: 6 evcompat `unsafe fn` + `EvLoop::run` +
`run_loop` + 2 callback blocks + the alias), timer_ev.rs 9 -> 10 (the EvTimer closure block, add. 8 S1), unit tests 36
-> 43 (addendum estimate 15-20; deviation 3, accepted: existing part-1 tests are not rewritten, the +7 are the helpers
and the K1/K7 additions, each with SAFETY), rw31f_golden.rs 0. TOTAL 2004 -> 2013; every `unsafe` has its SAFETY line.
Nothing new is hidden in a safe helper.
