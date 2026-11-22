# RW-31f S2 "the flip": record (C100, worker 100-S2)

Branch C100-S2 on port 34b6d4e3 (S1 head 65c004b6). Logs ci-logs/C100-S2-*.log ran on the commits named in sec. 6.

## 1. What changed
| file | change |
|---|---|
| timer_ev.rs 97, 127, 476-end | import -> evcompat; `new_raw` uses `Bridge::find` (F12, Q-C); the libevent path of the bridge deleted (addendum 1.6 list: ev_ctl, SourceKind/IoSource/BridgeSource/Armed/Running/BridgeState, BRIDGES, NEVENT consts, timeval_of, RunGuard, lookup, wait_not_running, rearm_timer_event, fire, on_timeout, sync_io, on_poll, dispatch_ready, run_io, free_events, release_base, Drop for Bridge, add_io/remove_io); `Bridge { core: Arc<LoopCore> }`, `find` (None on null/unknown/freed key), `for_base` = find or panic; FdWatch/IoWatch/EvTimer closure kept; anchors timer_ev.002/.004/.005/.007/.008 kept (S5 moves .004/.005/.007/.008 to ev_loop.rs) |
| utils_ev.rs 62-88, 134-139, 160, 175-219 | evhttp deleter/alias/EvFree removed (no-equivalent; tag utils_ev.003 kept as anchor, withdrawn in S5); free_old SAFETY ZST note; import -> evcompat; deleters call safe evcompat `event_base_free` (does the registry removal) and `event_del`/`event_free` |
| session_thread.rs | evthread helpers module -> `//|` lines + no-equivalent marker (tag .003 kept as anchor); `tr_evthread_init` no-op; `make_event_base` -> `EvLoop::new()` (K9 rule: panics with a message, see 4); work event = `ActiveEvent` with a `Weak` of Shared; queue -> `activate()`; Drop: `loopexit()` x2, BUG-84 order kept, after the join the work event is freed, then drain (sec. 2.7; S4c adds the registry removal before it); thread: `crate::ev_loop::once_now(key, closure with Arc)` + `event_base_loop` x2 (blocks kept, r4 SAFETY text, see 5); static trampoline deleted |
| ev_loop.rs | new safe `pub fn once_now(base key, f)` (EvLoop::once_now by key, for the session thread which has the key, not the owner); header rule reworded (P3); S1 wording "libevent bases keep the bridge" updated. 0 new unsafe |
| shim/conc.rs 285-294 | `RecursiveMutex::lock_raw/unlock_raw/try_lock_raw` deleted (only users were the evthread callbacks) |
| session.rs 1969, 3800, 4540; sys_net.rs 8; tr_udp.rs 30; tr_lpd.rs 20; peer_io.rs 36; watchdir_inotify.rs 43; rpc_conn.rs 29 | import / type path -> evcompat (tr_udp.rs: `{event_base, EV_READ}` instead of `*`: the glob clashed with shim::sys's `evutil_socket_t`) |
| net.rs 1401, announcer_http.rs 36 | unused import removed, no-equivalent marker under the `//|` line |
| daemon.rs 16, daemon_posix.rs 18 | import -> `libtransmission::ev_loop::evcompat::*` (S2 names only; blocks around the now-safe calls stay until S4a: crate allows unused_unsafe) |
| tools/difftest/src/lib_dht.rs 18, 121, 165, 183, 188 | evcompat; new/free blocks removed (safe); the loop block kept with the loop-thread SAFETY |

tr-libevent-sys stays a dependency of libtransmission, daemon and difftest at S2 (nothing uses it now; Cargo wiring removal is S3, design sec. 4).

## 2. Test lines changed (D-10600 Q2; proof: ci-logs/C100-S2-test-diff.log, `git diff -U0 65c004b6` over the old-path test files, cases files, rw31f_migrated.rs, rw31f_link.rs, mod.rs, daemon and difftest tests: only these lines)
| line | change | reason |
|---|---|---|
| 14 import lines: timer_test.rs:16, port02c_timer_regress.rs:25, port02c_ev_adapter.rs:5, test_fixtures.rs:33, watchdir_test.rs:37, dht_test.rs:57, announcer_udp_test.rs:52, handshake_test.rs:45, rw31c_bridge_io.rs:12, rw31c_listener.rs:17, rw31c_peer_io.rs:23, rs03_peer_wire_golden.rs:19, rw31d_conn_core.rs:20, bug83_regress.rs:14 | `use tr_libevent_sys..` -> `use crate::ev_loop::evcompat..` (same names) | the crate leaves (design 3.6). DEVIATION: in 6 files (port02c_timer_regress, rs03, rw31c_bridge_io, rw31c_listener, rw31c_peer_io, rw31d_conn_core, bug83) rustfmt moved the flipped line within the file's `use` block (sorted order); the line text is the listed one, no other line moved |
| watchdir_test.rs:220, lpd_test.rs:217 | `tr_libevent_sys::` -> `crate::ev_loop::evcompat::` | path-qualified type |
| rw31f_golden.rs adapter | import line flipped; `extern "C"` block (3 decls, comment, `use std::ffi`) removed; S1 `native` module removed (duplicates the flipped instance) | addendum sec. 5; cases files byte-identical |
| rw31f_ev_loop_unit.rs (S1 tests, not old-path) | `lt` becomes identity; K3 and M6 tests: the panic is now asserted on `Bridge::for_base` (the G9 guard), because `EvTimerMaker::create`/`FdWatch::new` use `Bridge::find` from S2 (F12, D-10601 Q-C: a dead key gives a timer that never starts and no watch, asserted); M6 gains the P5 refusals (heap_len 0 after start, watch_fd Err, add_io_watch None) | spec change F12; review S1-r2 P5 |
| rw31f_ev_loop_unit.rs new test | `ev_loop_once_null_from_callback_runs_in_same_pass` | review S1-r2 P1; mutation N-L7 kills it (ci-logs/C100-S2-mut-N-L7.log: `["a","b"]` vs `["a"]`) |

## 3. Runs
- `scripts/dev.sh cargo build --workspace --all-targets` rc 0 (C100-S2-build.log). fmt --check, clippy -D warnings, line-check (ci-inner form) rc 0 (C100-S2-checks.log); devcheck 0 findings (C100-S2-devcheck.log).
- `cargo test --workspace` once: 2337 passed, 0 failed, 12 ignored (C100-S2-test-workspace.log, on 713eb94c+tests commit).
- rw31f filter 3/3: 85 passed each (50 S0 goldens/migrated/link now on the Rust loop + 35 unit tests) (C100-S2-rw31f-run1..3.log). The S1 count 107 included the 23 `native` duplicates.
- P2: N-F1a with filter `rw31f_golden::ev_loop_unit` kills `ev_loop_watch_epoll_sequences_match_bridge` and `ev_loop_io_watch_rearm_while_active_runs_and_stays_armed` (C100-S2-mut-N-F1a-unit.log).
- NOT RUN (context budget): the N mutations of the T goldens and R1-R15 on the new loop, and the K10 mutations "sleep_until written outside the critical section" / "wake_pending never cleared" on T6/T9/T11. Open point for the COORD.

## 4. K9 rule (EvLoop::new Err)
The session constructor panics with "tr_session_thread: the event loop could not be created (epoll or eventfd)". Before: libevent returned NULL and the null base was passed on (session without a loop). Chosen: panic with a message.

## 5. Session SAFETY (D-10604, design 2.6) and the closure grep
Grep of closures registered on the session base (33 registrations): raw pointers, usize addresses, Copy values, Weak/Arc of Send data, except these thread-bound captures (timer closures have no Send bound): ip_cache.rs:530 `rc::Weak<tr_ip_cache>`; rpc_server.rs:2138 `rc::Weak<Inner>`; peer_io.rs:985 `shim::WeakPtr<tr_peerIo>`; peer_io.rs:1160 `AssertSend<WeakPtr<tr_peerIo>>` (IoWatch); peer_msgs.rs:2651 `WeakPtr<dyn tr_peerMsgs__virtual>`; borderline rpc_conn.rs:287/299/441 `Arc<SessionWeak>` (Send asserted, rpc_server.rs:578/580). HIT REPORTED to the COORD. The loop-block SAFETY therefore does not say "no callback carries thread-bound state" (r4 wording would be false); it names these as BUG-95 cases the block cannot vouch for, not widened by RW-31f.

## 6. Unsafe (count-unsafe.sh; before C100-S2-count-unsafe-before.log, after C100-S2-count-unsafe.log)
| file | before | after | design S2 | note |
|---|---|---|---|---|
| session_thread.rs | 21 | 4 | 4 | evthread 9, make_event_base 1, event_new 1, event_active 1, loopexit 2, ToggleLooping 1, event_base_once 1, trampoline 1 gone |
| timer_ev.rs | 10 | 6 | 6 (-4) | ev_ctl, for_base event_new, free_events, fire's handleTimer |
| utils_ev.rs | 7 | 3 | 3 | 4 deleter blocks |
| ev_loop.rs | 11 | 11 | 0 | once_now by key is safe |
| daemon crate | 23 + 14 | 23 + 14 | 0 (S4a) | |
| tests | unchanged | unchanged | 0 | new P1/P5 code uses the existing helpers |
| TOTAL | 2050 | 2025 | -25 (addendum) | matches |
tools/difftest (not counted by the script): lib_dht.rs 3 -> 1 (new/free blocks).

## 7. Deviation rows for the records worker (text)
- session_thread NEW: "the session thread runs the Rust loop (ev_loop.rs): work event = ActiveEvent (Weak of the shared state), event_base_once(NULL tv) = immediate activation (ev_loop::once_now by key), event_base_loop = run, loopexit = immediate Exit activation; order kept".
- session_thread NEW: "tr_evthread_init and its helpers have no equivalent; tr_evthread_init is a no-op entry".
- session_thread NEW: "Drop: work-event free between the join and the drain (S4c adds the registry removal before it)".
- session_thread NEW: "make_event_base panics with a message when the loop cannot be created (libevent: NULL base passed on)".
- session_thread .002 (already withdrawn), .003 withdrawn (anchor line kept in the no-equivalent block until S5), .005 reworded (safe loopexit), .012 reworded.
- timer_ev .004/.005/.007/.008 reworded and moved to ev_loop.rs; NEW "EvTimer::new_raw/FdWatch::new/IoWatch::new on an unknown or freed base: Bridge::find returns None (timer never starts, no watch)".
- utils_ev .001/.002 reworded (evcompat ZST key types); .003 withdrawn (tag kept as anchor until S5); .004 kept.
- daemon .258 withdrawn (tr_evthread_init no-op).
- shim.conc: RecursiveMutex raw lock fns deleted (no row; note in PLAN RW-31f "What").
