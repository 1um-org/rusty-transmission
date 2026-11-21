# RW-31e design review 2 (opus reviewer, C87)

Input: `docs/audit/batches/C87/RW-31e-design.md` at 112d2089 (revision 2), against review 1 (`RW-31e-design-review-1.md`, 5daf326b). Code read at 112d2089 (no code diff against `port` 46d9a113 under crates/, scripts/, vendor/, Cargo.*): crates/daemon/src/{daemon.rs, daemon_posix.rs}, crates/libtransmission/Cargo.toml, watchdir*.rs and timer_ev.rs (grep), `ci-logs/C87-RW31e-cargo-tree.log`, the cargo registry sources of mio 1.2.5 and signal-hook-registry 1.4.8. Binding: D-19029, D-697.

## Verdict: REJECT (3 required changes; the architecture stays, one mechanism is replaced by a simpler one)

Review 1's changes 2, 3(b), 3(c) and 5 are met in substance. Change 1 is met except for one contradiction (required change 2 below). Change 3(a) is only half met (required change 3). Change 4 is met for the mask scheme the note chose, but that scheme is not the simplest correct form; the brief requires the simpler form when one exists (required change 1).

## Required changes

1. **Replace "unblock around dispatch, re-block in every daemon callback" with one dedicated signal thread; main never unblocks.**
   - Today's scheme (note lines 37, 43-46): a `MaskGuard` type, unblock around `event_base_dispatch` (daemon.rs:854), `MaskGuard::block()` in three callbacks (poll-fd, `periodic_update_cb` daemon.rs:590-592, the handler closure daemon.rs:824). Its correctness rests on two invariants that no compiler or test enforces:
     - every future daemon callback (and RW-31f's loop) must re-block;
     - the libtransmission code that runs unblocked (watchdir_*.rs, timer_ev.rs) must never spawn a thread. It has no `thread::spawn` today (grep at 112d2089: none), but it is another track's file.
     It also brings new EINTR exposure on main, for which line 46 has to argue syscall by syscall.
   - Simpler correct form, required:
     - Main blocks HUP/INT/TERM once, at today's position (daemon_posix.rs:73, before `Signals::new` and before `tr_sessionInit` spawns the session thread at daemon.rs:757). It never unblocks, as in the reference (daemon-posix.cc:58-78).
     - After `Signals::new` succeeds, `SigGuard::new` (only when `sigs` is non-empty, so in-crate tests never get it) spawns one std thread with a fixed name (`std::thread::Builder::name`, so its `comm` names it; small stack). The thread inherits the blocked mask. It unblocks the set for itself only (`pthread_sigmask(SIG_UNBLOCK)`) and then `park()`s in a loop.
     - The thread holds no reference, is never joined, and ends with the process. A spawn failure is a setup failure: its errno goes to "Couldn't initialize daemon", exit 1.
     - Order: block → `Signals::new` (handlers installed) → spawn. A signal that arrives before the thread unblocks stays pending process-wide and is delivered at the unblock, so nothing is lost and no default action can run.
   - What changes in the note:
     - `MaskGuard`, the per-callback block, the spawn-site bound and the EINTR paragraph go. Main's mask equals the reference at every point, so nothing changes for EINTR on main.
     - Every thread except the signal thread blocks the three signals for its whole life, by inheritance from main.
     - Handlers run only on the signal thread. They write the self-pipe, and main handles the signals in the poll-fd callback exactly as in 2.2, steps 1-3. Order (ascending `pending()`), actions and exit codes stay as section 2.5 states.
   - What the note must state:
     - D-19029 (b): `Signals` drops on main and may wait in the registry half-lock (half_lock.rs:15-18, 182-186) for a handler that is running on the signal thread. The wait is bounded: the handler only writes the pipe. Main cannot interrupt itself, because it is blocked.
     - After the drop, HUP/INT/TERM are delivered to the signal thread and ignored (registry lib.rs:694-702 does not restore the disposition), as the daemon_posix.006 text already says.
     - daemon_posix.006 adds: a thread-directed HUP/INT/TERM sent to main (tgkill) stays pending and unread. The reference's signalfd would read it. Process-directed signals (`kill`, Ctrl-C to the process group, `docker stop`) are unaffected.
     - Section 2.4 (D) records why the dispatch-window scheme was dropped.
   - Test (c) is restated:
     - Main blocks all three in every sample.
     - Exactly one task (comm = the thread's name) blocks none of them.
     - Every other task blocks all three.
     - Before the change, no task has them unblocked, so the test fails for a real reason.
     - The watch-dir/verify phase may stay; tests may be added.
   - Unsafe recount: the `MaskGuard` `pthread_sigmask` block goes; one `pthread_sigmask` block in the thread body comes in; the net is about the same.
   - RW-31f then needs no mask change when it swaps dispatch for `poll.poll`.

2. **`SigState` field order contradicts the stated drop order.**
   - Note line 27 declares `struct SigState { poll, events, signals, base, rt }`. Rust drops fields in declaration order, so `drop(Box::from_raw(state))` (line 29) drops `poll` (closing the epoll fd) *before* `signals`. Line 29 states the opposite ("drops `signals` ... before `poll`").
   - Required: declare `signals` first (then `events`, `poll`, `base`, `rt`), or drop the fields explicitly in `SigGuard::drop`. In either case, state the order in a comment on the struct.

3. **Test (a) `stop_from_another_thread_ends_the_loop`: thread roles and the cross-thread entry are unspecified, so the before-variant cannot fail as written.**
   - Note line 81 puts dispatch on the test thread and names "a 10-s `recv_timeout`" without saying which thread holds it.
     - If the test thread is stuck in dispatch (the expected before-behaviour), nothing fails the test: the binary hangs until the outer `timeout` in scripts/asan.sh:134.
     - A panic in the stopper thread does not fail a test unless that thread is joined, and the join would wait on the hang.
   - `DaemonRt` is `!Sync` (Cell/RefCell fields, daemon.rs:175-183), so the before-variant stopper cannot borrow `&rt` to call `rt.stop()`.
   - Required, for both variants:
     - A spawned thread creates the base and the guard, dispatches, and sends dispatch's return code on a channel.
     - The test thread holds the channel's `recv_timeout(10 s)` and panics on timeout. The hung thread is left to process exit, so the `DaemonRt` is `Box::leak`ed.
     - The stopper reaches the daemon through the production entry `on_rpc_callback(null, TR_RPC_SESSION_CLOSE, null, arg)` (daemon.rs:594-600), with `arg` passed as an address (a `usize` or Send wrapper). Before, `arg` = `&DaemonRt`; after, `&StopHandle`.
     - Expected results: before, a timeout (fail); after, return code 0 within 2 s.
   - Log the before-run as the note says (`ci-logs/gr-C87-RW-31e-before.log`).

## Checks that pass

- (Review 1, change 1) `SigState` behind `NonNull` from `Box::into_raw`, never moved; `SigGuard` holds no `Box`; freed after `event_del`/`event_free`; setup failure goes through the same drop. The aliasing argument (main only, no nesting, no accessor), `Events` capacity 4, and the unreachable `OnceLock::set` handled as exit 1 are all correct. The Waker outlives the Poll in `DaemonRt.stop`; a late wake is a non-blocking eventfd write (review 1, check (3)).
- (Change 2) Line 75: no in-crate test registers HUP/INT/TERM (`SigGuard::new(.., &[])`, SIGUSR2 via `pthread_kill`). Line 85: SIGKILL after the gdb capture, never SIGTERM. The daemon_posix.006 addition is at line 57. With required change 1, in-crate tests also spawn no signal thread.
- (Change 3) (b) Each round gets a fresh `DaemonRt` and a scoped `&rt.stop` (`StopHandle` is Sync), so the stopper's loop wakes the round's own Poll. (c) The main task is identified by tid == pid.
- (Change 5 / item d) The log confirms the split in B and its removal in D: all three invocations show `default log net os-ext os-poll` (cargo-tree log lines 210/237/268). C stays split because `default` is part of the feature set.
  - Behaviour: none. mio's `log` calls are `#[cfg(feature = "log")] log::$level!` (mio-1.2.5/src/macros.rs:92-93). No `set_logger` / `set_boxed_logger` / env_logger exists in crates/, tools/ or vendor/ outside `vendor/log`, so the max level stays Off and every call short-circuits. `net` only adds types.
  - Lockfile: `log` 0.4.35 is already locked (Cargo.lock:263, via bindgen). Option B already pulls mio's defaults, so D adds no lock entry beyond B.
  - Accepting the split would cost a second mio + libtransmission artifact set per mixed invocation on a small disk. D is the right choice, and one Cargo.toml line is in scope (not session_thread.rs, D-19029 (e)).
- (e) Unsafe: today daemon_posix.rs 11 and daemon.rs 19 `unsafe` occurrences (grep). The recount at line 88 (net about 0) is plausible; adjust for required change 1. The file list at line 90 is complete for the design; required change 1 touches only daemon_posix.rs.
- D-19029 (a) lock-enabled base via `tr_evthread_init` before `EventBase::new`, (c) no blocking libevent call under a lock, (d) daemon.257 gone by construction (no base pointer reachable from the session thread), (e) no session_thread.rs line: all hold as stated in section 3.
- D-697: the unmodified tests are named, and the two adapted in-crate tests list their changed lines (lines 76-79).
