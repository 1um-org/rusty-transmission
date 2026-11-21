# UNS-19 rest, daemon.rs (C87 fixer note)

Base faa8eb84. File: crates/daemon/src/daemon.rs only.

## Change
- New `SessionRef::close(self, timeout_secs)`: the single `tr_sessionClose` call. `SessionGuard::drop` (timeout 15) and the contended-config-dir path in `start()` (timeout 1) use it. Behaviour identical (same call, same arguments, same order).

## Unsafe (scripts/count-unsafe.sh, D-685)
| | before | after |
|---|---|---|
| daemon.rs production | 18 | 17 |
| daemon.rs tests (`rw31e_tests`: send_addr, its Box::from_raw, event_base_once) | 3 | 3 |
| total (count-unsafe row) | 21 | 20 |
Only a real removal is counted: two call sites merged into one. Nothing moved into a macro.

## What the unit named, and where each stands
- raw `tr_daemon`/session receivers, FILE*, `CtorGuard`, frame-local header state, `unsafe { tr_getopt }`, getpid, printf: already gone (RW-25, BUG-52, B50/B54, RW-31e); nothing left to do in daemon.rs.
- libevent (9 sites in production: event_base_new/dispatch/free, event_new/add/del/free, the `periodic_update_cb` deref): only RW-31f can remove them.
- `tr_sessionSet/ReloadBlocklists/GetConfigDir/ConfigDirIsContended/SetRPCCallback/LoadTorrents` wrappers and the `SessionRef::as_ref` deref: the libtransmission functions are `unsafe fn` over raw pointers (session.rs, not this cell); home RW-17.
- `run_in_session_thread` use in `raw_speed_on_session_thread`: unsafe fn in session.rs, RW-17.
- `on_rpc_callback` deref of the StopHandle user data: RW-31d (RPC server move).

## Tests
No test changed, none removed. `cargo test -p daemon`: 23 passed (lib 7, bug50b_writers 2, rw25_daemon 7, rw31e_daemon 5, uns19_daemon 2). `cargo fmt --all --check` ok, `cargo clippy -p daemon --tests` 0 warnings, devcheck 0 findings. No DEVIATIONS anchor moved.
