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
- Test (c), phase 2: 156 samples from the drop until 2 s after `.added`. The task count stayed at its baseline of 4, so no extra thread was sampled. Seeing the verify thread is best effort (review 3, note 4). Every sample passed the mask property.
- Test (a), after-variant: the test calls `tr_evthread_init` itself, as start() does. The pass does not depend on that call, because the stop arrives through the Waker.
- Signal parity against the reference (`ci-logs/C87-sigparity-RW31e.log`, harness from 8186d6c9): HUP, INT, TERM and TERM2 match the base log `ci-logs/C87-sigparity-base.log`. Every fact matches (exit 0, pid file removed, settings saved). The only DIFF is the same 6 pre-existing startup stdout lines; paths, timestamps and blank lines also differ. The run used the unit code before two final edits: a code comment, and removal of an unused test-only accessor. Neither changes behaviour.
