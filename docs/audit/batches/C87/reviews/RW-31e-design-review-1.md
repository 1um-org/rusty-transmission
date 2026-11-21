# RW-31e design review 1 (opus reviewer, C87)

Input: `docs/audit/batches/C87/RW-31e-design.md` at b00d2c06. Code read at the same commit (= `port` 46d9a113 for code): crates/daemon/**, crates/libtransmission/src/{session_thread.rs, session.rs, timer_ev.rs, watchdir_inotify.rs, verify.rs, subprocess_posix.rs, shim/strings.rs}, vendor/mio, upstream/daemon/daemon.cc and daemon-posix.cc, scripts/asan.sh, and the signal-hook-registry 1.4.8 source (cargo registry cache, the version the note pins).

## Verdict: REJECT (design sound; 5 required changes, all in the note, no redesign)

The architecture is right: the daemon keeps its libevent base until RW-31f, the base becomes lock-enabled, signals go through a daemon-owned `mio::Poll` bridged as one EV_READ|EV_PERSIST event, and the session thread can only reach a `Sync` `StopHandle` (AtomicBool + Waker). That removes DEV daemon.257 by construction. It also removes the unlocked-base data race that the note found. I checked that finding and it holds: `EventBase::new` runs at daemon.rs:729, the first `tr_evthread_init` runs inside `tr_sessionInit` (session_thread.rs:403-406, daemon.rs:757), and upstream has the same order (daemon.cc:847 against tr_sessionInit later). The note's line references in sections 1 and 5 hold, with one small slip: `pidfile_tests` is in daemon.rs:941-952, not daemon_posix.rs. Five points must be in the note before code. Points 1 and 2 are the threading/lifetime class that rejected RW-31b twice.

## Required changes

1. **The poll-fd callback's state: owner, address and `&mut` access are not specified.**
   - The new callback needs `&mut mio::Poll` and `&mut Events` (`Poll::poll(&mut self, ..)`), `&mut Signals` (`pending(&mut self)`), the base pointer for `event_base_loopexit`, and `&DaemonRt` for `reconfigure` and `stop`.
   - The callback `arg` is the only way in. Today the arg is the boxed `DaemonRt` (daemon_posix.rs:92), and the guard is built in `setup_signals` and then moved into `Live` (daemon.rs:734, `live.sig = Some(sig)`). If the new arg points into `SigGuard` (its Poll or Signals), that move leaves libevent with a dangling pointer.
   - The note must name the arg. For example: a `Box<SigState { poll, events, signals, base, rt }>` created before `event_new`, never moved, and freed only after `event_del` + `event_free` in `SigGuard::drop`.
   - It must also give the aliasing argument for forming `&mut` inside the callback: main thread only, and no other borrow is live while dispatch runs.
   - It must say that `Events` has capacity of at least 2 (the SIG and WAKE tokens), or that the callback loops.
   - The unblock/re-block pair must be an RAII guard, so an early return or panic cannot leave the main thread unblocked. The re-block must also stay ordered before `Signals` drops. Reason: registry `unregister` stores new data through the half-lock, and its writer spins until every handler reading the old data has returned (half_lock.rs:15-18, 182-186). With main blocked, main cannot interrupt itself there.
   - The unsafe estimate in section 6 must be recounted with this arg, because it adds at least the callback's deref and the box handling.

2. **In-process tests must not register HUP/INT/TERM actions, and every watchdog must use SIGKILL.**
   - Facts (signal-hook-registry 1.4.8):
     - lib.rs:694-702: `unregister` does *not* restore the previous disposition. After the last action is removed, "the program will effectively ignore `SIGTERM`".
     - lib.rs:266-268: `Prev::execute` skips SIG_DFL.
   - The note adapts `stop_after_base_is_freed_is_a_noop` to build "a SigGuard with a waker" (note 5, line 963). Its new `stop_from_another_thread_ends_the_loop` and `stop_racing_teardown_is_harmless` also build guards in the lib test binary. If those guards hold a real `Signals` for HUP/INT/TERM, the whole `daemon` lib test binary ignores SIGTERM and SIGINT from then on.
   - scripts/asan.sh:134 runs each test binary as `timeout "$tmo" "$exe"`, which sends SIGTERM. A hung test then hangs the full-ASan gate instead of failing it as a timeout. The note's hang-loop "kill that run only" has the same problem.
   - Required:
     - `SigGuard` takes its signal set as a parameter. Production passes HUP/INT/TERM. In-crate tests pass none (Poll + Waker only) or a harmless signal such as SIGUSR2, raised with `pthread_kill` on the test's own thread.
     - The note states that no in-crate test installs an action for HUP, INT or TERM.
     - The hang-loop watchdog for every test binary and daemon child uses SIGKILL, after the gdb stack capture.
   - Add to DEV daemon_posix.006: after `SigGuard` drops, HUP/INT/TERM stay caught and are ignored until exit. The outcome equals the reference, where they are blocked and never read, but the mechanism differs.

3. **Two of the new tests are under-specified. As written, one is vacuous and one cannot be built.**
   - (a) `stop_from_another_thread_ends_the_loop` cannot "FAIL before" as described. "Dispatch runs on the test thread with no status event": on 46d9a113 a base with no pending event makes `event_base_dispatch` return 1 at once (libevent event_base_loop, "no events registered"). The test would then pass vacuously. The "before" form must register a persistent event, for example today's `setup_signals` signalfd event on the test thread (Linux container). The note must spell out that before-variant and where it ran.
   - (b) `stop_racing_teardown_is_harmless` "builds, dispatches and tears down the guards, 200 rounds". `StopHandle.waker` is a `OnceLock`, so from round 2 `set` fails, and the old waker points at round 1's closed Poll. The note must say:
     - that each round uses a fresh `StopHandle` (or `DaemonRt`) shared with the stopper thread by a scoped borrow;
     - what production does on a failed `set` (it cannot happen, since `start()` runs once per `DaemonRt`: name it unreachable and say how it is handled).
   - (c) `rw31e_main_thread_mask_during_dispatch` should assert that every non-main task blocks HUP/INT/TERM in a run with no watch dir and no torrents. "The session thread has them" names no way to identify that thread: std threads are unnamed, so every task's `comm` is the process name.

4. **The "only through onFileAdded" claim about unblocked threads is wrong or unproven, and EINTR exposure on the main thread is not listed.**
   - Section 4 and the daemon_posix.006 row say a thread created by the main thread during dispatch is "only possible through watch-dir `onFileAdded`". Main-thread work during dispatch also includes:
     - `reconfigure` → `tr_sessionReloadBlocklists`, which runs on the caller's thread (session.rs:7438-7443);
     - `onFileAdded` → `tr_torrentNew` (daemon.rs:303, which runs on the caller's thread, torrent.rs:5190ff). That path can reach the detached verify worker spawn (verify.rs:624). That thread is long-lived, so it keeps an unblocked mask after dispatch ends.
   - The note must list the spawn sites reachable from the main thread during dispatch (`std::thread::spawn` sites: verify.rs:624, webseed.rs:787, file_capacity.rs:640, port_forwarding_upnp.rs:519/1165, web.rs:736, rpcimpl.rs:2377, subprocess_posix.rs:46), or bound them. It must then state the consequence correctly: process-directed HUP/INT/TERM may run the handler on such a thread at any time, including during shutdown, and the outcome is still the same.
   - It must also say that main-thread syscalls during dispatch can now be interrupted. Handlers use SA_RESTART (registry lib.rs:187), but epoll_wait, nanosleep and timed futex waits are never restarted. Each one must be shown to retry or to be harmless:
     - libevent epoll (handles EINTR);
     - the bridge's zero-timeout poll (timer_ev.rs:769 returns early, and the level-triggered outer event fires again);
     - std sleep and `recv_timeout` in `report_status` (daemon.rs:415, retried by std);
     - the stdio and log writes.
   - Today's port has none of this: signals are blocked in every thread.

5. **Build change outside the daemon: record it and decide.**
   - libtransmission asks for `mio` with `default-features = false, ["os-poll","os-ext"]` (crates/libtransmission/Cargo.toml:19). signal-hook-mio adds `net` and, through mio's defaults, `log` (vendor/mio/Cargo.toml:79 `default = ["log"]`).
   - With `resolver = "2"`, features are unified per invocation. `cargo test -p libtransmission` therefore builds a different mio, and so a second libtransmission artifact set, from `cargo test -p daemon` or `--workspace`. That is extra disk and build time on a small-disk host, and a cache split in the gate runs.
   - Behaviour change: none. No `log` logger is installed anywhere (no `set_logger` in crates/ or tools/), so mio's log calls are no-ops.
   - Required: the note records a `cargo tree -e features -i mio` comparison of the two invocations. It then either:
     - aligns libtransmission's mio feature list with the unified set (one Cargo.toml line; not session_thread.rs, so condition (e) is untouched; the note's "No file in crates/libtransmission is touched" is then amended); or
     - states why the split is accepted. That answers open question 3: a G0 re-run alone does not show the split.

## Checks that pass (no change needed)

- (3) stop() after the Poll and Waker drop. The Waker lives in `DaemonRt.stop`, boxed in `tr_main` (daemon.rs:918), and is dropped only after `spawn` returns. `tr_sessionClose` returns only after `Box::from_raw(session)` (session.rs:6810), whose session-thread drop joins the thread (session_thread.rs:532). So a `request()` after `SigGuard` drop writes to an eventfd that the Waker still owns (vendor/mio/src/sys/unix/waker/eventfd.rs:21-62). EFD_NONBLOCK makes it a non-blocking write, and nothing watches the fd any more: harmless. Store(Release) before wake, and load(Acquire) after poll, leave no lost-wakeup window. daemon.257 is fixed by construction.
- (4) Lock-enabled base. `tr_evthread_init` is a `Once` (session_thread.rs:421-429), so an earlier call is idempotent. Calling it before any base also follows libevent's own rule, which today's order breaks. Afterwards every daemon-base call is on the main thread, so AUTOBLOCK never waits. The bridge's `ev_ctl` under `state` uses `event_add`/`event_del_noblock` on its own thread (timer_ev.rs:500-515). The bridge frees its events with the lock dropped (:812-822). The bridge Arc dies with the watch dir before the base, as daemon.rs:801/804 order it. The inotify bufferevent has no BEV_OPT_THREADSAFE (watchdir_inotify.rs:214). I found no lock-order cycle with the session thread: the only session→daemon call is `Waker::wake`, and the main→session waits run inside callbacks with `th_base_lock` released.
- (2) Mask discipline. Block before the session thread is spawned, unblock only around dispatch, re-block before teardown: this is correct for process-directed signals (the kernel delivers to a thread that does not block the signal). Signals pending during startup are delivered when the mask is unblocked and handled in the first iteration, so nothing is lost. Order (ascending), actions and exit codes match the reference on Linux. Children: std `Command` (subprocess_posix.rs:31) resets the mask, and exec resets caught handlers, as the note says. A simpler form is not better: never unblocking makes signal-hook deaf, and an always-unblocked main thread adds EINTR during startup and `tr_sessionClose`.
- (5) Crates. registry 1.4.8 has `ErrnoGuard` at lib.rs:342/391/430-441 and depends on `errno >=0.2,<0.4`, so the 0.3.14 pin is compatible. 0.3.x/0.2.5 is a reasonable pick (open question 2). Suggestion: add a direct `signal-hook-registry = ">=1.4.8"` line to crates/daemon/Cargo.toml so that "must be 1.4.8" is enforced and not just a lockfile fact.
- (6) D-697. The existing tests named stay unmodified (rw25 has 7 tests, lines 251/293/309/334 confirmed). The two adapted in-crate tests list their changed lines with reasons. Hang loops meet D-19029 (4) once point 2 is fixed.
- Open question 1: yes, RW-31f is the right home for the base, the status event and the poll-fd event, and daemon.rs and daemon_posix.rs must be added to RW-31f's file list (PLAN-units-rewrites.md:276 lists neither).
