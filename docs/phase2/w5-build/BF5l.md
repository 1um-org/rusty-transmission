# BF5l build-fix report (daemon: daemon.rs, daemon_posix.rs)

Method: wired the crate, `cargo build -p daemon --bins` (container, D-064 lock, `timeout`, foreground), fixed errors in rounds (see Failures), then `ci-inner.sh` (fmt, build --all-targets, clippy -D warnings, workspace tests, line-check, count-unsafe) and the smoke check. The lock was released after each run. `ci-inner.sh` builds `--workspace --all-targets`, which includes the daemon bin; the smoke run rebuilt it with `cargo build -p daemon --bins` in the same container.

## Changes
- crates/daemon/src/lib.rs (wiring, not a translation): `#[macro_use] extern crate libtransmission;` (bformat!, beprint!, tr_logAdd*!, __! are `#[macro_export]`), `pub mod daemon; pub mod daemon_posix;` each with `#[cfg_attr(rustfmt, rustfmt::skip)]` (as libtransmission, `//|` lines must not be reflowed). Crate attributes unchanged.
- crates/daemon/Cargo.toml: deps `libc = "0.2"`, `tr-libevent-sys` (path); `[[bin]] transmission-daemon` (path src/bin/transmission-daemon.rs); `[lints.cargo] unused_dependencies = "allow"` as libtransmission. Cargo.lock updated.
- crates/daemon/src/bin/transmission-daemon.rs: thin shim, `fn main() { daemon::daemon::main(); }`. DEV daemon.250 (tr_main macro names `main`; the translated tr_main is module-private, `daemon::daemon::main` builds argv and calls it).
- daemon.rs, translation-error fixes (D-093(a), no DEV; no `//|` line changed):
  - utp()/no_utp()/parse_args case 810: the Rust `}` emitted after a `//|     }` that precedes `//| else` was removed in utp and no_utp (the `} else {` already closes the `if`); the same pattern in case 810 was left, `}` newline `else {` is valid.
  - `evutil_socket_t` -> `shim::sys::evutil_socket_t` (periodic_update, handle_signals in daemon_posix.rs).
  - `tr_file_read(&filename, ...)` -> `filename.sv()` (tr_pathbuf to bytes).
  - `MyName.to_bytes()` -> `MyName` (MyName is `&[u8]`; T5l-2 notes said CStr, wrong).
  - `tr_getopt_usage(MyName.as_ptr(), ..)` -> `shim::strings::c_str(MyName).as_ptr()` (MyName is not NUL-terminated).
  - `load_settings(configDir)` -> `load_settings(config_dir_sv)`; `load_settings(c_str(&config_dir_).as_ptr())` -> `load_settings(&self.config_dir_)` (callee takes `&[u8]`, per T5l-2 signature list).
  - six `printMessage(stream, level, ...)` 6-argument calls -> `printMessage__2` (OVERLOADS ordinal 2).
  - `beprint!` of the `fmt_runtime` result wrapped in `shim::B(&..)` (Vec<u8> has no Display).
  - 41 missing `// SAFETY:` comments added above unsafe sites (count-unsafe, RULEBOOK 7), true reasons (live tr_daemon `this`, live session/event base created in start(), C stream statics, NUL-terminated literals).
- daemon.rs, DEV daemon.251: `libc::stderr` does not exist in the libc crate; `extern "C" { static stderr }` (macOS link_name `__stderrp`) after `use libc;`.
- DEVIATIONS.md: rows daemon.250, daemon.251 appended; all daemon.* / daemon_posix.* locators repointed from the retired parts files to crates/daemon/src/daemon.rs (daemon_posix.rs unchanged) and the real tag lines (ids and text untouched).
- No libtransmission change. D-070..D-072 raw-pointer forms already in the translation (start() uses `this`, periodic_update/on_rpc_callback via `arg`); compiled unchanged.

## Failures and fixes
Compile round 1: delimiter errors (the else pattern above). Round 2: 15 resolution/type errors (stderr, evutil_socket_t, tr_file_read, MyName, load_settings, printMessage arity, Display) fixed as listed. First ci-inner run: fmt diff (modules lacked rustfmt::skip; fixed in lib.rs) and count-unsafe MISSING (41 SAFETY comments). Second ci-inner run: CI PASSED. No test failures; no environment or replaced-library failure.

## DEV ids
daemon.100-109, 150, 152-160, 200-213 (translators), daemon.250, daemon.251 (added here); daemon_posix.001-003. devcheck (daemon, daemon_posix): checked 39 (before 250/251 locator repoint: 35 bad due to the parts-file paths, fixed in place), now 0 mismatches (after final edits).

## Evidence
- ci-logs/ci-run-p2w5-BF5l.log: `CI PASSED`.
- ci-logs/cargo-test-p2w5-BF5l.log: workspace 735 passed / 0 failed / 14 ignored (unchanged).
- ci-logs/pass-compare-p2w5-BF5l.log: TOTAL 558 expected / 558 passed / 0 failed / 0 missing / 12 extra.
- count-unsafe: MISSING 0 (unsafe 4085, SAFETY 4073); count-stubs: 0 files, 0 items.
- ci-logs/smoke-p2w5-BF5l.log (Docker, built binary target/linux/debug/transmission-daemon): `--version` prints `transmission-daemon 4.1.4 (0)`, exit 0; `-d --config-dir /tmp/tr-smoke-5l` prints the settings JSON (alt_speed_*, blocklist_*, ..., rpc_port 9091, ..., watch_dir_force_generic), exit 0.

## rs line map of crates/daemon/src/daemon.rs (2187 lines)
upstream daemon.h line 1 -> rs 4; daemon.cc line 1 -> rs 148 (`//@` at 147); cc 417 -> rs 837; cc 842 -> rs 1646; cc 1144 (end) -> rs 2177; end of file 2187.
