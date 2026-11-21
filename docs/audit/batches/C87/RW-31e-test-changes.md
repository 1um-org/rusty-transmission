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
