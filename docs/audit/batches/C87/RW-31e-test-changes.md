# RW-31e: changed lines of existing tests (D-697)

No test was removed. Unmodified: crates/daemon/tests/rw25_daemon.rs (7), uns19_daemon.rs (2), bug50b_writers.rs (2), `pidfile_tests::write_pidfile_reports_full_device`, `error_tests` (2). Old line numbers are on ca58fc18 (= `port` 46d9a113 for code).

## `ev_base_tests::stop_after_base_is_freed_is_a_noop` (crates/daemon/src/daemon.rs, old 958-969)
| old line | old | new | reason |
|---|---|---|---|
| after 959 | (none) | comment `// RW-31e: no base is published any more; stop() is a request (flag + Waker) and touches no base.` | explains the changed checks |
| 963 | `let base = EventBase::new(&rt.ev_base).expect("event base");` | `let base = EventBase::new().expect("event base");` plus a new line `let sig = crate::daemon_posix::SigGuard::new(base.base, &rt, &[]).expect("sig guard");` | `DaemonRt.ev_base` (the published AtomicPtr) is gone, so `EventBase::new` takes no argument; the stop path now needs the guard's Poll + Waker (no signals: `&[]`) |
| 964 | `assert_eq!(rt.ev_base.load(Ordering::Acquire), base.base);` | `assert!(rt.stop.waker.get().is_some());` | precondition restated: instead of "the base is published", "the stop request has a live wake path" |
| 965 | `rt.stop();` | unchanged | |
| 966 | `drop(base);` | `drop(sig);` then `drop(base);` | the guard's event lives on the base: dropped first, the production drop order (Live field order) |
| 967 | `assert!(rt.ev_base.load(Ordering::Acquire).is_null());` | `assert!(rt.stop.requested.load(Ordering::Acquire));` | the cleared pointer no longer exists; the observable effect of `stop()` is the request flag |
| 968 | `rt.stop(); // freed base: must not touch it` | unchanged | the property under test (stop after the free is harmless) is kept; under ASan it now writes only the Waker's eventfd |

## `sigfd_tests::sigfd_is_closed_once` (crates/daemon/src/daemon_posix.rs, old 199-214)
| old line | old | new | reason |
|---|---|---|---|
| 200 | `let (sig_r, sig_w) = std::io::pipe().expect("pipe");` | removed | the guard no longer owns an arbitrary `OwnedFd` (signalfd stand-in); the descriptor it owns is the Poll's epoll fd, created by `SigGuard::for_test` |
| 202 | `let mut sig: Option<SigGuard> = Some(SigGuard { ev: std::ptr::null_mut(), fd: sig_r.into() });` | `let mut sig: Option<SigGuard> = Some(SigGuard::for_test(&daemon));` | `SigGuard` fields changed (`ev`, `state: NonNull<SigState>`); `for_test` builds the state with Poll + Waker, no signals and a null event (the test's no-event case, as before) |
| 213 | `drop(sig_w);` | removed | write end of the removed stand-in pipe |
| 203-212 | cleanup drop, later pipe, owner drop, `drop(daemon)`, write/read check | unchanged | the property (the descriptor is closed exactly once; a later pipe that reuses the number survives the owner's drop) is kept |

## New tests (added, none replaced)
- In-crate (daemon.rs `rw31e_tests`): `stop_from_another_thread_ends_the_loop`, `stop_racing_teardown_is_harmless`.
- crates/daemon/tests/rw31e_daemon.rs: `rw31e_rpc_session_close_exits_zero`, `rw31e_session_close_racing_sigterm`, `rw31e_sigterm_during_startup_is_handled_after_start`, `rw31e_sighup_reopens_log_file`, `rw31e_signal_mask_per_thread`.

## session_close fix (fix A): `rw31e_tests` (crates/daemon/src/daemon.rs; old lines on 96c3c8ae)
No test removed. `stop_from_another_thread_ends_the_loop` keeps its name, its 10-s timeouts and its `< 2 s` bound; it now covers the immediate cross-thread stop (`StopHandle::request`, the wake path), because `on_rpc_callback` no longer wakes the loop (it defers to the status tick, which this test does not add). The RPC path is covered by the new `rpc_stop_takes_effect_at_the_next_status_tick`.
| old line | old | new | reason |
|---|---|---|---|
| 1032 | `// The leaked DaemonRt of the dispatcher thread, kept reachable for LeakSanitizer.` | same plus ` (one per test)`, and a new line `static LEAKED_TICK: AtomicUsize = AtomicUsize::new(0);` | the new test leaks its own DaemonRt; one static each keeps both reachable for LSan |
| 1035-1036 | send_addr comments (`stop address`, `Box<(Sender, usize)>`) | `stop handle`, `Box<(Sender, &StopHandle)>` | the channel now carries `&'static StopHandle` |
| 1039 | `Box::from_raw(arg as *mut (mpsc::Sender<usize>, usize))` | `Box::from_raw(arg as *mut (mpsc::Sender<&'static StopHandle>, &'static StopHandle))` | typed handle instead of an address: the test thread calls `request()` safely, no new `unsafe` deref |
| after 1044 | (none) | 2 comment lines: the test now covers `request()`; the RPC callback defers | explains the change |
| 1047 | `mpsc::channel::<usize>()` | `mpsc::channel::<&'static StopHandle>()` | as 1039 |
| 1058 | `Box::new((addr_tx, &rt.stop as *const StopHandle as usize))` | `Box::new((addr_tx, &rt.stop))` | as 1039 (`rt` is `&'static`, StopHandle is Sync) |
| 1068 | `let addr = addr_rx.recv_timeout(..)` | `let stop = addr_rx.recv_timeout(..)` | name of the typed handle |
| 1071 | `on_rpc_callback(std::ptr::null_mut(), TR_RPC_SESSION_CLOSE, std::ptr::null_mut(), addr as *mut c_void);` | `stop.request();` | the RPC callback now only stores the flag (fix A); the immediate stop from another thread that this test pins is `request()` |
| 1072-1074 | timeouts, `rc == 0`, `< 2 s` | unchanged | bound unchanged |

crates/daemon/tests/rw31e_daemon.rs: no existing line changed; added `start_pinned` (helper) and `rw31e_session_close_always_answers_200`.

## New tests (session_close fix)
- In-crate: `rw31e_tests::rpc_stop_takes_effect_at_the_next_status_tick`.
- crates/daemon/tests/rw31e_daemon.rs: `rw31e_session_close_always_answers_200`.

## D-19047 (COORD 93)
Cause: the RPC server answers before main registers the RPC callback (set_rpc_callback after tr_sessionInit), so a session-close sent in that gap gets 200 but never stops the daemon. Fix: wait (30 s bound) for `<cfg>/conf/settings.json`, which main writes right after set_rpc_callback. No test removed, no assertion weakened.
- crates/daemon/tests/rw31e_daemon.rs:136-151 (`session_id`): signature `(port: u16)` becomes `(d: &Daemon, cfg: &Path)`; new settings.json wait loop (panics with d.stderr() after 30 s). Reason: gate the session-close on the callback being registered.
- crates/daemon/tests/rw31e_daemon.rs:165 (`session_id` timeout panic): message now includes `d.stderr()`. Reason: diagnosability.
- crates/daemon/tests/rw31e_daemon.rs:175 (`rw31e_rpc_session_close_exits_zero`), :250 (`rw31e_session_close_always_answers_200`), :283 (`rw31e_session_close_racing_sigterm`): call `session_id(&d, &cfg)` instead of `session_id(d.rpc_port)`. Reason: new signature.

## Race round 293 (COORD 93)
Cause: `free_port()` was called twice in sequence for `-p` (RPC) and `-P` (peer); the kernel can return the same port twice, so both listeners got the same port (both logged 0.0.0.0:43999) and the client reached the peer listener ("RPC server did not answer within 30 s", ci-logs/race-C87r.log). Fix: helper that holds both probe listeners at once. Test-only; no test removed, no assertion weakened.
- crates/daemon/tests/rw31e_daemon.rs:23-32 (`free_port` replaced by `two_free_ports`): binds both probe listeners, reads both ports, then drops both. Reason: -p and -P always differ.
- crates/daemon/tests/rw31e_daemon.rs:54 (`start`): `let (rpc_port, peer_port) = two_free_ports();`. Reason: new helper.
- crates/daemon/tests/rw31e_daemon.rs:58 (`start`): `-P` uses `peer_port`. Reason: distinct from `-p`.
- crates/daemon/tests/rw31e_daemon.rs:196 (`start_pinned`): `let (rpc_port, peer_port) = two_free_ports();`. Reason: new helper.
- crates/daemon/tests/rw31e_daemon.rs:215 (`start_pinned`): `-P` uses `peer_port`. Reason: distinct from `-p`.
