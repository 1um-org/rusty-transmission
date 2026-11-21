# UNS-19 rest, daemon.rs (C87 fixer note)

Base faa8eb84. File: crates/daemon/src/daemon.rs only.

## Change
- No `unsafe` change in daemon.rs. A `SessionRef::close` helper (unsafe fn with `# Safety`) was tried and reverted per UNS-19 review 1, change 1: it moved no obligation and added one `unsafe fn` keyword. The two `tr_sessionClose` call sites (`SessionGuard::drop`, timeout 15; contended config dir in `start()`, timeout 1) are exactly as at faa8eb84. The other UNS-19/RS-15 changes in daemon.rs are kept.

## Unsafe (scripts/count-unsafe.sh, D-685)
| | before | after |
|---|---|---|
| daemon.rs production | 18 | 18 |
| daemon.rs tests (`rw31e_tests`: send_addr, its Box::from_raw, event_base_once) | 3 | 3 |
| total (count-unsafe row) | 21 | 21 |
No removal in C87: daemon.rs has nothing left that UNS-19 alone can remove.

## What the unit named, and where each stands
- raw `tr_daemon`/session receivers, FILE*, `CtorGuard`, frame-local header state, `unsafe { tr_getopt }`, getpid, printf: already gone (RW-25, BUG-52, B50/B54, RW-31e); nothing left to do in daemon.rs.
- libevent (9 sites in production: event_base_new/dispatch/free, event_new/add/del/free, the `periodic_update_cb` deref): only RW-31f can remove them.
- `tr_sessionSet/ReloadBlocklists/GetConfigDir/ConfigDirIsContended/SetRPCCallback/LoadTorrents` wrappers and the `SessionRef::as_ref` deref: the libtransmission functions are `unsafe fn` over raw pointers (session.rs, not this cell); home RW-17.
- `run_in_session_thread` use in `raw_speed_on_session_thread`: unsafe fn in session.rs, RW-17.
- `on_rpc_callback` deref of the StopHandle user data (daemon.rs:637-639): RW-17 (`tr_sessionSetRPCCallback` is session C API; callback as an owned closure), not RW-31d.
- libevent sites: daemon.rs 118, 126, 133, 143-144, 633, 885, 894 and daemon_posix.rs 135-136, 184, 189: RW-31f (status line added to its entry).

## Tests
No test changed, none removed. `cargo test -p daemon`: 23 passed (lib 7, bug50b_writers 2, rw25_daemon 7, rw31e_daemon 5, uns19_daemon 2). `cargo fmt --all --check` ok, `cargo clippy -p daemon --tests` 0 warnings, devcheck 0 findings. No DEVIATIONS anchor moved.
