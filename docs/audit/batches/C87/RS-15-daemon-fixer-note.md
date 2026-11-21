# RS-15 daemon part (C87 fixer note)

Base 03ef3145. Files: crates/daemon/src/daemon.rs, lib.rs, bin/transmission-daemon.rs.

## Done
- `fn main() -> ExitCode`: `daemon::daemon::main()` returns `ExitCode::from(output_exit_code(code) as u8)` (codes are 0 or 1); the bin shim returns it. Same exit codes; `process::exit` is gone. Stdout/stderr bytes unchanged.
- `Duration` patience (15 s) and retry (1 s) and `DaemonRt::wait_for_config_lock(patience, retry)`: same order as the 1:1 do-while (deadline taken first, one contended check, the "Waiting for another process" message, then sleep-then-check until free or past the deadline). `std::time::Instant` and `thread::sleep` replace `shim::steady_clock`/`sleep_for` (same monotonic clock). DEV daemon.202 tag moved with the log line.
- Named constants `OPT_*` for the option codes 800..995 and the letters parse_args matches (d, e, f, g, V); the values are unchanged. Used in `Options`, `TOGGLES`, `STRING_OPTS`, `deprecated_log_flag`, `apply_option`, `parse_args`, `getConfigDir`. Letter options in tables stay `b'x' as i32` (self-describing). DEV daemon.155 comment reworded; the row still anchors (devcheck 0 findings).
- `#[cfg(target_os = "linux")]` on `mod daemon_posix` plus `compile_error!` on other targets (lib.rs).

## Skipped
- `let else`, `for ... enumerate`, `parse_args` out-params: already `let else`/`Result` since RW-25; no site left in the daemon.
- single C stdio helper, `SPEED_K_STR`/`MEM_M_STR`, numarg, create/show/edit/remote helpers, compareSecondField, test strengthening in utils tests, tr_getopt.rs:104: utils part, later cell.
- Narrowing the crate-wide lint allows (lib.rs): would touch every RW-25 item; home RS-15 utils cell / RW-31f.
- Double shim import at daemon_posix.rs:11-12 (`use libtransmission::shim;` + `use libtransmission::shim::*;`): kept; the glob does not bring in the module name `shim`, and the file uses `shim::B`, `shim::errno` etc. by path (removing the first line fails to compile, E0433).
- Review 1 wording fix: the `compile_error!` message and its comment no longer claim epoll (fork/setsid and signal-mask semantics only).
- Duplicate `use crate::*`, `use libc;`, commented `chdir`: no longer present.

## Tests
No test changed or removed. `cargo test -p daemon` 23 passed (lib 7, bug50b_writers 2, rw25_daemon 7, rw31e_daemon 5, uns19_daemon 2); fmt ok; clippy -p daemon --tests 0 warnings; devcheck 0 findings. Unsafe unchanged (17 production, 3 tests in daemon.rs).
