# RW-31e fixer note (C87, code worker)

Design: `RW-31e-design.md` revision 3 plus the 6 notes of review 3. Base ca58fc18.

## What changed
- daemon_posix.rs: signalfd is gone. `SigGuard::new(base, rt, sigs)` blocks `sigs` on main (once, before any thread), creates a `mio::Poll`, and when `sigs` is non-empty creates `signal_hook_mio::v1_0::Signals`, registers it (token SIG) and spawns the parked `tr-signals` thread (128 KiB; it unblocks the set for itself only). Then a `mio::Waker` (token WAKE) goes into `DaemonRt.stop`. The state (`SigState { signals, events, poll, base, rt }`, with a drop-order comment) sits behind `Box::into_raw`; `SigGuard { ev, state: NonNull }`; the drop deletes and frees the event, then frees the state. `poll_fd_cb` drains the Poll, collects `pending()` and sorts it (review 3, note 1), handles HUP/INT/TERM, and calls `event_base_loopexit` on its own base when the flag is set. The SIGPIPE window on drop is stated in the code comment and DEV row (note 2).
- daemon.rs: `StopHandle { requested: AtomicBool, waker: OnceLock<mio::Waker> }` replaces `ev_base: AtomicPtr`. The RPC user data is `&StopHandle`, so the session thread never forms `&DaemonRt`. `stop()` = `self.stop.request()`. `EventBase` keeps only `base`. `start()` calls `tr_evthread_init()` before `EventBase::new` (lock-enabled base).
- Cargo: daemon gets mio (`os-poll`, `os-ext`, `net`), signal-hook 0.3.18, signal-hook-mio 0.2.5 (`support-v1_0`), and `signal-hook-registry >=1.4.8`. libtransmission's mio line follows option D (defaults on, plus `net`). `cargo tree -e features -i mio` shows the same set for `-p libtransmission`, `-p daemon` and `--workspace` (`ci-logs/gr-C87-RW-31e-mio-features.log`). Cargo.lock only adds errno 0.3.14, signal-hook 0.3.18, signal-hook-mio 0.2.5 and signal-hook-registry 1.4.8, and adds mio's `log` dependency edge. Vendored with `cargo vendor --locked vendor` in the dev container.
- The vendor run also changed 32 tracked files in existing vendor directories. These were cargo-version artefacts only: a `"$comment"` key in 31 `.cargo-checksum.json` files, and the `.gitignore` under `vendor/unicode-ident/tests/fst/` was dropped. No crate source changed. I restored them with `git checkout -- vendor`. `git status vendor` then showed only the 4 new directories.
- Records: DEV daemon.257 rewritten (fixed by construction). New rows: DEV daemon.258 (lock-enabled base) and DEV daemon_posix.006 (signal mechanism). WITHDRAWN daemon_posix.002 (the signalfd read assert is gone). daemon_posix.003 is kept. devcheck: 0 findings.
- Not done here (outside this worker's file list, left to the COORD): the `docs/audit/crates.md` paragraph for the 4 crates, DECISIONS/LEDGER rows, and the RW-31f file list in `docs/audit/PLAN-units-rewrites.md` (review 3, note 5). Also left to the COORD: the hang loops, full ASan and the 500-round race loop from design section 4. The race loop can be run with `RW31E_RACE_ROUNDS=500`.

## Unsafe (scripts/count-unsafe.sh, `unsafe` keywords outside comments and strings)
| file | before (ca58fc18) | after | production only (before, then after) |
|---|---|---|---|
| crates/daemon/src/daemon.rs | 19 | 21 | 19, then 18 (cross-thread loopexit gone; the RPC deref now targets StopHandle). The +3 are in the new test module `rw31e_tests`: the `send_addr` fn, its `Box::from_raw`, and `event_base_once` |
| crates/daemon/src/daemon_posix.rs | 11 | 14 | 11, then 14. Removed: signalfd `read`, `signalfd`, `OwnedFd::from_raw_fd`. Added: the `&mut SigState` deref, the `&*rt` deref, `Box::from_raw`, `NonNull::as_ref` for the epoll fd, `pthread_sigmask` (shared by block and unblock), and `event_base_loopexit` (moved in from daemon.rs) |
Production net: +2, at the top of the design's range (-1 to +2). Every `unsafe` has its SAFETY line (count-unsafe rc 0).

## Test evidence (Linux dev container)
- Before (pre-change daemon code with the new tests added; `ci-logs/gr-C87-RW-31e-before.log`):
  - `stop_from_another_thread_ends_the_loop` (before-variant: `EventBase::new(&rt.ev_base)`, `setup_signals`, `&DaemonRt` address) FAILED with "dispatch did not return within 10 s".
  - `rw31e_signal_mask_per_thread` FAILED with "expected exactly one tr-signals task" (3 tasks, all blocking).
  - The other 4 rw31e tests passed, as the design expects.
  - The address is sent from a one-shot zero-timeout event inside dispatch (review 3, note 3), so the before-run cannot pass by an early stop.
- After (`ci-logs/gr-C87-RW-31e-after.log`):
  - `cargo test -p daemon` rc 0: lib 7, bin 0, bug50b_writers 2, rw25_daemon 7, rw31e_daemon 5, uns19_daemon 2 (23 tests).
  - `cargo build --workspace --tests` rc 0; `cargo fmt --all --check` rc 0; `cargo clippy -p daemon --tests` 0 warnings; `cargo deny check advisories` ok (`ci-logs/gr-C87-RW-31e-deny.log`); `ci-logs/gr-C87-RW-31e-vendor-build.log`.
- Test (c), phase 2: 156 samples from the drop until 2 s after `.added`. The task count stayed at its baseline of 4, so no extra thread was sampled. Seeing the verify thread is best effort (review 3, note 4). Every sample passed the mask property. Superseded by fix round 1 below: no verify ran at all (a complete new torrent is a new seed).

## Fix round 1 (code review 1 REJECT, cross-thread review 1 ACCEPT)
- Change 1: test (c) phase 2 sets `torrent-added-verify-mode: "full"` in the settings.json phase 1 saved, so the add queues a full verify of the 64 MiB, samples until 2 s after `.added` and until a task beyond the baseline was seen (60 s limit), and asserts `max_tasks > baseline`; `check_masks` still checks every sampled task (main and all but `tr-signals` block HUP/INT/TERM). After: 150 samples, baseline 4, max 5, pass. Before: pre-change code fails at phase 1 (no `tr-signals`); unit code with the old phase-2 setup (default "fast") fails the new check (baseline 4, max 4). Both in `ci-logs/gr-C87-RW-31e-before.log`, after-run in `ci-logs/gr-C87-RW-31e-after.log`. Only the new test file changed; src edits are comments, so the sigparity log was not re-run.
- Notes: DEV daemon_posix.003 anchor 102 -> 110 (devcheck 0 findings); stale comments fixed (daemon.rs header, the Box comment in `tr_main`, the `stop()` comment in `stop_after_base_is_freed_is_a_noop`; daemon_posix.rs `Box::into_raw` -> `Box::leak` wording in four comments).
- Left for later (cross-thread review 1 notes 2-4): `SigState.base` raw pointer, valid by drop order not by type -> one line in the RW-31f brief (RW-31f removes both objects); the LeakSanitizer claim for the parked `tr-signals` thread is proven only by the cell's full `scripts/asan.sh test` (a daemon exit status 23 there would be this); RW-31d: if the RPC server leaves the session thread, that thread must be joined inside `tr_sessionClose` so the `&StopHandle` user data stays valid.
- Test (a), after-variant: the test calls `tr_evthread_init` itself, as start() does. The pass does not depend on that call, because the stop arrives through the Waker.
- Signal parity against the reference (`ci-logs/C87-sigparity-RW31e.log`, harness from 8186d6c9): HUP, INT, TERM and TERM2 match the base log `ci-logs/C87-sigparity-base.log`. Every fact matches (exit 0, pid file removed, settings saved). The only DIFF is the same 6 pre-existing startup stdout lines; paths, timestamps and blank lines also differ. The run used the unit code before two final edits: a code comment, and removal of an unused test-only accessor. Neither changes behaviour.

## session_close fix
Analysis: `RW-31e-session-close-analysis.md` (fix A). Base 96c3c8ae.
- Code (daemon.rs only): `on_rpc_callback` calls the new `StopHandle::request_deferred` (an AtomicBool store, Release; no Waker wake). `periodic_update_cb` (main, 1 s), after `periodic_update()`, calls `rt.stop.request()` when the flag is set (same-thread Waker wake; the poll-fd callback loop-exits). Signals unchanged: SIGINT/SIGTERM go through `rt.stop()` -> `request()` -> immediate loopexit in the same poll-fd callback, as the reference's signalfd handler calls stop() on main (daemon-posix.cc:50). The poll-fd callback still reads the flag on every call, so a signal wake also takes a pending RPC stop. Anchors: `[deviation: daemon.259]` (2), `[upstream-bug: UB-daemon-001]`.
- D-19029 kept: base lock-enabled; the session thread only does an atomic store on `&StopHandle` (no Waker call, no libevent call, no lock); no cross-thread drop; daemon.257 still fixed by construction (no base pointer reachable from the session thread). The Waker is now used by main only (kept for RW-31f).
- Unsafe: production unchanged (the `periodic_update_cb` body is the same raw deref, now bound to a name). Tests: +3 in `rpc_stop_takes_effect_at_the_next_status_tick` (`event_new`, `event_base_once`, `event_add`), +2 in rw31e_daemon.rs `start_pinned` (affinity read and set-up, `pre_exec`); `stop_from_another_thread_ends_the_loop` got no new one (typed `&'static StopHandle` channel). Each has its SAFETY line.
- Records: DEV daemon.257 and daemon.258 text updated (RPC stop deferred to the status tick; signal stop immediate); new DEV daemon.259; UPSTREAM_BUGS UB-daemon-001 (upstream notifies stop before the session_close reply is written; evhttp_free can drop the buffered reply; hidden by the 1-s tick). Test line changes: `RW-31e-test-changes.md`, section "session_close fix".
- Before (`ci-logs/gr-C87-fixA-before.log`, production code of 96c3c8ae + the new tests): `rpc_stop_takes_effect_at_the_next_status_tick` FAILED (loop ended 201 ms after the add, 77 us after the stop); `RW31E_CLOSE_ROUNDS=200 rw31e_session_close_always_answers_200` FAILED, 51 of 200 rounds lost the 200 (status 0, 0 bytes, exit 0).
- After (`ci-logs/gr-C87-fixA-after.log`): `cargo test -p daemon` rc 0, 25 tests (lib 8, bin 0, bug50b_writers 2, rw25_daemon 7, rw31e_daemon 6, uns19_daemon 2); `RW31E_CLOSE_ROUNDS=200` 0 of 200 failed. fmt --all --check rc 0; clippy -p daemon --tests 0 warnings; devcheck 0 findings.
- Signal parity: `ci-logs/C87-sigparity-fixA.log` (harness from 8186d6c9).

## Fix A records (D-19041)
- `ci-logs/C87-sigparity-fixA.log` header shows head 96c3c8ae because it ran on the uncommitted fix-A tree, before commit 8aa11a79.

## Left for RW-31f
- stale comment daemon.rs:183 (says a stop is a flag plus a Waker wake; the RPC path is now a flag alone). Not edited here: code is frozen for this unit.
