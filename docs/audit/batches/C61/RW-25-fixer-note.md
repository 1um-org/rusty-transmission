# RW-25 fixer note (D-6730), cell C61

Status: done. Modules `crates/daemon/src/daemon.rs` (daemon.h + daemon.cc) and `daemon_posix.rs` declared rewritten (PLAN §4): `//@ rewritten-from:` markers, `//|` lines dropped. `last-1to1:f9bdbbf2` for both files (`git show f9bdbbf2:crates/daemon/src/daemon.rs`).

## Changes
- `DaemonRt` replaces `tr_daemon`: Box-stable, Cell/RefCell fields (`ev_base`, `session`, `seen_hup`, `log_stream`), settings/config dir immutable once running. One trampoline per C callback (`periodic_update_cb`, `handle_signals_cb`, `on_rpc_callback`), each a shared `&DaemonRt`; no `*mut tr_daemon` receivers, no `unsafe fn` receivers.
- `start(&self) -> Result<(), StartError>` (Init, ConfigDirContended, Unreachable; message logged before returning, exit 1). Guards: `EventBase`, `SigGuard` (OwnedFd + event), `TimerEvent`, `SessionGuard` (Drop saves, then closes with 15 s), `PidFile` (Drop removes), held in `Live` (field order = 1:1 shutdown order). Shutdown order kept: `Closing transmission session...`, watch dir, status event, signals, base, save+close, pump log, ` done.`, pid file. `goto CLEANUP` paths (event create/add/dispatch failure) still log and shut down normally, returning 0 as before.
- `init -> Result<(), Exit(code)>`, `spawn -> Result<i32, tr_error>`, `tr_main` owns `Box<DaemonRt>`.
- `parse_args`: tables `TOGGLES` (22 no-arg options incl. the deprecated 811..813), `STRING_OPTS` (11), `NUMBER_OPTS` (4), `apply_option` for 953/810/830-832; d/e/f/g/V/unknown stay in the loop. Each flag writes the same key/value as before (golden test).
- `SessionRef` (Copy newtype) wraps the `unsafe fn` session API (libtransmission unchanged); `onFileAdded` and the speed probe take it.
- posix: signal read uses a 128-byte buffer (no `zeroed` siginfo), one block builds+blocks the mask, fork/setsid/dup2 are one small safe wrapper each; `redirect_stdio(&Path) -> Result`, `write_pidfile(&[u8], &[u8]) -> Result<(), PidFileFailure>`.
- Crate choice: std (File/OpenOptions/OwnedFd/Path), then libc for fork/setsid/dup2/signalfd/sigprocmask, because std has no equivalent and rustix is not adopted here (D-3000, D-6440).
- Signals stay on signalfd + libevent event (RW-31e moves them later).

## Tests
- New `crates/daemon/tests/rw25_daemon.rs` + `tests/golden/rw25_dump_settings.json` (committed before the rewrite, run on 1:1 code: `ci-logs/gr-C61-RW-25-golden-before.log`): option table (43 flag cases), deprecation/bad-level/-V messages, full `--dump-settings` golden, pid file written and removed, shutdown order (settings re-saved, `Closing transmission session... done.`), SIGINT/SIGTERM exit 0, SIGHUP reload, lock-contended start (exit 1, both messages). Same tests green after: `ci-logs/gr-C61-RW-25-golden-after.log`, `gr-C61-RW-25-gates.log` (fmt, clippy -D warnings, devcheck 0, `cargo test -p daemon`).
- Adapted for the API change, same assertions: `write_pidfile_reports_full_device`, `redirect_stdio_reports_missing_path`, `sigfd_is_closed_once` (SigGuard instead of tr_daemon.sigfd_). `set_system_error_closes_parenthesis` unchanged. bug50b/uns19 tests unchanged and green.

## Unsafe (count-unsafe.sh)
daemon.rs 76 -> 20, daemon_posix.rs 28 -> 11; module sum 104 -> 31; TOTAL 2504 after (before = 2504 + 73).
Removed: 73 real (raw `this` place-expression blocks, `unsafe fn` receivers, CStr/optstr pointers, zeroed siginfo, per-call sigaddset). Only moved: the libevent/libc/session FFI calls now live in guard/wrapper methods (event_base_new/free/dispatch/loopexit, event_new x2, event_add x2, event_del/free x2, signalfd/sigprocmask/read/from_raw_fd, fork/setsid/dup2, the 8 `SessionRef` methods plus `tr_sessionClose` x2, `run_in_session_thread`): about 28 sites in daemon.rs:46-230 and 600-830, daemon_posix.rs:36-135.

## DEV rows (superseded, for the paperwork worker)
daemon.109 (sd_notify macros), daemon.156 (while-assign loop), daemon.200 (goto CLEANUP) kept as anchors at the equivalent new code so devcheck is 0; the other rows keep their `[deviation: id]` anchors. Review fix-up 1: errno for "Couldn't initialize daemon" is now captured at the failing call inside `open_signal_fd`/`setup_signals` (both return `Result<_, i32>`), before any guard drop, so the "(code)" is the 1:1 value (the earlier wording "no behaviour change" was wrong for that path until this fix; now true). No test: the failing calls (sigprocmask, signalfd, event_new, event_add on a live base) cannot be made to fail cheaply or deterministically.

## DEFERRED / RIPPLES
None. The RPC `session-close` callback still calls `stop` from the session thread (unchanged from 1:1; reads only `ev_base`, set once before the session exists).

## Review fix-up: freed event base (BUG, RW-25 fixup)
- `ev_base` is now `AtomicPtr<event_base>` (daemon.rs). The `Cell` WAS read from the session thread (`on_rpc_callback` -> `stop`), formally not Sync; the atomic makes that access sound with no new unsafe. `EventBase<'a>` publishes the base on creation and stores null BEFORE `event_base_free` in its Drop; `stop` loads it and skips `event_base_loopexit` when null. An RPC session-close during `tr_sessionClose` (after the base is freed) no longer uses the freed base. A residual race (callback loads a live pointer just before the free) remains and is inherent to calling loopexit across threads; it was not narrowed further.
- Test: `ev_base_tests::stop_after_base_is_freed_is_a_noop` (green: `ci-logs/gr-C61-RW-25-fixup-after.log`). No `-before.log`: on the old code the call is use-after-free, which does not fail deterministically (may silently pass), so a fails-before log cannot be driven; the test pins the cleared pointer and the no-op.
- Upstream-inherited: yes. upstream/daemon/daemon.cc:1059 `event_base_free(ev_base_)` then :1062 `tr_sessionClose`, while `stop()` (:839) calls `event_base_loopexit(ev_base_, nullptr)` unconditionally from the RPC callback (:395).
- Suggested DEV row: `daemon.257 | daemon.cc:839 | stop() | event_base_loopexit on the freed base | ev_base is an AtomicPtr cleared before event_base_free; stop() skips loopexit when null (BUG fix, no bug kept)`. Anchor `[deviation: daemon.257]` not yet placed in code (the paperwork worker adds row and anchor together).
- Suggested UPSTREAM_BUGS note: "daemon.cc ~1059-1062/839: ev_base_ is freed before tr_sessionClose, but the RPC session-close callback (session thread) still calls event_base_loopexit(ev_base_) on it: use-after-free if a client sends session-close during shutdown. Fixed in the port (daemon.257)."
