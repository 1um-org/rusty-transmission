# RW-25 fixer note (D-6730), cell C61

Status: done. Modules `crates/daemon/src/daemon.rs` (daemon.h + daemon.cc) and `daemon_posix.rs` declared rewritten (PLAN §4): `//@ rewritten-from:` markers, `//|` lines dropped. `last-1to1:7d005f20` for both files (`git show 7d005f20:crates/daemon/src/daemon.rs`).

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
daemon.109 (sd_notify macros), daemon.156 (while-assign loop), daemon.200 (goto CLEANUP) kept as anchors at the equivalent new code so devcheck is 0; the other rows keep their `[deviation: id]` anchors. No behaviour change; one observable nuance: errno for "Couldn't initialize daemon" is read after a partly built signal guard is dropped (event_del/free may touch errno), only when signal setup fails.

## DEFERRED / RIPPLES
None. The RPC `session-close` callback still calls `stop` from the session thread (unchanged from 1:1; reads only `ev_base`, set once before the session exists).
