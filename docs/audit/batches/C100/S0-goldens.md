# RW-31f S0: golden tests on the old driver (C100, worker 100-S0)

Base: branch C100-S0 on 482a2245 (port 94df0eef plus the design commits; code = C97 d7419826). Spec: RW-31f-design.md
sec. 3.2 (L1-L10, T1-T9) and sec. 4 "S0"; OWNER rulings D-10600 (Q3: link.rs migration).

## Files
| file | what |
|---|---|
| crates/libtransmission/src/tests/rw31f_golden.rs | S0 instance (adapter): `mod ev { pub(crate) use tr_libevent_sys::*; }` + the two cases files by `#[path]`. S1 adds a second adapter on evcompat; S2 flips this import line. |
| crates/libtransmission/src/tests/rw31f_loop_cases.rs | L1-L10 (libevent subset through `super::ev`), plus the harness both cases files use (`watchdog`, `deadline_ms`, `wait_until`, `pair`, `drain`) |
| crates/libtransmission/src/tests/rw31f_thread_cases.rs | T1-T9 (tr_session_thread, EvTimerMaker, FdWatch); names no libevent item |
| crates/libtransmission/src/tests/rw31f_link.rs | the two migrated link.rs tests (D-10600 Q3), base calls through `rw31f_golden::ev` (they flip with the adapter) |
| crates/libtransmission/src/tests/mod.rs | +2 lines after 448 (`pub mod rw31f_golden;`, `pub mod rw31f_link;`; D-647 grant 449-450). No other line changed. |

Every case runs on its own thread under `watchdog(name, limit, case)`: a case that hangs fails its test at `limit`
(L: 10 s x k, T: 20 s x k, T5: 8 s x k + 5 s) and its thread is left behind, so the run goes on (seen in the L2, L7,
S374, S530 runs below: the runs ended with test results, none hung). All bounds scale with `test_deadline_scale()`.

## Runs on the base (command: `scripts/dev.sh cargo test -p libtransmission --lib rw31f`, Linux container, k=1)
| run | log | result | note |
|---|---|---|---|
| 1-4 | ci-logs/C100-S0-base-run1..4.log | 21/21 ok each | first T8 form (see finding 2) |
| 5-8 | ci-logs/C100-S0-base-run5..8.log | 21/21 ok each | final tests (`-- --nocapture`): T8 20th fire 1019.6 / 1013.8 / 1003.4 / 1009.6 ms; T9 worst 0.10-0.49 ms |
| 9 | ci-logs/C100-S0-base-run9.log | 21/21 ok | final tests after rustfmt: T8 1010.8 ms, T9 worst 2.99 ms |
Load (1-min) during the runs: 4.0-5.9. Build: ci-logs/C100-S0-build.log.

## Mutation proof (each applied alone in the worktree, run, reverted; reverted event.c compared with `cmp` to the main
checkout's copy, reverted Rust files shown clean by `git diff --stat`)
libevent: upstream/third-party/libevent/event.c (2.1.12) as built by crates/tr-libevent-sys/build.rs (rerun on any change
under the directory; each run's log shows `Compiling tr-libevent-sys`).

| id | golden test | mutation | result | log |
|---|---|---|---|---|
| L1 | l1_nonblock_returns_1_when_empty_and_0_with_a_pending_timer | event.c:1984 `retval = 1` -> `retval = 0` | killed (also L7, L8, L9, L10) | C100-S0-mut-L1.log |
| L2 | l2_once_nonblock_runs_all_active_and_newly_activated_then_returns | event.c:2005-2012: ONCE `done = 1` and the `else if (flags & EVLOOP_NONBLOCK) done = 1` removed | killed (watchdog 10 s; also L1, L3, L4, L5, L7) | C100-S0-mut-L2.log |
| L3 | l3_active_callbacks_run_in_activation_order | event.c:3393 `TAILQ_INSERT_TAIL` -> `TAILQ_INSERT_HEAD` (event_queue_insert_active) | killed (also L2, L4, L5) | C100-S0-mut-L3.log |
| L4 | l4_ready_fd_runs_before_expired_timer_in_one_pass | event.c:2003 `timeout_process(base)` moved above :1992 `evsel->dispatch` | killed | C100-S0-mut-L4.log |
| L5 | l5_loopexit_in_callback_completes_the_pass_then_returns | event.c:1833 `event_gotterm = 1` -> `event_break = 1` | killed (`["e1","e2","e3"]` vs `["e1","e2","e3","e4"]`) | C100-S0-mut-L5.log |
| L6 | l6_loopexit_from_another_thread_ends_a_blocked_loop | session_thread.rs:374 `evthread_set_lock_callbacks` skipped | killed ("did not end within 1 s x k of loopexit") | C100-S0-mut-S374-L6.log |
| L7 | l7_event_base_once_with_null_tv_runs_once_in_the_first_pass | event.c:2081 `activate = 1` removed (NULL/zero tv branch) | killed (also L5, L6, T1-T9 by watchdog) | C100-S0-mut-L7.log |
| L8 | l8_loop_0_exits_when_empty_after_the_last_timer | event.c:1981 `0==(flags&EVLOOP_NO_EXIT_ON_EMPTY)` -> `0!=` | killed (also L1, L6, L7, L9, L10); the run then ended by SIGABRT inside the container: TR_ASSERT(shutting_down) session_thread.rs:666 in T1 (the session's first loop exits on empty) | C100-S0-mut-L8.log |
| L9 | l9_zero_timeout_timer_fires_once | event.c:3181 `timeout_process`: `return;` at entry | killed (also L4, L8 by watchdog, T2, T4, T6, T8) | C100-S0-mut-L9.log |
| L10 | l10_event_del_from_another_thread_waits_for_the_running_callback | session_thread.rs:374 skipped | killed ("event_del returned while the callback was still running") | C100-S0-mut-S374-L10.log |
| T1 | t1_queue_from_four_threads_keeps_per_thread_order_on_the_loop_thread | session_thread.rs:706 `for func in work_queue` -> `work_queue.into_iter().rev()` | killed ("FIFO order of thread 0"; also T3, T4) | C100-S0-mut-S706.log |
| T2 | t2_closure_queued_from_the_loop_runs_before_a_zero_timer | session_thread.rs:577 `event_active` only when `!am_in_session_thread()` | killed | C100-S0-mut-S577.log |
| T3 | t3_drop_runs_closures_queued_just_before_it | session_thread.rs:701 steal only `pop_front()` | killed (also T1, T4) | C100-S0-mut-S701.log |
| T4 | t4_drop_returns_after_a_timer_armed_by_the_last_closure | session_thread.rs:669 second `event_base_loop(evbase, 0)` removed | killed (also T5) | C100-S0-mut-S669.log |
| T5 | t5_drop_with_a_registered_watch_returns_after_the_deadline | session_thread.rs:530 second `event_base_loopexit` removed | killed (watchdog 13 s) | C100-S0-mut-S530.log |
| T6 | t6_timer_started_from_another_thread_wakes_a_sleeping_loop | session_thread.rs:374 skipped | killed (watchdog 20 s) | C100-S0-mut-S374-T6.log |
| T7 | t7_watch_added_from_another_thread_serves_a_readable_fd | timer_ev.rs:786 `ev_ctl(&self.poll_ev, Some(None))` skipped (`if false`) | killed ("the readable fd was not served"; also T5) | C100-S0-mut-T786.log |
| T8 | t8_repeating_timer_does_not_drift | timer_ev.rs:742 `deadline + every` -> `now + every` | first form NOT killed (C100-S0-mut-T742.log, 21/21 ok); strengthened form killed (20th fire 1287 ms > 1150 ms; base 1003-1020 ms) | C100-S0-mut-T742b.log |
| T9 | t9_queue_from_another_thread_wakes_the_idle_loop | session_thread.rs:374 skipped | killed ("round 0: did not run", then watchdog) | C100-S0-mut-S374-T9.log |

Goldens killed: 19/19 (16 distinct mutations, all killing; the S374 mutation serves L6, L10, T6, T9 as the design
names). The S374 whole-filter run (C100-S0-mut-S374.log) ended by SIGSEGV inside the container (libevent used from
two threads without locks) after L10 failed, so the four S374 goldens were run one per process (`-- --exact <test>`).

## Findings
1. L5 differs from the design text (sec. 3.2 L5 and sec. 2.1 "Exit"). On libevent, `event_base_loopexit(base, NULL)`
   is `event_base_once` with a NULL tv, which activates the exit callback at once behind the callbacks already active
   (event.c:2076-2096), not a timer for the next round. So the pass in progress completes (callbacks active in it run,
   and so does one activated after the exit, e4), the loop returns 0 with no further dispatch, and an fd made readable
   in that pass is NOT served before the return (it is served by the next run of the loop). L5 pins that, as measured on
   libevent. Consequence for S1: the Rust loop's same-thread `loopexit(NULL)` must set `got_term` through an
   at-once activation in the current pass (the event_base_once NULL-tv path), not through a 0-delay heap timer armed
   for the next round, else L5 fails (an extra pass would serve the fd before the exit fires).
2. T8 as designed (the timer's own callback sleeps 10 ms) cannot detect the `now + every` mutation: the bridge re-arms a
   persistent timer before its callback runs, with the `now` read when the round began (timer_ev.rs:719-742), so the
   callback's run time never becomes drift; the mutation survived (C100-S0-mut-T742.log). Strengthened: a readable fd
   that is never drained, whose FdWatch callback sleeps 20 ms, runs before the bridge's timer round in every pass (the
   same order in the Rust loop design: dispatch_ready before fire), so each fire is 20-40 ms late. With the rescheduling
   from the deadline the 20th fire stays at about T0 + 1000 ms (base 1003-1020 ms); with `now + every` each lateness
   adds up (1287 ms). Bound kept: T0 + 1000 ms + 150 ms x k.
3. evbuffer has no own Rust type: since RW-31d the replacement is the Vec<u8> model of rpc_http.rs:13-14
   (rpc_conn.rs Conn::input/out; rpc_server.rs:1140 `EvBuf` is private, with new/add/len only). `evbuffer_round_trip`
   therefore tests that model (add = extend, get_length = len, remove = copy min(len, n) from the front then drain, as
   buffer.c 1170-1181 and rpc_http.rs:5445-5453). Two original assertions have no counterpart, because the Rust
   operations cannot fail: `assert!(!buf.is_null())` (evbuffer_new) and `assert_eq!(evbuffer_add(..), 0)`. The other
   five assertions are kept as they are.
4. `evhttp_new_succeeds` maps evhttp_new (+ the listener bind) to `HttpServer::start(host, base, listener)` of
   rpc_conn.rs (None where evhttp_new returns NULL) and evhttp_free to its Drop; `assert!(!http.is_null())` is
   `assert!(http.is_some())`. The host is a minimal `ConnHost`; the listener is 127.0.0.1 port 0.

## Unsafe (scripts/count-unsafe.sh)
TOTAL 1911 -> 1926 (+15, tests only; production 0): rw31f_loop_cases.rs 13 (11 libevent call wrappers incl. the
L9 block, 2 `unsafe extern "C"` callbacks), rw31f_thread_cases.rs 1 (`unsafe impl Send` for the shared session thread
object of T1/T2), rw31f_link.rs 1 (base calls). Every one has its SAFETY line; the script exits 0.
L9: the callback `on_timer` and the test body are byte-identical to link.rs except one added SAFETY line above the
`unsafe {` block (count-unsafe rule; link.rs is outside the count); checked by a script (body minus that line == link.rs).

## Other checks
cargo fmt -p libtransmission -- --check: clean. python3 tools/devcheck/devcheck.py .: clean (rc 0).
crates/tr-libevent-sys/tests/link.rs: unchanged.
