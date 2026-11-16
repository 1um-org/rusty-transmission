# crates/daemon/src/daemon_posix.rs
lines: 345 | unsafe: 32

## BUG?
- crates/daemon/src/daemon_posix.rs:53 — the format string `"{}: {} ({}"` drops the closing paren, so messages read like `fork() failed: ... (2`; the C++ original at line 50 has the same missing `)`.
- crates/daemon/src/daemon_posix.rs:140 — `sigprocmask(SIG_BLOCK)` runs before `signalfd()`, and the early `return false` at line 151 leaves INT/TERM/HUP blocked; upstream (C++ 137-148) has the same ordering.
- crates/daemon/src/daemon_posix.rs:316 — the `open("/dev/null")` result is never checked, so a -1 flows into `dup2`/`close` at 319-328 and the failure is silently ignored (same as upstream).
- crates/daemon/src/daemon_posix.rs:146 — `libc::signalfd` and `signalfd_siginfo` (line 66) are used with no `cfg` gate, and the upstream evsignal fallback (C++ 165-200) has no Rust counterpart, so targets without signalfd get no signal handling.

## UNSAFE
- crates/daemon/src/daemon_posix.rs:53 — FFI-required — `tr_strerror` C call and the C-string view it returns.
- crates/daemon/src/daemon_posix.rs:63 — FFI-required — `unsafe extern "C"` libevent callback receiving the raw `arg`.
- crates/daemon/src/daemon_posix.rs:66,119 — FFI-required — zeroed plain-data buffers (`signalfd_siginfo`, `sigset_t`) passed to libc.
- crates/daemon/src/daemon_posix.rs:73 — FFI-required — `libc::read` on the signalfd descriptor.
- crates/daemon/src/daemon_posix.rs:86,95,339 — removable-with-refactor (pass a reference once the raw arg is converted at the callback boundary) — calls `reconfigure`/`stop`/`start` through the raw receiver, deliberately per D-070..D-081.
- crates/daemon/src/daemon_posix.rs:116,209,243 — removable-with-refactor (safe fns over `&mut tr_daemon`, deriving the raw pointer only where libevent stores it) — the `unsafe fn` signatures exist only for the raw-receiver design (D-070..D-081).
- crates/daemon/src/daemon_posix.rs:122,150,227 — removable-with-refactor (read `ev_base_`/`sigfd_` through a reference) — short raw-pointer field reads on the receiver.
- crates/daemon/src/daemon_posix.rs:126,129,132,135,140 — FFI-required — `sigemptyset`, `sigaddset`, `sigprocmask`.
- crates/daemon/src/daemon_posix.rs:146 — FFI-required — `signalfd`.
- crates/daemon/src/daemon_posix.rs:156,160 — FFI-required — `event_new`, `event_add`.
- crates/daemon/src/daemon_posix.rs:215,218 — FFI-required — `event_del`, `event_free`.
- crates/daemon/src/daemon_posix.rs:230,328 — FFI-required — `close`.
- crates/daemon/src/daemon_posix.rs:268,296 — FFI-required — `fork`, `setsid`.
- crates/daemon/src/daemon_posix.rs:316 — FFI-required — `open` on `/dev/null`.
- crates/daemon/src/daemon_posix.rs:319,322,325 — FFI-required — `dup2` onto the three standard fds.

## RUSTIFY
- crates/daemon/src/daemon_posix.rs:116 — `sig_ev: &mut *mut event` is an out-param; return `Option<*mut event>` instead.
- crates/daemon/src/daemon_posix.rs:146 — `sigfd_` uses -1 as the failure sentinel (checked at 150 and 227); return a `Result` instead.
- crates/daemon/src/daemon_posix.rs:243 — `spawn` takes `exit_code: &mut i32` and `error: &mut tr_error` out-params and returns bool; return `Result<i32, tr_error>`.
- crates/daemon/src/daemon_posix.rs:268 — integer sentinel match on `fork()` (`-1`, `0`, `_`); a small enum naming parent and child would replace the magic values.

## DRY / YAGNI / KISS
- crates/daemon/src/daemon_posix.rs:126 — four separate unsafe `sigemptyset`/`sigaddset` calls (126-135), each with its own SAFETY comment, collapse into one block and a loop over `[SIGINT, SIGTERM, SIGHUP]`.
- crates/daemon/src/daemon_posix.rs:319 — three identical `dup2` unsafe blocks (319-325) become one loop over the standard fds.
- crates/daemon/src/daemon_posix.rs:36 — `use libtransmission::shim::*;` and `use libtransmission::shim;` (line 37) import the same module twice.
- crates/daemon/src/daemon_posix.rs:305 — commented-out `chdir("/")` block kept as dead code.

## COMPLEXITY
- crates/daemon/src/daemon_posix.rs:243 — `spawn`, ~6 branches (fork-if, 3-arm fork match, setsid-if, nested scope), nesting depth 3.
- crates/daemon/src/daemon_posix.rs:63 — `handle_signals`, ~4 branches (read check, 3-arm signal match), nesting depth 3.

## REWRITE?
no — the file is a faithful libevent/signalfd FFI port; the fixes (out-params to Result, loops, a cfg gate on signalfd) are local.
