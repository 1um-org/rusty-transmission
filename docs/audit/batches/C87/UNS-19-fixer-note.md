# UNS-19 rest, daemon.rs (C87 fixer note)

Base faa8eb84. File: crates/daemon/src/daemon.rs only.

## Change
- New `unsafe fn SessionRef::close(self, timeout_secs)` with a `# Safety` section (live session, no `Copy` copy used afterwards): the single `tr_sessionClose` call. Review 1: a safe fn would hide the obligation (D-685), so each call site keeps an `unsafe` block and SAFETY comment. `SessionGuard::drop` (timeout 15) and the contended-config-dir path in `start()` (timeout 1) use it. Behaviour identical (same call, same arguments, same order).

## Unsafe (scripts/count-unsafe.sh, D-685)
| | before | after |
|---|---|---|
| daemon.rs production | 18 | 19 |
| daemon.rs tests (`rw31e_tests`: send_addr, its Box::from_raw, event_base_once) | 3 | 3 |
| total (count-unsafe row) | 21 | 22 |
No removal is claimed: the helper moves no obligation away (both call sites still carry it) and adds the `unsafe fn` keyword (+1). daemon.rs has nothing left that UNS-19 alone can remove.

## What the unit named, and where each stands
- raw `tr_daemon`/session receivers, FILE*, `CtorGuard`, frame-local header state, `unsafe { tr_getopt }`, getpid, printf: already gone (RW-25, BUG-52, B50/B54, RW-31e); nothing left to do in daemon.rs.
- libevent (9 sites in production: event_base_new/dispatch/free, event_new/add/del/free, the `periodic_update_cb` deref): only RW-31f can remove them.
- `tr_sessionSet/ReloadBlocklists/GetConfigDir/ConfigDirIsContended/SetRPCCallback/LoadTorrents` wrappers and the `SessionRef::as_ref` deref: the libtransmission functions are `unsafe fn` over raw pointers (session.rs, not this cell); home RW-17.
- `run_in_session_thread` use in `raw_speed_on_session_thread`: unsafe fn in session.rs, RW-17.
- `on_rpc_callback` deref of the StopHandle user data (daemon.rs:640-643): RW-17 (`tr_sessionSetRPCCallback` is session C API; callback as an owned closure), not RW-31d.
- libevent sites: daemon.rs 122, 130, 137, 147-149, 636, 888, 897 and daemon_posix.rs 135-136, 184, 189: RW-31f (status line added to its entry).

## Tests
No test changed, none removed. `cargo test -p daemon`: 23 passed (lib 7, bug50b_writers 2, rw25_daemon 7, rw31e_daemon 5, uns19_daemon 2). `cargo fmt --all --check` ok, `cargo clippy -p daemon --tests` 0 warnings, devcheck 0 findings. No DEVIATIONS anchor moved.
