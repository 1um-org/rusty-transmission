# RW-31e design note: daemon signals on signal-hook-mio (C87, COORD 87)

Status: design only, for review. No code before ACCEPT. Base: `port` 46d9a113. Line numbers are on that commit.
Binding inputs: D-19029 (conditions a..e), RW-31-gonogo.md section 4, D-697 (tests migrate, none removed), DEV daemon.257.

## 0. Decision in one paragraph
The daemon keeps its libevent base in RW-31e: the watch dir needs it (inotify event and bridge timers both live on that base, daemon.rs:825-826, watchdir_inotify.rs:95/169/213, timer_ev.rs:42/590), and no safe way exists to drive a libevent base from a mio loop. The base becomes lock-enabled. Signals move from signalfd to `signal_hook_mio::v1_0::Signals`, registered in a daemon-owned `mio::Poll`. That Poll's epoll fd is one libevent EV_READ|EV_PERSIST event (the RW-31b bridge pattern). `stop()` no longer touches libevent: it sets an AtomicBool and wakes a `mio::Waker` on the same Poll. The main thread then calls `event_base_loopexit` on its own base, inside its own dispatch. This removes daemon.257 by construction. The base, the 1-s status event and the poll-fd event go in RW-31f, when EvTimerMaker and FdWatch leave libevent. By then the daemon's Poll, Signals and Waker are already in place, so RW-31f only swaps `event_base_dispatch` for `poll.poll(timeout)`. Rejected alternatives are in section 2.4.

## 1. Today: who touches the daemon base and DaemonRt
- Main thread, the only owner. `tr_main` boxes `DaemonRt` (daemon.rs:918), and `spawn` forks first (daemon_posix.rs:132-148). `start()` then does the following:
  - creates the base and publishes it in `DaemonRt.ev_base: AtomicPtr` (daemon.rs:729, 114-124, 180);
  - blocks HUP/INT/TERM, opens the signalfd and registers its event (daemon.rs:733, daemon_posix.rs:65-101);
  - creates the session (daemon.rs:757) and registers the RPC callback with `&DaemonRt` as user data (daemon.rs:83-86, 768);
  - `run()` creates the watch dir on this base (daemon.rs:818-828), loads torrents (:829-836), adds the 1-s status event (:837-853) and dispatches (:854);
  - shutdown order (daemon.rs:800-809): watchdir, status event, signal event plus fd, base (EventBase::drop clears the AtomicPtr and then calls event_base_free, :131-137), session save and `tr_sessionClose(.., 15)` (:99-105), log pump, pid file.
- Signal handling runs on the main thread: `handle_signals_cb` (daemon_posix.rs:23-42) reads one `signalfd_siginfo` per callback. HUP calls `reconfigure` (daemon.rs:692-707). INT/TERM call `stop` (:710-718), so on that path loopexit is same-thread.
- The 1-s status event runs on the main thread: `periodic_update_cb` (daemon.rs:590-592) pumps the log, then `report_status` (:628-634) posts two closures to the session thread. It waits up to 5 s for each (:402-416, DEV daemon.253). No lock is held.
- The watch dir runs on the main thread. inotify and bridge-timer callbacks come from this base. `onFileAdded` (daemon.rs:267-320) uses `SessionRef`.
- The session thread is the only other thread that reaches the daemon. An RPC `session-close` (rpcimpl.rs:2147) goes to `tr_session::rpcNotify` (session.rs:2953-2963), then `on_rpc_callback` (daemon.rs:594-600), which dereferences `&DaemonRt` and calls `stop()`. `stop()` loads `ev_base` and calls `event_base_loopexit` cross-thread (:712-717). This can happen at any time while the session lives, including inside `tr_sessionClose` (session.rs:6783-6810), after the base was freed at daemon.rs:804.
- `tr_sessionClose` runs on the main thread. It returns only after the session is dropped and its thread is joined (session_thread.rs:501-532). After that, no RPC callback can run.
- Finding (worse than DEV daemon.257 says): the daemon base is NOT lock-enabled today.
  - It is created at daemon.rs:729, before the first `tr_evthread_init()`. That call happens in `make_event_base` (session_thread.rs:403-410) during `tr_sessionInit` (daemon.rs:757).
  - So the cross-thread `event_base_loopexit` writes the base's timer heap with no lock, concurrently with dispatch. That is a data race, not only a use-after-free window.
  - The base is also not notifiable, so an RPC stop takes effect only at the next wake (at most 1 s, the status tick).
  - Upstream has the same order (daemon.cc:847 base, :886ff session; tr_lib_init does not init evthread, utils.cc:794-805).
- Formal soundness: `DaemonRt` is `!Sync` (Cell/RefCell fields, daemon.rs:175-183), yet `&DaemonRt` is created on the session thread (daemon.rs:597). Only the atomic is read, so no data race happens, but the type does not show that.

## 2. Target design
### 2.1 Crates (network checked: `scripts/dev.sh` with curl to index.crates.io and `cargo tree` in a scratch crate in /tmp of the dev container; both worked)
- `signal-hook-mio` 0.2.5 (2025-10-26), feature `support-v1_0` (`mio ^1.0`): it accepts the vendored mio 1.2.5.
- `signal-hook` 0.3.18 (2025-05-09), default features (`iterator`, `channel`). signal-hook-mio needs `iterator`.
- `signal-hook-registry` 1.4.8 (2025-12-25). It must be 1.4.8: this version saves and restores errno in the C handler (`ErrnoGuard`, lib.rs:342/391/434). 1.4.7 lacks that.
- `errno` 0.3.14 (2025-09-09), a dependency of registry 1.4.8. Pinned below 0.3.15, which is 8 days old. It accepts the vendored windows-sys 0.61.2 (`>=0.52, <0.62`).
- Already vendored and unchanged: mio 1.2.5, libc 0.2.191, log 0.4.35, windows-sys 0.61.2, windows-link 0.2.1, wasi.
- Side effect, flagged: signal-hook-mio turns on mio features `net` and `os-ext` with default features, which include `log`. By feature unification, libtransmission's mio also builds `net` and `log` (log calls are no-ops with no logger).
- Rejected: `signal-hook-mio` 0.3.0 with `signal-hook` 0.4.6. It works the same with mio 1.x, but 0.4.6 is 3 weeks old. The 0.3 line has the longer record.
- Vendoring follows RW-31b (db74087b): one commit holding Cargo.lock, `vendor/<4 crates>`, `crates/daemon/Cargo.toml`, a `docs/audit/crates.md` paragraph, `ci-logs/gr-C87-RW-31e-vendor-build.log` and `-deny.log` (`cargo deny check advisories`). The worker runs cargo in the dev container (network works), then `cargo vendor --locked vendor` as `.cargo/config.toml` says.

### 2.2 Ownership (new types; daemon.rs and daemon_posix.rs only)
- `StopHandle { requested: AtomicBool, waker: OnceLock<mio::Waker> }` is a field `DaemonRt.stop`. It is Sync. `request()` stores true (Release) and wakes the waker if it is set, ignoring the io error.
- The RPC user data becomes `&rt.stop as *const StopHandle` (daemon.rs:85). `on_rpc_callback` then dereferences a `&StopHandle`, which is Sync. The session thread never sees `DaemonRt` again.
- `DaemonRt.ev_base: AtomicPtr` is removed. `EventBase` (daemon.rs:109-138) keeps only `base` and does not publish it. This is the "event base guard" of the plan row: the publish-and-clear guard goes. The RAII owner stays until RW-31f.
- `SigGuard` (daemon_posix.rs) holds, in drop order:
  1. `ev: *mut event`, the libevent EV_READ|EV_PERSIST event on `poll.as_raw_fd()`;
  2. `signals: Signals` for HUP, INT and TERM, registered with token SIG;
  3. `poll: mio::Poll`.
  The waker is created with `Waker::new(poll.registry(), WAKE)` and moved into `rt.stop.waker`.
- The poll-fd callback (main thread) does three things:
  1. `poll.poll(&mut events, Some(ZERO))`; Interrupted counts as no events, because the level-triggered libevent event fires again;
  2. `for sig in signals.pending()`: HUP calls `reconfigure`, INT/TERM call `rt.stop.request()`. `pending()` drains the pipe, so the edge-triggered registration is enough;
  3. if `requested`, calls `event_base_loopexit(base)` on its own base.
- `stop()` is `self.stop.request()` on every path: signal, RPC, and before or after the loop.
- Drop order (Live field order, unchanged order of section 1):
  1. watchdir;
  2. status TimerEvent;
  3. the main thread re-blocks HUP/INT/TERM (section 4);
  4. SigGuard: event_del/free, then Signals (signal-hook unregisters its action), then Poll (closes the epoll fd);
  5. EventBase (free);
  6. SessionGuard (save and close; may still call `request()`);
  7. pid file;
  8. later, in `tr_main`, the `DaemonRt` Box with the Waker. The Waker owns its eventfd (vendor/mio/src/sys/unix/waker/eventfd.rs:21,44-62). A wake after the Poll has closed is a write to an eventfd that no epoll watches, so it is harmless.
- `start()` additionally calls `<dyn tr_session_thread>::tr_evthread_init()` (pub, session_thread.rs:421-429) before `EventBase::new`. With that, the daemon base is lock-enabled and notifiable.

### 2.3 Does the libevent base go? No, not in RW-31e. It goes in RW-31f (open question 1).
### 2.4 Rejected
- (A) Main loop on mio, with the watch dir moved to the session's base and timer maker. `onFileAdded` would run on the session thread, and the watchdir drop would become a cross-thread drop: the exact class that D-19029 guards.
- (B) Main loop on mio, plus a watchdir thread with its own base. A new thread, and `onFileAdded` would run concurrently with `reconfigure` and the status update.
- (C) Driving the base with EVLOOP_NONBLOCK from mio timeouts. That is polling and adds watch-dir latency.

## 3. D-19029 conditions
- (a) Lock-enabled base. The daemon base remains, and `tr_evthread_init()` runs before `event_base_new` (2.2). Today it is unlocked (section 1 finding). After the change, no other thread touches it anyway. The session base is unchanged (lock-enabled, session_thread.rs:405).
- (b) Cross-thread drop and use, per object:
  - DaemonRt Box: created and dropped on main, after `spawn` returns, so after `tr_sessionClose` joined the session thread.
  - StopHandle: used on the session thread through `&` (AtomicBool, OnceLock, Waker, all Sync). It outlives every session-thread user for the same reason.
  - Waker: created on main, woken from the session thread, dropped on main after the join. It owns its fd.
  - Poll, Signals, both libevent events and the base: created, used and dropped on main only. `event_del` runs after dispatch returned, so no callback is running and AUTOBLOCK cannot wait.
  - signal-hook's action: it runs in signal context on the main thread (mask, section 4). `Signals::drop` unregisters it. The registry waits for a running handler before it frees the action (registry lib.rs:703ff). The pipe it writes stays alive through the registry's Arc.
  - watchdir, inotify event and bridge timers: main only, dropped before the base. The bridge frees its events while the base is alive (RW-31b note, release_base paragraph).
  - SessionRef and the session: closed on main (unchanged). The `raw_speed_on_session_thread` closure is Send and touches only the session (unchanged).
- (c) No blocking libevent call under a lock. The new code holds no Rust lock around any libevent call: `RefCell` borrows are not locks, and `OnceLock` is only read. `Waker::wake` is a non-blocking eventfd write, and it is the only daemon call made under the session lock (the RPC callback runs inside the RPC handler). Today that call is `event_base_loopexit`. The 5-s waits in `report_status` happen inside a libevent callback, where libevent has released `th_base_lock`. They are unchanged.
- (d) DEV daemon.257 is fixed by construction. The base pointer is no longer stored anywhere the session thread can reach: the AtomicPtr goes, and the RPC user data is `&StopHandle`. The only cross-thread action left is `request()`. Its objects live in the Box until after the session thread is joined, so no ordering of RPC session-close against teardown can use a freed object. The unlocked-base data race of section 1 also goes. The DEV row is rewritten (daemon.257: "fixed by construction, RW-31e"), with the anchor kept at `StopHandle::request`.
- (e) No line in session_thread.rs is needed. `tr_evthread_init` is already `pub` (session_thread.rs:421), and this unit only calls it.

## 4. Signal behaviour against the reference daemon (Linux)
- Reference: on Linux with `sys/signalfd.h` (daemon/CMakeLists.txt:20-22), `sigprocmask(SIG_BLOCK, {HUP,INT,TERM})` and `signalfd` run on the main thread after the fork, before the session exists (daemon-posix.cc:58-78; daemon.cc:850). Every thread created later inherits the blocked mask. Children forked by subprocess-posix.cc:151/78 inherit it too. The signals are never unblocked. `cleanup_signals` closes the fd (daemon-posix.cc:118-132), so a signal during `tr_sessionClose` stays pending and is ignored.
- New mask discipline (one safe wrapper `set_signal_mask(how)` over `pthread_sigmask`):
  - Block on the main thread at today's position (daemon_posix.rs:73), before `Signals::new`. Threads created during start (session thread and its children) therefore inherit the blocked mask, as in the reference.
  - Unblock on the main thread only, immediately before `event_base_dispatch` (daemon.rs:854). Signals that arrived during startup (15-s lock wait, session init, torrent load) are delivered at that moment, written to the pipe, and handled in the first loop iteration. Today and in the reference, a readable signalfd is handled in the same first iteration.
  - Re-block on the main thread right after dispatch returns, before SigGuard drops. During shutdown, signals stay pending and ignored, as today.
- Order: standard signals coalesce in both designs. `signalfd` dequeues the lowest number first, one per callback. `Signals::pending()` returns them in ascending number (HUP 1, INT 2, TERM 15) within one callback. Pending HUP and TERM therefore give `reconfigure` then stop in both; only the number of loop iterations between them differs (DEV row).
- Actions and exit codes are unchanged: HUP calls `reconfigure` (deferred with `seen_hup` until the session exists, daemon.rs:692-697, 794-796); INT/TERM shut down and exit 0; any setup failure logs `Couldn't initialize daemon: {error} ({error_code})` and exits 1 (daemon.rs:738-743). The errno comes from the failing `pthread_sigmask`, `Poll::new`, `Signals::new` (io::Error raw_os_error), `event_new` or `event_add`, captured before any guard drops, as today.
- Children: std `Command` (subprocess_posix.rs:31) already resets the mask to empty in the child. Caught handlers reset to SIG_DFL at exec. Children see no change from today's port. The reference difference (children inherit a blocked mask) is pre-existing and not touched here.
- Fork order is unchanged: `spawn` forks, calls setsid and redirects stdio (daemon_posix.rs:132-148), and then `start()` installs signals in the child only. The reference calls glibc `daemon(1,0)` (daemon-posix.cc:142, HAVE_DAEMON). The port's fork path is pre-existing and not touched.
- Differences, for new DEV rows:
  - daemon_posix.006: signals arrive through signal-hook handlers and a self-pipe in a mio Poll, instead of signalfd. They are unblocked on the main thread during dispatch only. A thread that the main thread creates during dispatch (only possible through watch-dir `onFileAdded`) inherits an unblocked mask. A signal delivered there runs the handler, which is async-signal-safe, preserves errno and uses SA_RESTART, and the outcome is the same. Several pending signals are handled in one callback, in ascending order.
  - daemon.258: the daemon base is lock-enabled. An RPC session-close stops the loop at once, instead of at the next libevent wake (at most 1 s).
  - daemon.257 is rewritten (section 3 d).
- Platform note: the crate no longer calls `libc::signalfd`, which is Linux-only. Building the daemon on macOS becomes possible but is not a goal or a gate.

## 5. Tests
- Must pass unmodified: rw25_daemon.rs (all 7, including `rw25_sigint_exits_zero` :293, `rw25_sighup_reloads_settings` :309, `rw25_pidfile_and_shutdown_order` :251 for SIGTERM, `rw25_lock_contended_start_exits_1` :334), uns19_daemon.rs (2), bug50b_writers.rs (2), and the in-crate `pidfile_tests`, `error_tests` (daemon_posix.rs:169-187).
- Adapted in-crate tests (same name, every changed line listed in the unit record):
  - `ev_base_tests::stop_after_base_is_freed_is_a_noop` (daemon.rs:960-969). Lines 963, 964 and 967 change, because `rt.ev_base` and `EventBase::new(&AtomicPtr)` no longer exist:
    - 963 becomes `let base = EventBase::new().expect(..)` plus a SigGuard with a waker;
    - 964 becomes `assert!(rt.stop.waker.get().is_some())`;
    - 967 becomes `assert!(rt.stop.requested.load(..))`.
    Lines 965 and 968 (`rt.stop()` before and after the drop) stay. The property is kept: stop after teardown is a no-op that touches no freed object.
  - `sigfd_tests::sigfd_is_closed_once` (daemon_posix.rs:199-214). Line 202 changes: `SigGuard { ev: null, fd: sig_r.into() }` becomes `SigGuard::for_test(null, Poll::new())`, because the fd that SigGuard owns is now the Poll's epoll fd. Lines 200 and 213 change: the pipe that stood in for the signalfd is no longer needed, but the `later` pipe stays. The assertion at :212 is unchanged, and it still checks that the guard's descriptor is closed exactly once. The module name stays.
- New regression tests. "Fails before" is shown on 46d9a113 where it can be.
  - `stop_from_another_thread_ends_the_loop` (in-crate). Dispatch runs on the test thread with no status event; another thread calls `stop()`; dispatch must return within 2 s (10-s watchdog). Before: the base is unlocked and not notifiable, so dispatch never wakes and the test FAILS. After: the waker ends the loop at once.
  - `stop_racing_teardown_is_harmless` (in-crate, the stop-after-free test). A thread calls `stop()` in a tight loop while the main thread builds, dispatches and tears down the guards, 200 rounds. It runs under ASan in the cell gate. Before, it is a use-after-free with no deterministic failure (as RW-25 noted), so it only pins the property.
  - `rw31e_rpc_session_close_exits_zero` (new tests/rw31e_daemon.rs). An HTTP `session-close` (409 first, then with X-Transmission-Session-Id) gives exit 0 and `Closing transmission session... done.`. It passes before too; it pins the RPC path, which has no test today.
  - `rw31e_session_close_racing_sigterm`: 10 rounds of RPC session-close and SIGTERM sent together; each gives exit 0 within 30 s and the done line.
  - `rw31e_sigterm_during_startup_is_handled_after_start`. Daemon b waits on a's config lock, gets SIGTERM, then a exits, so b starts, handles the pending TERM and exits 0. This pins the mask behaviour of section 4 and passes before and after.
  - `rw31e_sighup_reopens_log_file`. Run with `-e log`, rename the file, send SIGHUP: a new `log` is created with the "Reloading settings" line (log rotation, daemon.rs:698-701).
  - `rw31e_main_thread_mask_during_dispatch`. Reads `/proc/<pid>/task/*/status`: SigBlk of the main thread lacks HUP/INT/TERM, and the session thread has them. This pins the mask discipline.
- Hang loops for the cell gate (D-19029 (4)), with stacks taken inside the Linux container (gdb image, `--cap-add SYS_PTRACE`, as C69):
  - The C84 form: the full libtransmission test binary, 60 serial and 30 parallel, watchdog stall 300 s.
  - Daemon loop: the daemon lib unit-test binary plus rw25_daemon plus rw31e_daemon, 100 serial and 30 with 4 test threads, watchdog stall 120 s. On a stall: `gdb -batch -ex 'thread apply all bt'` on the test binary and on every live `transmission-daemon` child, plus `/proc/<pid>/task/*/{stat,status}` (SigBlk and SigCgt lines). Kill that run only and continue.
  - A 500-round run of `rw31e_session_close_racing_sigterm`, set with an env knob (default 10), inside the container.
  - GDC smoke (SIGTERM, SIGHUP) as the plan row names it. Full `scripts/asan.sh test` (rc 0) on the final head.

## 6. Unsafe and files
- Estimate (count-unsafe lines): daemon_posix.rs 11 to about 8, daemon.rs 19 to about 18; net -3 (range -2 to -5).
  - Removed: `libc::read` (daemon_posix.rs:28), signalfd (:79), `OwnedFd::from_raw_fd` (:84), the cross-thread loopexit (daemon.rs:717).
  - Changed, not removed: the zeroed sigset and sigprocmask block (:67) becomes the `set_signal_mask` wrapper; `on_rpc_callback`'s dereference (:597) now targets the Sync `StopHandle`; the signal callback dereference (:23).
  - Moved: one `event_base_loopexit`, now inside the main-thread poll callback; event_new, event_add and the del/free of SigGuard.
- The gonogo estimate of about -13 assumed the base goes. The rest (base new/dispatch/free, status event new/add/del/free and its callback, poll-fd event: about 9) moves to RW-31f.
- UNS-19 rest (PLAN-units-unsafe.md:167):
  - raw receivers: `*mut tr_daemon` already went in RW-25. The `&DaemonRt` RPC dereference goes by construction; the user data becomes `&StopHandle`.
  - libevent: the signal part goes; the base and status event stay until RW-31f.
  - FILE*: already gone (C58, LogSink).
  - CtorGuard: not touched (onFileAdded and run still pair `tr_ctorNew` with `tr_ctorFree`). It stays an open rest.
- Files the code worker touches:
  - crates/daemon/src/daemon.rs and crates/daemon/src/daemon_posix.rs;
  - crates/daemon/Cargo.toml and Cargo.lock;
  - vendor/signal-hook-mio, vendor/signal-hook, vendor/signal-hook-registry, vendor/errno (new);
  - crates/daemon/tests/rw31e_daemon.rs (new) and docs/audit/crates.md;
  - DEVIATIONS.md (daemon.257 rewritten, daemon.258 and daemon_posix.006 new) and DECISIONS.md (C87 range), LEDGER.csv (RW-31e row);
  - ci-logs/gr-C87-RW-31e-*.
  - No file in crates/libtransmission is touched.

## 7. Open questions for the reviewer and OWNER
1. The plan row says "event base guard goes". This note reads it as the publish-and-clear AtomicPtr guard, which goes. The base itself stays because of the watch dir. Is RW-31f the right home for the daemon's final flip (daemon.rs added to RW-31f's file list)?
2. Versions: signal-hook 0.3.18 and signal-hook-mio 0.2.5 (mature line), or 0.4.6 and 0.3.0 (newest, 3 weeks old)? errno pinned to 0.3.14?
3. The mio feature unification (`net`, `log`) reaches libtransmission's mio build. Is a separate note needed in crates.md only, or a G0 re-run, which the cell gate runs anyway?
