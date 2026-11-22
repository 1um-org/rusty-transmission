# RW-31f design addendum S1/S2: design review (worker 100-RV5, opus; review only, no code, no build)

Reviewed: `docs/audit/batches/C100/RW-31f-design-addendum-S1S2.md` (5a6e7001, "addendum" below, "add. N" = its sec. N)
against the S1 code review `reviews/code-review-S1.md` (K1-K12), design r4 `RW-31f-design.md`, D-10600..D-10606
(DECISIONS.md:1016-1022). Code read: `git show C100-S1:crates/libtransmission/src/ev_loop.rs` (d29cd65f; "ev_loop.rs:N"),
`git show C100-S1:.../tests/rw31f_ev_loop_unit.rs`, the bridge `crates/libtransmission/src/timer_ev.rs` (this branch;
"timer_ev.rs:N"), the S0 adapter and cases `git show C100-S0:.../tests/rw31f_golden.rs`, `rw31f_loop_cases.rs`,
`rw31f_migrated.rs` (d20943fa), `rpc_conn.rs:29, 281-300`, `tests/rw31c_bridge_io.rs:95-150`, `tests/timer_test.rs:1050-1060`.
libevent 2.1.12 `event.c` 840-925 (base free), 1640-1735 (process_active, current_event), 2025-2037 (once_cb),
2836-2900 (del_nolock_), `evmap.c` 340, 407.

## Verdict: ACCEPT WITH CHANGES

K1-K5 are answered soundly in principle and option (b) is the better merge: one `LoopCore` per native base, the bridge
a forwarding shell, the libevent path untouched in S1, S2 a deletion. Q6 holds. The unsafe arithmetic checks out.
Four majors must be fixed in the addendum before the fixer starts, because a fixer who follows the text as written
builds them in: a repeating EvTimer fires only once (M1); the Io "arm while active" rule is undone by the lazy one-shot
deletion in `take_turn` (M2); the native instance of `rw31f_migrated.rs` does not compile at S1 part 2, so "40 of 50"
cannot hold (M3); the epoll-sequence test does not kill its named mutation (M4). None needs a new design direction.

Counts: blocker 0, major 4, minor 5, nit 3.

## Findings

### M1 (major) EvTimer entry `what 0` + lazy deletion in `take_turn`: a repeating EvTimer fires once
Evidence: add. 1.3 "EvTimer = an Ev entry with no fd part (`fd -1, what 0`) ... armed with an explicit `repeat`" and
"`fire` (ev_loop.rs:658-701) already has the bridge's rules". In `fire`, a repeating entry is re-armed first
(ev_loop.rs:675-681 `st.arm_at(id, next, Some(every))`), then `take_turn` runs (692); `take_turn` reads
`persistent = what & PERSIST != 0` (147-149, 404) and for a non-persistent entry does `st.armed.remove(&id)` (406-409).
With `what 0` that removes the re-arm `fire` just made: the next heap entry is stale (`next_deadline`/`fire` skip it,
204-211, 665-667) and the timer stops after its first callback. Today's bridge keeps re-arming (timer_ev.rs:739-747,
no deletion step). No sec. 7.1 test has a repeating EvTimer on a native base; it would show only at S2 (timer_test).
Required: the EvTimer entry is `what = PERSIST` (the `Armed.repeat` set by `arm_timer` then alone decides re-arming,
as for an evcompat persistent timeout, ev_loop.rs:780-782), or `take_turn` skips the lazy deletion for entries made by
`arm_timer`; say which in add. 1.3. Add a unit test at S1 p2 (a repeating 20 ms EvTimer on a native base runs >= 3
times within a bound) with the mutation "EvTimer entry `what 0`".

### M2 (major) Io rule 2 is undone by `take_turn`'s lazy deletion; the Io turn rule is missing
Evidence: add. 1.3 Io rule 1 disarms eagerly in step 1 (`inserted = false`), rule 2 lets a sibling re-insert an
active direction ("runs at its turn and stays armed", today timer_ev.rs:846-851 with `run_io` 969-1003, which never
touches `armed`). But the turn of an Io entry goes through `take_turn` (add. 1.3 "callbacks run as turns of the one
loop (`take_turn`/`call`)"), whose non-persistent branch calls `remove_fd(id)` (ev_loop.rs:406-408): the re-inserted
direction is deleted at its own turn and does not stay armed. The rule list says nothing about this, so the design
is not complete for the fixer (the test `ev_loop_io_watch_rearm_while_active_runs_and_stays_armed` would fail).
Required: add an Io rule "an Io turn does no lazy deletion (step 1 already disarmed it): `take_turn` for `Kind::Io`
clears `active`, sets the marker and clones, nothing else". Add the mutation "lazy deletion applied to Io" to that
test's row (it should kill it as well as the listed one).

### M3 (major) the native instance of `rw31f_migrated.rs` does not compile at S1 part 2; "40 of 50" does not hold
Evidence: `rw31f_migrated.rs` `mod link` (C100-S0, 1649-1745) takes `event_base_new` from `rw31f_golden::ev` and calls
`HttpServer::start(&host, base, listener)`; `HttpServer::start` takes `base: *mut tr_libevent_sys::event_base`
(rpc_conn.rs:29, 281-284), and r4's change table flips rpc_conn.rs:29 only at S2 (RW-31f-design.md:165). In the native
instance (add. 5) `base` is `*mut evcompat::event_base`, a distinct struct (ev_loop.rs:971-975): E0308, and the cases
file must stay byte-identical, so no cast can be added there. The `#[path]` include cannot leave `mod link` out.
Add. 4 even lists `evhttp_new_succeeds` among the native goldens S1 p2 needs.
Required: pick one and restate the counts in add. 5 / 7.2: (a) native `rw31f_migrated` instance only at S2 (S1 p2
then runs 23 natively: L 14 + F 9; R1-R15 and link move to S2 with the T tests), or (b) make the evcompat opaque
types re-exports of the tr-libevent-sys opaque types during S1 (keys stay never-dereferenced; S2 gives evcompat its
own types with the import flips; the adapter casts in add. 5 then go away), stating the K3 consequence (type-level
separation lost until S2; the G9 guard carries it), or (c) another form that keeps the cases files byte-identical.
The "40 of 50" in add. 5, 7.2 step 3 and the D-10600 Q4 evidence plan follow the choice.

### M4 (major) the epoll-sequence test does not kill "Io rule 4 (force) dropped"; rules 2 and 4 contradict
Evidence: add. 1.3 rule 2 says arming an inserted direction is "a no-op only when already inserted"; rule 4 says the
sequence is today's, "MOD at every `set_armed`". Today `set_armed` always ends in `sync_io` (timer_ev.rs:856), which
MODs whenever registered and something stays armed (866): arming an armed direction is a MOD, and disarming a
not-armed direction beside an armed one is a MOD too (`rw31c_bridge_io.rs:144-146` exercises that state). In
`LoopCore`, `insert_fd` is not reached for an inserted entry and `remove_fd` returns early for a not-inserted one
(ev_loop.rs:378-380), so neither makes a call. Test (ii) of `ev_loop_watch_epoll_sequences_match_bridge` (arm READ,
fire, re-arm READ+WRITE, disarm WRITE, drop) changes the union at every step (ADD, DEL, ADD, MOD, MOD, DEL), so
`force = false` gives the same log and the named mutation survives.
Required: state that `set_io_armed` always ends in `sync_fd(fd, true)` (on: also when already inserted, arm sequence
kept; off: also when not inserted), and add two steps to (ii): `set_armed(READ, true)` while READ is armed (today: MOD),
`set_armed(WRITE, false)` while WRITE is not armed and READ is (today: MOD). The mutation then kills.

### M5 (minor) no test pins the same-thread path of `event_base_free` (callback frees its own base)
Evidence: add. 2 step 4 (no wait on the loop thread; the loop returns -1 at the top of the next pass, add. 3). The
sec. 7.1 K1/K2 tests all free from another thread; the S1 unit tests (rw31f_ev_loop_unit.rs fns 126-873) and the S0
cases have no callback that frees its own base. The mutation "free waits regardless of thread" (a self-deadlock) and
M-K2c on this path are not killed by any named test.
Required: add `ev_loop_callback_frees_its_own_base_returns_minus_one` (an `event_new` callback calls `event_base_free`
on its base, then `event_free` on itself; the loop returns -1 within a bound under the watchdog) with those two
mutations.

### M6 (minor) K3: a dead native key can still reach a registered bridge; bridge API on a freed core is unspecified
Evidence: add. 1.5 `for_base` does the BRIDGES lookup first (timer_ev.rs:638-640, unchanged) and only on a miss looks at
`loop_of`. While any EvTimer/FdWatch/IoWatch of a freed native base is alive, its Weak upgrades and `for_base(dead
key)` returns that bridge on a freed core instead of panicking (add. 4 says "panics on a dead one"). Not unsound (the
core is freed, keys are never reused), but then `arm_timer`, `watch_fd`, `add_io_watch`, `set_io_armed` run on a freed
core, and add. 1.4 does not say what they do (`new_event` refuses on `freed`, ev_loop.rs:744-748, but `arm_timer`
"creates entry `id` when absent", `add_io_watch` is infallible and increments `io_watches`, `set_io_armed` would ADD
the fd to the dead core's epoll). The K3 test uses bare `#[should_panic]`, which any panic satisfies.
Required: every bridge-facing fn refuses on `freed` (`watch_fd` Err, `add_io_watch` -> `IoWatch::new` None,
`arm_timer`/`set_io_armed` no-op, no epoll call); either the native `for_base` checks `loop_of` also on a registry hit
(one rule: dead native key = panic) or add. 4 states the registered-bridge exception; `#[should_panic(expected = "has
no live loop")]`.

### M7 (minor) D-685: the EvTimer closure's guarantee does rest on a caller
Evidence: add. 1.4 "the guarantee is the crate's own `LoopCore` code, not an obligation on any caller". The closure
dereferences `timer`, which reaches it through the safe `pub(crate) Bridge::arm(id, timer: usize, ..)`
(timer_ev.rs:686, called from EvTimer::start 212): its soundness needs that `timer` is the root pointer of the EvTimer
whose Drop disarms `id`, an obligation on `arm`'s caller. It is pre-existing (today's SAFETY at timer_ev.rs:758 relies
on the same thing), so not introduced by the addendum, but the sentence is not accurate.
Required: the closure's SAFETY text names that condition ("`timer` is the root pointer passed by EvTimer::start for
its own id; EvTimer Drop calls `disarm_timer(id)`, which ..."), and the S1 record lists `Bridge::arm`'s usize parameter
as a pre-existing D-685 item (or narrows it, e.g. `arm` takes the pointer from `&EvTimer`); no count change.

### M8 (minor) Io details that are not "today's bridge" or not specified
Evidence: (a) fan-out step 1 collects only `arm_seq <= fan_seq` (ev_loop.rs:619); add. 1.3 applies it to Io entries
too, while today's bridge fires any armed direction of a reported token (timer_ev.rs:933, no bound). The LoopCore form
is libevent's (activation happens in dispatch, before any callback), but add. 1.3 says each Io rule reproduces today's
bridge. (b) Rule 1 sets `inserted = false` on collected Io entries and makes ONE `sync_fd`, but does not say they leave
`FdEntry.sources`; if they stay, a re-arm `insert_fd` pushes the id a second time (ev_loop.rs:366); if `remove_fd` is
used per entry, it makes two calls with `force = false`. (c) `remove_io(token)`/`IoWatch` Drop (timer_ev.rs:873,
1101-1104) carry one id; the native form needs both (`token`, `token_w`).
Required: (a) record the bound as a DEV timer_ev.007 sub-item (or drop it for Io, then say so); (b) "collected Io
entries get `inserted = false` and are removed from `sources`, then one `sync_fd(fd, true)`"; (c) name the signature
change of `remove_io` (or the IoWatch Drop body) in add. 1.5.

### M9 (minor) lock order BRIDGES -> LOOPS contradicts the registry comment
Evidence: add. 1.5 `for_base` calls `ev_loop::loop_of(key)` inside the BRIDGES section (timer_ev.rs:637-640 holds
`all` to the end); ev_loop.rs:63-64 says of LOOPS "No other lock is held while this one is". No inversion exists today
(nothing takes BRIDGES under LOOPS), but the stated invariant becomes false.
Required: call `loop_of` before taking BRIDGES (or after dropping it), or rewrite the ev_loop.rs comment as the order
BRIDGES -> LOOPS.

### M10 (nit) `Activation::Once` and the RunGuard
Add. 2 step 1 "the callback runs under the existing `RunGuard`": the Once path does not go through `call`
(ev_loop.rs:597-600 `Err(f) => f()`). Say "routed through `call` (a `Turn` variant) so the RunGuard clears the marker on
return and unwind". Likewise K6/K7: say which `act_seq` a front re-queued entry gets (any value <= the current
`act_seq` keeps the boundary rule).

### M11 (nit) stale comment outside the granted lines after S2
timer_ev.rs:332 "[no-equivalent: the bridge calls handleTimer directly when a deadline expires, see Bridge::fire]":
add. 1.6 deletes `fire`, and 332 is outside 97, 127, 476-1105. Either ask for 332 (comment only) in the acceptance
ruling or let S5 record the stale reference.

### M12 (nit) sec. 1.5 wording
"No extra epoll fd per native base": a `try_clone` of the registry `dup`s the epoll descriptor (one more descriptor,
same epoll instance). Say so, or make `Bridge.registry` an `Option` for the native bridge.

## Checks asked for

1. K1-K5. K1: `free` sets `freed` and empties events, queue, heap and fds in one section, then waits on `idle` with no
   lock held (Condvar) while `running` is another thread's; every turn starts in a section that finds its entry or pops
   it (H6), so no new turn starts after that section, and the marker of an earlier one is visible; `event_free` after
   `event_base_free` is a registry miss, so `arg` may be freed. No registry lock is held across the wait (LOOPS guard
   is a temporary of the let-else, EV_KEYS is taken after). Same thread: no wait (K1 step 4; M5 for the test). A
   cross-base wait cycle is possible only as with libevent's own autoblocking `event_del` and is put into the doc text.
   Once callbacks get the marker (M10 wording). K2: the removal wake mirrors event.c:2859-2878 for an inserted fd
   part; libevent also notifies on any backend change (evmap.c:340, 407, `res == 1`), which on epoll only causes a
   spurious wake, so the narrower condition is fine; timer-only removal does not wake, as event.c:2843-2850; `free`
   wakes; -1 at the top on a freed base is consistent with the entry check (ev_loop.rs:446). K3: sound with M6. K5:
   the adapter-only form is right (local `extern "C"` items shadow the glob, as K5 says); the `#[path]` paths for
   inline modules of a non-mod-rs file are right; blocked at S1 p2 by M3.
2. K4. The native branch at the top of `next_id`, `arm`, `disarm`, `add_source`, `remove_source`, `add_io`,
   `set_armed`, `remove_io`, the three test hooks and `registered_for_test` covers every bridge method reachable on a
   native bridge (`lookup`, `fire`, `on_timeout`, `on_poll`, `dispatch_ready`, `run_io`, `rearm_timer_event` are reached
   only from the two libevent events, which a native bridge does not have). Drop paths: EvTimer Drop/stop ->
   `disarm_timer` (waits), FdWatch/IoWatch Drop -> `remove_watch` (each `free_event` waits for its own id; one callback
   at a time, so the sequential waits cover both directions), `Drop for Bridge` -> `free_events` on null pointers
   (`EvOwned` holds `Option<NonNull>`, utils_ev.rs:104, 146: no-op), EvLoop/ActiveEvent as S1. Closures dropped after
   unlock. Wake: `arm_timer` takes the producer step. timer_test.rs:1050-1060 holds with the compaction in `delete`.
   DEV timer_ev.007 rules: complete with M2, M4, M8. S2 is then a deletion (the native branch becomes the body;
   `for_base`'s behaviour change and the `release_base` removal are named in add. 1.6).
3. Q6 holds: ev_loop.rs code is new S1 code; the bridge's libevent machinery is deleted, not moved; timer_ev.rs changes
   at 97, 127, 476-1105 only (plus M11's comment, which is not code).
4. Minors: K6 (sequence boundary), K7 (front re-queue + MOD of the remaining ready fds; matches libevent's order, the
   collected fd events precede activations made by callbacks), K8 (`run_loop` unsafe, private steps safe with the
   one-contract line, a COORD-recorded form), K9 (a) fixed per event.c:2074, (b) DEV row, K10, K11, K12: reasonable.
5. Tests: the K1 (M-K1a, M-K1b), K2 (M-K2a/b/c), K3, K6, K7 and K4 timer tests each pin their behaviour and have a
   killing mutation (the two-heap mutation is killed by the "both orders" form). Exceptions: M4 (survives), M1 and M5
   (missing tests), M3 (the native count). 23 N mutations: count and mapping right (L 14 + F 9); T tests at S2 honest.
6. Unsafe: ev_loop.rs 11 = 7 `unsafe fn` (6 evcompat + `EvLoop::run`) + 2 C-callback blocks + alias + `run_loop` (10
   measured at part 1 + K8); timer_ev.rs 9 -> 10 (S1) -> 6 (S2: 509, 658, 759, 1020 go; 141, 338, 411, 430, 436 and
   the closure stay), as r4's 6; production S1 +12, S2 -25, then r4's S4a-d: +12 -25 -9 -2 -6 -7 = -37. Nothing new is
   hidden in a safe helper; the one pre-existing item is M7.
