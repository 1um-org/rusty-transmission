# crates/daemon/src/daemon.rs lines 1048-2228
lines: 1181 | unsafe: 72

## BUG?
- crates/daemon/src/daemon.rs:1078 — tr_getopt is called in a safe fn with no visible unsafe block; the same applies to 1548, 1558, 1768, 1779, 1789, 1827, 1836, 1838, 1948 and 2099, so these must be safe shim wrappers or the file will not compile.
- crates/daemon/src/daemon.rs:1836 — the tr_sys_file_write result is ignored and pidfile_created is set true at 1843 regardless, so a failed or short pidfile write is still later removed; this matches upstream daemon.cc:1835 (inherited lost error).
- crates/daemon/src/daemon.rs:1708 — the early return 1 after a setup_signals failure does not free ev_base_, leaking the event base; upstream daemon.cc:1707 has the same path.
- crates/daemon/src/daemon.rs:1783 — the "another process is already using" return skips event_base_free(ev_base_) and only closes the session and signals; upstream daemon.cc:1782 is identical (inherited leak).
- crates/daemon/src/daemon.rs:1808 — the "Unreachable code" return leaves the session created at 1758 open and the signals uncleaned; upstream daemon.cc:1807 is identical (inherited).
- crates/daemon/src/daemon.rs:1703 — printMessage passes Rust file!()/line!() instead of the C++ __FILE__/__LINE__, so log locations now name daemon.rs; same pattern at 1777, 1806, 1739.
- crates/daemon/src/daemon.rs:1864 — `.unwrap()` on get_if__2 is safe only because of the check at 1800; the same unwrap is repeated at 1814, 1891, 1894, 1900 and 1937, so any later change to settings_ that is not a Map panics the daemon.
- crates/daemon/src/daemon.rs:1900 — `dir` is a slice borrowed from (*this).settings_ through the raw receiver with an unbounded lifetime and handed to Watchdir::create; it is safe only if create copies the path (not verified in this range).
- crates/daemon/src/daemon.rs:2226 — args.len() as i32 is an unchecked usize-to-i32 truncation; unreachable in practice.

## UNSAFE
- crates/daemon/src/daemon.rs:1188 — removable-with-refactor (make reopen_log_file take &mut self on the parse_args path; `map` is not used after the call, so NLL already ends its borrow) — the raw receiver is only needed by reconfigure, which can keep a raw wrapper.
- crates/daemon/src/daemon.rs:1244,1298,1328,1342,1412,1460,1472,1518,1544 — FFI-required — each reads the NUL-terminated optstr that tr_getopt returns from the C argv.
- crates/daemon/src/daemon.rs:1579,1657,1669 — removable-with-refactor (replace the `*mut tr_daemon` receiver with &mut Self; the raw pointer exists because libevent, signal and RPC callbacks re-enter while start() runs, so that shared state must move behind a cell first) — function-level unsafe on reconfigure, stop and start.
- crates/daemon/src/daemon.rs:1583,1588,1622,1625,1762,1774,1798,1814,1864,1872,1878,1891,1894,1900,1916,1920,1937 — removable-with-refactor (same &mut Self refactor; these become plain field reads and writes) — raw-pointer field access only.
- crates/daemon/src/daemon.rs:1631,1634,1640,1643,1758,1794,2070,2073,1932,1940,1946 — FFI-required — tr_session, tr_ctor and tr_sessionSaveSettings/Close C API calls and the C config-dir string read.
- crates/daemon/src/daemon.rs:1660 — FFI-required — event_base_loopexit.
- crates/daemon/src/daemon.rs:1684,1690,1706,1782,2062 — FFI-required — event_base_new and setup_signals/cleanup_signals.
- crates/daemon/src/daemon.rs:1700,1986,2005,2030 — FFI-required — tr_strerror C string read for error messages.
- crates/daemon/src/daemon.rs:1703,1739,1777,1806 — FFI-required — printMessage writes to the C FILE* log_stream_.
- crates/daemon/src/daemon.rs:1727,1748 — FFI-required — tr_configDirIsContended lock probe.
- crates/daemon/src/daemon.rs:1972,1995,2020,2053,2056,2066 — FFI-required — libevent event_new, event_add, event_base_dispatch, event_del, event_free, event_base_free.
- crates/daemon/src/daemon.rs:1834 — removable-trivially (std::process::id()) — libc::getpid has no preconditions.
- crates/daemon/src/daemon.rs:2043,2079 — removable-trivially (print!) — printf is called with a literal and no format directives.
- crates/daemon/src/daemon.rs:2145 — FFI-required — reads the libc `stderr` extern static.
- crates/daemon/src/daemon.rs:2199,2210,2213 — removable-with-refactor (tr_main can hold `daemon` by &mut and pass it to init/spawn/handle_error directly; spawn's raw receiver is needed only because spawn runs start()'s event loop) — raw-pointer dereference of the local daemon.

## RUSTIFY
- crates/daemon/src/daemon.rs:1049 — raw `*const *const c_char` argv plus three out-params (dump_settings, foreground, exit_code) and a bool return; return a Result or a typed options struct carrying the exit code and flags.
- crates/daemon/src/daemon.rs:1088 — `match c` on integer code points (97 /* 'a' */, 941, 994, 800, 910...) with a raw i32 code; use char or a named enum for options.
- crates/daemon/src/daemon.rs:1073 — tr_optind is a global atomic reset before the getopt loop; a Rust argument parser would drop the global state.
- crates/daemon/src/daemon.rs:1089,1101,1109,1127,1137,1145,1225,1233,1309,1317,1441,1449,1255,1263 — boolean toggles are open-coded `map.insert_or_assign(KEY, bool)` arms; use one table of (option, key, value).
- crates/daemon/src/daemon.rs:1541,1549,1559 — the `c if c == TR_OPT_UNK as i32` guard arm and the exit_code out-param sentinel (0 or 1); use Option/enum results.
- crates/daemon/src/daemon.rs:1616 — `let configDir: *const c_char;` is an uninitialised out-slot assigned in one branch; use a local &CStr or Option.
- crates/daemon/src/daemon.rs:1672,1675,1676 — hoisted declarations exist only to support `goto CLEANUP`; a Result-returning helper with early `?` returns removes them.
- crates/daemon/src/daemon.rs:1677,1988,2007,2032,2036 — the 'CLEANUP labelled block emulates goto via `break 'CLEANUP`; replace with early returns and a scope guard that frees signals, event base and session.
- crates/daemon/src/daemon.rs:1717,1719 — `const LockPatience: shim::seconds(15)` and `LockRetryInterval`; std::time::Duration::from_secs is the idiomatic form.
- crates/daemon/src/daemon.rs:1725,1743 — manual do-while poll loop for the config-dir lock; extract a helper `wait_for_config_lock(deadline, interval)`.
- crates/daemon/src/daemon.rs:1827 — open flags are built by OR-ing `as i32` constants with a raw mode 0o666; use std::fs::OpenOptions.
- crates/daemon/src/daemon.rs:1836,1838,2099 — pidfile is written, closed and removed through tr_sys_* calls; std::fs::write plus a Drop guard that removes the file.
- crates/daemon/src/daemon.rs:1948,2062,2066,2073 — manual frees (tr_ctorFree, event_del/event_free, event_base_free, tr_sessionClose) in fixed order; RAII guards.
- crates/daemon/src/daemon.rs:1788,1789 — `this as *mut c_void` user-data pointer passed to tr_sessionSetRPCCallback; FFI-required pattern, but a typed trampoline would narrow it.
- crates/daemon/src/daemon.rs:2115,2141,2151,2161 — init() uses out-params (foreground, ret) and a bool return; return Result<_, exit code>.
- crates/daemon/src/daemon.rs:2179,2189,2191,2195,2201,2218 — tr_main writes its exit code through `&mut ret` and returns i32; return Result and map to the exit code in main().
- crates/daemon/src/daemon.rs:2194,2195,2199 — raw `this` derived from a local daemon so that spawn can re-enter; the same refactor as the UNSAFE section.
- crates/daemon/src/daemon.rs:2223,2224,2225 — hand-built NUL-terminated argv pointer vector; needed only for the C tr_getopt ABI and deleted if the getopt loop is replaced.

## DRY / YAGNI / KISS
- crates/daemon/src/daemon.rs:1061,1084 — the null check on settings_ at 1061 is duplicated by the per-iteration check at 1084; the comments at 1066-1070 already say it is folded, so keep one.
- crates/daemon/src/daemon.rs:1541,1556 — the unknown-option arm and the default arm repeat the usage call and return false; merge them, differing only in exit_code.
- crates/daemon/src/daemon.rs:1207 — the 'g' arm is a bare break with a comment saying it is handled above; it is a no-op kept for parity and can be dropped.
- crates/daemon/src/daemon.rs:1483,1494,1505 — three deprecated-option arms (811, 812, 813) differ only in the flag name and level; collapse into one helper.
- crates/daemon/src/daemon.rs:1796,1798 — settings_map is bound once and then used only for the None check; the same `(*this).settings_.get_if__2().unwrap()` is re-derived at 1814, 1864, 1891, 1894, 1900 and 1937; bind once after the check.
- crates/daemon/src/daemon.rs:1700,1986,2005,2030 — four copies of the tr_strerror error-log boilerplate; extract `log_errno(msg, code)`.
- crates/daemon/src/daemon.rs:1703,1739,1777,1806 — four identical printMessage__2 calls differing only in level and message; extract a helper.
- crates/daemon/src/daemon.rs:1706,1782,2062 — three copies of cleanup_signals; one scope guard covers them.
- crates/daemon/src/daemon.rs:1841,1855,1866,1904 — repeated `fmt_runtime(__!(...), &[("path", &B(x) as &dyn Display)])` boilerplate; a helper removes it.
- crates/daemon/src/daemon.rs:1896,1898 — a block-only scope `{` wrapping the dir check adds nesting without changing behaviour.

## COMPLEXITY
- crates/daemon/src/daemon.rs:parse_args (1049-1573) — match with about 50 arms (chars, 800-954, UNK, default) plus nested if-let arms; roughly 60 branches, nesting depth 3.
- crates/daemon/src/daemon.rs:start (1669-2109) — roughly 25 branches (ifs, else, loop, labelled block) at nesting depth 5 across about 440 lines.
- crates/daemon/src/daemon.rs:init (2115-2163) — 5 branches, depth 2.
- crates/daemon/src/daemon.rs:reconfigure (1579-1648) — 3 branches, depth 3.
- crates/daemon/src/daemon.rs:tr_main (2181-2219) — 3 branches, depth 2.

## REWRITE?
yes — parse_args should become a table-driven parser and start() an RAII-based flow; the raw-receiver design blocks both until the libevent, signal and RPC callbacks are restructured.
