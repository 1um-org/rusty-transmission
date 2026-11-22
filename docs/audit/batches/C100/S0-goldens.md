# RW-31f S0: golden tests on the old driver (C100, workers 100-S0, 100-S0b and 100-S0c)

Base: branch C100-S0 on 482a2245 (port 94df0eef plus the design commits; code = C97 d7419826). Spec: RW-31f-design.md
r2 sec. 3.2-3.4 and Appendix A, reviews/design-review-2.md (G4, G7), OWNER rulings D-10600 (Q3: link.rs migration) and
D-10602 (evbuffer_round_trip). S0 (f56272b1, worker 100-S0): L1-L10, T1-T9, link. S0b (worker 100-S0b): brought up to r2
and review 2: new L5b, L11, L12, L13, F1a-F1d, F1f, T11, R1-R15; changed L7 (zero tv, `what`), T11 bound (finding 6); new
mutations for L6, L7, L10, T2, T6, T9; link tests moved into rw31f_migrated.rs. Where r2 and review 2 differ, review 2
is followed (noted per row; a designer writes r3 in parallel).
S0c (worker 100-S0c, on S0b e815cbaa): brought up to the accepted design r4 (Appendix B r3, Appendix C r4): new F1e-W,
F1e-R, F1g (the G5 same-fd re-add golden), F1h; the SAFETY note of the `run` helper reworded to the r4 loop-thread
contract (H5); L5's r3 mutation (event.c:2076-2081) run and recorded beside S0's; the new-loop mutation (N) of every
golden recorded as "to run at S1" (sec. "New-loop mutations"). L13 and F1f (S0b) are r3's rows, reconciled below
(finding 9), not duplicated. Tests 46 -> 50.

## Files
| file | what |
|---|---|
| crates/libtransmission/src/tests/rw31f_golden.rs | S0 instance (adapter `mod ev`): `pub(crate) use tr_libevent_sys::*` + the three subset functions tr-libevent-sys does not bind (`event_pending`, `event_base_got_exit`, `event_base_got_break`, plain `extern "C"` declarations of the same static libevent) + `watch_read(base, fd, cb)` (FdWatch) and `timer_maker(base)` (EvTimerMaker); includes the two cases files by `#[path]` (`loop_cases` is `pub(crate)`: rw31f_migrated uses its watchdog). S1 adds a second adapter on evcompat; S2 flips this import line. |
| crates/libtransmission/src/tests/rw31f_loop_cases.rs | L1-L13 (with L5b), F1a-F1h (F1e as F1e-W and F1e-R; libevent subset through `super::ev`), plus the harness (`watchdog`, `deadline_ms`, `k` now `pub(crate)`; `wait_until`, `pair`, `drain`) |
| crates/libtransmission/src/tests/rw31f_thread_cases.rs | T1-T9, T11 (tr_session_thread, EvTimerMaker, FdWatch); names no libevent item |
| crates/libtransmission/src/tests/rw31f_migrated.rs | (was rw31f_link.rs, `git mv`) `mod regress` R1-R15 (sec. 3.3) and `mod link` (the two link.rs tests, sec. 3.4), both on the names of `rw31f_golden::ev` (they flip with it) |
| crates/libtransmission/src/tests/mod.rs | line 450 `pub mod rw31f_link;` -> `pub mod rw31f_migrated;` (after 448, D-647 grant). No other line changed. |

Every case runs on its own thread under `watchdog(name, limit, case)`: a case that hangs fails its test at `limit`
(L/F/R: 10 s x k, T: 20 s x k, T5: 8 s x k + 5 s, T11: 120 s x k) and its thread is left behind, so the run goes on. All
bounds scale with `test_deadline_scale()` (k).

### Changed lines of existing tests (S0b; none removed or weakened)
| test | change | reason |
|---|---|---|
| harness `Ctx`/`ctx`/`on_ctx` | field `whats` added; `on_ctx` records its `what` | L7 r2 assertion `what == EV_TIMEOUT` |
| harness `once_now` | body calls the new `once_tv(base, c, None)` (same call: NULL tv) | zero-tv once of L7 |
| harness `k`, `deadline_ms`, `watchdog` | `pub(super)` -> `pub(crate)` | used by rw31f_migrated.rs |
| L7 | + a zero-tv once (`cz`), log `["once"]` -> `["once", "zero"]` (both asserts), + two `whats == [EV_TIMEOUT]` asserts | r2 sec. 3.2 L7 (stronger) |
| evbuffer_round_trip, evhttp_new_succeeds | moved into `mod link` of rw31f_migrated.rs, bodies byte-identical; + D-10602 note above evbuffer_round_trip | design sec. 3.4, D-10602 |
L1-L6, L8-L10, T1-T9 bodies unchanged (L5 and T8 kept in the S0 form, findings 1 and 2).

### Changed lines of existing code (S0c; no test body changed, none removed or weakened)
| place | change | reason |
|---|---|---|
| rw31f_loop_cases.rs header comment (lines 1-2) | "L1-L13 and F1a-F1d, F1f ... sec. 3.2 r2 and reviews/design-review-2.md G4, G7" -> "L1-L13 and F1a-F1h ... sec. 3.2 r4, Appendices B and C" | the file's case list |
| harness `run` (rw31f_loop_cases.rs:130-137) | SAFETY note: `base is the case's live base.` -> the same plus the r4 loop-thread contract (every callback registered on base may be run on the calling thread, what they capture; no other thread runs base at the same time: one thread per case, the case thread or its one looper); no code change | design r4 Appendix C row "rw31f `run` helper", H5 |
| harness `pending` (new, after `free_event`) | `event_pending(ev, what, NULL)` wrapper, one unsafe block with SAFETY | F1g |
F1e-W, F1e-R, F1g, F1h are appended at the end of rw31f_loop_cases.rs. rw31f_golden.rs, rw31f_thread_cases.rs,
rw31f_migrated.rs, tests/mod.rs: unchanged in S0c.

L9 is a move (D-10600 Q3, r2 Appendix A): `on_timer` from crates/tr-libevent-sys/tests/link.rs:4-6 and the body of
`zero_timeout_timer_fires_once` from link.rs:25-52; body diff = empty except the one SAFETY line above `unsafe {`
(count-unsafe rule). link.rs itself is unchanged (it goes with the crate in S3).

## Runs on the base (command: `scripts/dev.sh cargo test -p libtransmission --lib rw31f`, Linux container, k=1)
| run | log | result | note |
|---|---|---|---|
| S0 1-9 | ci-logs/C100-S0-base-run1..9.log | 21/21 ok each | S0 set |
| S0b pre 1-3 | ci-logs/C100-S0b-base-run1..3.log | 46/46, 45/46 (T11), 46/46 | T11 with the r2 bound 50 ms x k per round: round 1903 63 ms late, host load 18 (finding 6) |
| S0b final 1-3 | ci-logs/C100-S0b-final-run1..3.log | 46/46 ok each, consecutive | final tests (`-- --nocapture`): T8 20th fire 1019.3 / 1019.4 / 1018.4 ms; T9 worst 0.67 / 0.77 / 0.20 ms; T11 worst 86.7 / 11.6 / 130.3 ms (1, 0, 1 rounds over 50 ms); load 3.6-4.0 |
| T11 alone | ci-logs/C100-S0b-T11-alone.log | ok | worst 7.3 ms, 0 rounds over 50 ms (no other test running) |
| S0c base 1-3 | ci-logs/C100-S0c-base-run1..3.log | 50/50 ok each | before `cargo fmt` (two asserts re-wrapped, no other change) |
| S0c final 1-3 | ci-logs/C100-S0c-final-run1..3.log | 50/50 ok each, consecutive | final code (after fmt); run 1 rebuilt libtransmission, no warnings |
Build: ci-logs/C100-S0b-build.log (no warnings); S0c: the build is in C100-S0c-base-run1.log and C100-S0c-final-run1.log.

## Mutation proof
Each mutation applied alone in the worktree, the rw31f filter run, reverted; after each revert event.c and evmap.c were
compared with `cmp` to the main checkout's upstream copy and the Rust files shown clean by `git diff --stat` (printed by
ci-logs/C100-S0b-mrun.sh). The exact text of every S0b mutation: ci-logs/C100-S0b-mutations.py (`M`). libevent:
upstream/third-party/libevent (2.1.12) as built by crates/tr-libevent-sys/build.rs (each log shows `Compiling
tr-libevent-sys`). All runs inside the Linux container (scripts/dev.sh).

| id | golden test | mutation (distinct per golden) | result | log |
|---|---|---|---|---|
| L1 | l1_nonblock_returns_1_when_empty_and_0_with_a_pending_timer | event.c:1984 `retval = 1` -> `retval = 0` | killed (S0) | C100-S0-mut-L1.log |
| L2 | l2_once_nonblock_runs_all_active_and_newly_activated_then_returns | event.c:2005-2012 ONCE and NONBLOCK `done = 1` removed | killed (S0, watchdog 10 s) | C100-S0-mut-L2.log |
| L3 | l3_active_callbacks_run_in_activation_order | event.c:3393 `TAILQ_INSERT_TAIL` -> `TAILQ_INSERT_HEAD` | killed (S0) | C100-S0-mut-L3.log |
| L4 | l4_ready_fd_runs_before_expired_timer_in_one_pass | event.c:2003 `timeout_process` moved above :1992 dispatch | killed (S0) | C100-S0-mut-L4.log |
| L5 | l5_loopexit_in_callback_completes_the_pass_then_returns | event.c:1833 `event_gotterm = 1` -> `event_break = 1` (S0's, kept as L5's own). S0c also ran r3's text: event.c:2076-2081 `activate = 1` removed (the NULL-tv exit event is never inserted) | killed (S0). r3 mutation (S0c): killed by the watchdog as r3 says ("L5 did not end within 10s", alone with `--exact`); the whole-filter run: L5, L5b, L6, L7, L11, L12 FAILED, then SIGSEGV in the container (left-behind loop threads) | C100-S0-mut-L5.log; C100-S0c-mut-L5r3.log, C100-S0c-mut-L5r3-all.log |
| L5b | l5b_loopexit_in_timer_callback_completes_the_batch_then_returns | event.c:1736 `if (base->event_break)` -> `if (base->event_break \|\| base->event_gotterm)` (drain stops at the exit; r2's "gotterm check after dispatch" leaves the fd active but not run, so L5b's assertions cannot see it) | killed (`[t1,t2,t3]` vs `[t1,t2,t3,D]`; also L5) | C100-S0b-mut-L5b.log |
| L6 | l6_loopexit_from_another_thread_ends_a_blocked_loop | event.c:3030-3031 notify in `event_callback_activate_nolock_` removed (r2) | killed ("did not end within 1 s x k of loopexit"; also T1-T9 by watchdog) | C100-S0b-mut-L6.log |
| L7 | l7_event_base_once_with_null_tv_runs_once_in_the_first_pass | event.c:2096 `EV_TIMEOUT` -> `EV_READ` (r2) | killed (`whats [2]` vs `[1]`; also R4) | C100-S0b-mut-L7.log |
| L8 | l8_loop_0_exits_when_empty_after_the_last_timer | event.c:1981 `0==` -> `0!=` | killed (S0; that run ended by SIGABRT in the container, see S0) | C100-S0-mut-L8.log |
| L9 | l9_zero_timeout_timer_fires_once | event.c:3181 `timeout_process` returns at entry | killed (S0) | C100-S0-mut-L9.log |
| L10 | l10_event_del_from_another_thread_waits_for_the_running_callback | event.c:2789 `EVENT_DEL_AUTOBLOCK` -> `EVENT_DEL_NOBLOCK` (r2) | killed; the run then ended by SIGSEGV inside the container (the case frees the event under the running callback once event_del no longer waits) | C100-S0b-mut-L10.log |
| L11 | l11_loopexit_before_the_loop_is_honoured | event.c:2061 after the null-base check `if (!base->running_loop) return 0;` (r2) | killed ("did not end within 1 s x k: the loopexit made before it was lost", alone with `--exact`); the whole-filter run: L11 and L7 FAILED, then SIGSEGV in the container (left-behind loop thread) | C100-S0b-mut-L11.log, C100-S0b-mut-L11-all.log |
| L12 | l12_socket_wake_does_not_fire_a_timer_early | timer_ev.rs:889-891 `on_poll` calls `bridge.fire()` after `dispatch_ready`, and :721 `due_by = now + 30 ms` (review 2 G7; r2's :731-only mutation cannot reach `fire` on the old code) | killed ("the timer fired early, after 27.3 ms"; also T8) | C100-S0b-mut-L12.log |
| L13 | l13_activation_made_before_the_pass_runs_before_a_ready_fd | evmap.c:434-436 `evmap_io_active_`: each fd activation moved to the head of the active queue (review 2 G4) | killed (`["A","C"]`; also F1b, F1f) | C100-S0b-mut-L13.log |
| F1a | f1a_read_watch_and_write_event_on_one_fd_both_fire | timer_ev.rs:780 the FdWatch registration skipped (`Ok(())`) (r2) | killed ("not both fired: [write]"; also F1d, L12, T7) | C100-S0b-mut-F1a.log |
| F1b | f1b_two_read_events_on_one_fd_run_newest_first | evmap.c:346 `LIST_INSERT_HEAD` -> insert at the tail (r2) | killed (`["r1","r2"]`; also F1f) | C100-S0b-mut-F1b.log |
| F1c | f1c_del_of_one_event_keeps_the_other_on_the_fd | evmap.c `evmap_io_del_`: `res = old` before `if (res)` (the fd leaves epoll whatever remains; r2 wrote `res = 1`, which is EV_TIMEOUT and would delete nothing) | killed ("the READ event did not fire after the del of the WRITE one"; also R7) | C100-S0b-mut-F1c.log |
| F1d | f1d_dropping_one_watcher_keeps_the_other_on_the_fd | timer_ev.rs:807 `remove_source`: after the deregister, `/dev/null` is `dup2`'d over the source's fd (the dropped watch takes the fd from its other users). r2's "deregister every fd" cannot kill on the old code (the watch and the event are in two epolls) | killed ("the event stopped with the dropped watch") | C100-S0b-mut-F1d.log |
| F1e-W | f1e_w_persistent_write_event_runs_in_every_pass_while_writable | epoll.c:284-285 (`epoll_apply_one_change`): `if (events & EPOLLOUT) events \|= EPOLLET;` added (edge-triggered write whenever the write interest is set; r4 Appendix C) | killed (`["W"]` vs 5 x `"W"`; nothing else) | C100-S0c-mut-F1e-W.log |
| F1e-R | f1e_r_persistent_read_event_runs_in_every_pass_while_data_is_left | epoll.c:284-285: `if (events & EPOLLIN) events \|= EPOLLET;` added (edge-triggered read registration, r4 H4) | killed (`["R"]` vs 5 x `"R"`; also F1f, F1h, and R1 by its watchdog) | C100-S0c-mut-F1e-R.log |
| F1f | f1f_event_added_during_a_pass_runs_in_the_next_pass | event.c:2650 `event_add_nolock_`: an fd READ event added on the loop thread while the loop runs is activated at once (review 2 G4: "late source runs in this pass") | killed (`["C","A","R"]`; also R9, R15) | C100-S0b-mut-F1f.log |
| F1g | f1g_one_shot_sibling_re_added_mid_dispatch_runs_once_and_is_not_pending | event.c:1647-1650 (`event_process_active_single_queue`): a non-persistent event only leaves the active queue (`event_queue_remove_active`) instead of `event_del_nolock_` (r3 G5) | killed ("B pending after its run", `event_pending` 2 vs 0, alone with `--exact`); the whole-filter run: F1g FAILED, then SIGSEGV in the container (the migrated one-shot tests free events left inserted) | C100-S0c-mut-F1g.log, C100-S0c-mut-F1g-all.log |
| F1h | f1h_ready_fd_with_all_events_re_added_in_the_pass_is_served_in_the_next_pass | own: event.c:2854 (`event_del_nolock_`): a persistent fd event is not taken off the active queue (`EVLIST_ACTIVE && !(EV_PERSIST && fd >= 0)`), so C's del/add leaves A2, A queued and they run in pass 1. r4's text (EPOLLET on the read registration, epoll.c:284-285) is F1e-R's mutation; its run kills F1h too (pass 2 `["C"]` vs `["C","A2","A"]`) | own: killed (pass 1 `["C","A2","A"]` vs `["C"]`; nothing else). r4 text: killed (C100-S0c-mut-F1e-R.log) | C100-S0c-mut-F1h.log |
| T1 | t1_queue_from_four_threads_keeps_per_thread_order_on_the_loop_thread | session_thread.rs:706 iteration reversed | killed (S0) | C100-S0-mut-S706.log |
| T2 | t2_closure_queued_from_the_loop_runs_before_a_zero_timer | session_thread.rs:577 `event_active(work_queue_event_)` -> `event_add(work_queue_event_, 1 ms tv)` (r2's deferred post; the work event is a timer-capable `event_new(.., -1, 0, ..)`, so event_add is the same as r2's event_base_once 1 ms) | killed (`["A","timer","B"]`) | C100-S0b-mut-T2.log |
| T3 | t3_drop_runs_closures_queued_just_before_it | session_thread.rs:701 steal only `pop_front()` | killed (S0) | C100-S0-mut-S701.log |
| T4 | t4_drop_returns_after_a_timer_armed_by_the_last_closure | session_thread.rs:669 second loop removed | killed (S0) | C100-S0-mut-S669.log |
| T5 | t5_drop_with_a_registered_watch_returns_after_the_deadline | session_thread.rs:530 second loopexit removed | killed (S0, watchdog 13 s) | C100-S0-mut-S530.log |
| T6 | t6_timer_started_from_another_thread_wakes_a_sleeping_loop | event.c:2751-2755 both `notify = 1` (new heap top) removed (r2) | killed ("the 50 ms timer did not fire"; also T11) | C100-S0b-mut-T6.log |
| T7 | t7_watch_added_from_another_thread_serves_a_readable_fd | timer_ev.rs:786 `ev_ctl(&self.poll_ev, Some(None))` skipped | killed (S0) | C100-S0-mut-T786.log |
| T8 | t8_repeating_timer_does_not_drift | timer_ev.rs:742 `deadline + every` -> `now + every` | killed (S0 strengthened form, 1287 ms) | C100-S0-mut-T742b.log |
| T9 | t9_queue_from_another_thread_wakes_the_idle_loop | event.c:3594 `is_notify_pending = 0` removed (r2) | killed ("round 1: did not run"; also T1, T2, T5-T8, T11) | C100-S0b-mut-T9.log |
| T11 | t11_cross_thread_arms_each_wake_the_sleeping_loop | event.c:2760 `event_add_nolock_` notifies only on every second call (static counter; review 2 G7: distinct from T6) | killed ("round 0: the 0ns timer did not fire within 1 s x k"; also T6) | C100-S0b-mut-T11.log |

Goldens killed: 33/33, by 33 distinct mutations (4 run in S0c: F1e-W, F1e-R, F1g, F1h; 16 run in S0b; 13 carried from
S0: L1-L5, L8, L9, T1, T3-T5, T7, T8, whose bodies and the helpers they call are unchanged except the `whats` record in
`on_ctx` (S0b) and the SAFETY comment of `run` (S0c)). S0c mutation helper and runner: ci-logs/C100-S0c-mutations.py,
ci-logs/C100-S0c-mrun.sh; upstream copy made by the rulebook rsync; each revert checked by `cmp` of event.c and epoll.c
against the main checkout's upstream (printed "reverted: C identical") and the Rust files clean; all runs in the Linux
container. S0c run L5r3 is an extra record of r3's L5 text, not a 34th mutation. The S374 mutation that S0
used for L6, L10, T6 and T9 is replaced by one distinct mutation each.
R1-R15 and the two link tests are libevent's/link.rs's own tests, migrated, not goldens: no mutation is assigned. The
S0b runs killed R4 (L7 mutation), R7 (F1c), R9 and R15 (F1f) on the way.

## New-loop mutations (N; design r4 sec. 3.2; not on this branch)
The new loop is not on branch C100-S0, so no N is run here. Each is recorded as "to run at S1" (L, F rows) or, for the
T rows, on the S2 head as sec. 3.2 says ("new-loop mutation (S2 worker, on the S2 head)").
| id | N (design r4 sec. 3.2) | status |
|---|---|---|
| L1 | run returns 0 on empty | to run at S1 |
| L2 | ONCE exit ignores the queue | to run at S1 |
| L3 | active queue `push_front` | to run at S1 |
| L4 | `fire` before `dispatch_ready_events` | to run at S1 |
| L5 | exit armed as a 0 ms heap timer (one more pass serves E) | to run at S1 |
| L5b | drain stops at the exit activation (break mid-queue) | to run at S1 |
| L6 | cross-thread activation skips `waker.wake()` | to run at S1 |
| L7 | once(NULL) armed as a 0 ms heap timer | to run at S1 |
| L8 | NO_EXIT_ON_EMPTY negated | to run at S1 |
| L9 | `fire` skipped for `TimerTarget::Event` | to run at S1 |
| L10 | evcompat `event_del` skips `wait_not_running` | to run at S1 |
| L11 | `run` clears the active queue at entry | to run at S1 |
| L12 | fire gate removed (`fire` on every pass) and `due_by = now + 30 ms` | to run at S1 |
| L13 | top-of-pass snapshot drain removed | to run at S1 |
| F1a | `sync_fd` uses only the changed source's interest | to run at S1 |
| F1b | fan-out oldest first | to run at S1 |
| F1c | `remove_source` deregisters the fd although sources remain | to run at S1 |
| F1d | as F1c, for the FdWatch side | to run at S1 |
| F1e-W | level re-arm MOD for READ only | to run at S1 |
| F1e-R | step 4 (level re-arm) removed; also "step 4 for WRITE only" | to run at S1 |
| F1f | fan-out without the `fan_seq` bound | to run at S1 |
| F1g | eager disarm AND the `event_add` no-op test on `armed` only (expected: `event_pending(B, EV_READ, NULL) != 0`); r3's N (eager disarm alone) to be recorded "not killed, by design" | to run at S1 |
| F1h | step 4 only after a callback of the fd ran | to run at S1 |
| T1-T9, T11 | per sec. 3.2 thread table | to run on the S2 head (S2 worker); T8 with the recorded reason |

## Names evcompat must export (beyond tr-libevent-sys's bindings)
The cases and the migrated tests call three libevent functions that tr-libevent-sys does not bind; the adapter
`rw31f_golden::ev` declares them as plain `extern "C"` items of the same static libevent, and evcompat must export the
same names with the same signatures: `event_pending` (R9, R11, and from S0c the harness `pending` of F1g),
`event_base_got_exit` and `event_base_got_break` (R2, R3).

## Findings
1. L5 (S0): on libevent `event_base_loopexit(base, NULL)` is `event_base_once` with a NULL tv, activated at once behind
   the callbacks already active (event.c:2076-2096): the pass completes (also e4, activated after the exit), the loop
   returns 0 without another dispatch, an fd made readable in that pass is served only by the next run. r2 sec. 2.2
   adopted this. S0's L5 (activations e1-e4, fd made readable in e1) is kept: it pins the same behaviour r2's L5 text
   describes, minus "A is an fd callback"; the pre-poll-first part is now L13, the timer-callback form L5b.
2. T8 (S0): the r1 form cannot see drift (the bridge re-arms before the callback, from the round's `now`). The S0
   strengthened form (an always-readable FdWatch whose callback sleeps 20 ms, bound 1000 + 150 ms x k) is kept; r2's
   form (helper thread posts a 30 ms blocking closure 5 ms before each deadline, bound 1000 + 60 ms x k) was not
   written: the kept form is killed by the same mutation and its bound is measured (1003-1020 ms over 12 runs).
3. evbuffer (S0, D-10602): no own Rust type; `evbuffer_round_trip` tests the Vec<u8> model of rpc_http.rs:13-14. Above
   the test: the two link.rs lines (null check, `add == 0`) and the buffer.c lines that make them fail (366-368,
   1734-1743), with "no counterpart (a Vec cannot be null; push cannot fail)".
4. evhttp_new_succeeds (S0): `HttpServer::start(host, base, listener)` of rpc_conn.rs; `is_some()`.
5. Subset names (for r3/S1): the migrated tests use three functions tr-libevent-sys does not bind: `event_pending`
   (R9, R11), `event_base_got_exit` and `event_base_got_break` (R2, R3). The S0 adapter declares them; evcompat must
   export the same three names. R9's read-error path calls `event_base_loopbreak` in C (not in the subset): the
   migrated callback records the failure instead (the EVLOOP_ONCE pass ends anyway; on success the path is not taken).
6. T11 bound (r2 vs measurement): r2 says each round fires within 50 ms x k. On the old code, with the other 45 rw31f
   tests running in parallel, 0-1 round in 10 000 is 50-130 ms late (pre-run 2 failed at 63 ms, load 18; final runs
   86.7 and 130.3 ms worst at load 4), alone the worst is 7.3 ms: CPU contention, not a lost wake-up (the old code
   has none: T6/T9/T11 mutations show what one looks like). Nothing else wakes T11's loop, so a lost wake-up costs the
   far timer's 30 s; the bound per round is therefore 1 s x k (recv_timeout), and the rounds over 50 ms x k are counted
   and printed. The killing mutation fails at round 0.
7. Mutation text corrections for r3 (review 2 G7 plus these runs): L5 kept 1833 (above); L5b r2's mutation does not
   kill (gotterm checked after dispatch only leaves the fd active, unrun) -> event.c:1736; L12 per G7; F1c `res = old`,
   not `res = 1`; F1d needs a fd-level mutation on the old code (two epolls); T11 its own (event.c:2760).
8. Not in S0b (not in this task; review 2 asks for them in r3): F1e (G3, persistent EV_WRITE level behaviour) and the
   G5 same-fd re-add golden. T10 is S4c. S0c: F1e (as F1e-W and F1e-R, r4 H4) and the G5 golden (F1g) written and
   killed; T10 stays S4c.
9. Reconciliation with r3/r4 (S0c). L13 (S0b) is r3's row with r3's evmap.c:434-436 mutation; it runs one
   `EVLOOP_ONCE|EVLOOP_NONBLOCK` call where the row says `EVLOOP_ONCE`: kept (the fd is readable and C active, so both
   flags make one pass with a zero poll timeout; NONBLOCK cannot block if the behaviour breaks). F1f (S0b) is r3's row
   with r3's event.c:2647-2652 activate-on-add mutation, same flag note (both passes `ONCE|NONBLOCK`); its R event is
   r3's B. L5b keeps S0b's event.c:1736 mutation (finding 7: r3's "gotterm after dispatch" cannot be seen by L5b's
   assertions). L12 and T11 already carry r3's (G7) mutations; L9's record already names `on_timer` (link.rs:4-6). L5:
   S0's 1833 mutation stays L5's own, and r3's 2076-2081 text was run and kills by the watchdog as r3 states.
10. F1h's own mutation (S0c deviation from r4's text, rule "one distinct mutation per golden"): r4 names for F1h the
   same EPOLLET read mutation as F1e-R. That run is recorded (it kills both); F1h's own is the `event_del_nolock_`
   active-queue line, which pins F1h's pass-1 half (deleted events are not run). The pass-2 half (level report of an
   fd whose events were all re-added) is what F1h's N checks on the new loop (step 4 for every ready fd, H2).
11. F1e-W and F1e-R mutations are written at epoll.c:284-285 as `events & EPOLLOUT` / `events & EPOLLIN` tests on the
   change being applied (the epoll op table's resulting interest), i.e. "EPOLLET whenever that interest is set" (r4
   App. C wording); each kills only its own golden among F1e-W/F1e-R.


## Unsafe (scripts/count-unsafe.sh, ci-logs/C100-S0b-count-unsafe.log; S0c: ci-logs/C100-S0c-count-unsafe.log)
S0c: TOTAL 1957 -> 1958 (+1, tests only; production 0): rw31f_loop_cases.rs 13 -> 14 (the `pending` wrapper's block,
with SAFETY); no other file changed; the script exits 0.

TOTAL 1926 (S0 head f56272b1) -> 1957 (+31, tests only; production 0): rw31f_migrated.rs 32 (was rw31f_link.rs 1):
13 regress C callbacks (`unsafe extern "C"`; `dummy_read_cb` is a safe `extern "C" fn`), 15 test bodies (one `unsafe {}`
block each, as L9), `new_base`, `read_fd`, `write_fd`, and link's 1; rw31f_loop_cases.rs 13 (unchanged: the new cases use the existing call wrappers), rw31f_thread_cases.rs 1.
The adapter's `extern "C"` declarations add no `unsafe` keyword. Every unsafe has its SAFETY line; the script exits 0.

## Other checks
cargo fmt -p libtransmission -- --check: clean (ci-logs/C100-S0b-fmt.log; S0c: ci-logs/C100-S0c-fmt.log). python3
tools/devcheck/devcheck.py .: rc 0 (ci-logs/C100-S0b-devcheck.log; S0c: ci-logs/C100-S0c-devcheck.log). crates/tr-libevent-sys/tests/link.rs: unchanged.
