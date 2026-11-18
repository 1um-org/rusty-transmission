# UNS-19 fixer note (B50-UNS19, daemon.rs + create.rs part)

## Changed
- daemon.rs: `getConfigDir` and `parse_args` call the safe `tr_getopt` (`Option<&CStr>` argument) instead of `tr_getopt_ptr`; the 11 `unsafe { shim::cstr_to_sv(optstr) }` reads become a safe `optsv` view derived once per option; pid file uses `std::process::id()` instead of `libc::getpid`.
- create.rs: `app_options<'a>` borrows from the argument slice (no `&'static` view via `cstr_to_sv`); `getopt` uses `tr_getopt`; `getopt_usage` drops its needless `unsafe`; `strtoul_dec` is safe Rust (whitespace, sign with 2^64 wrap, saturation on overflow, end byte), removing `libc::strtoul` and the pointer arithmetic.
- No shared helper added to lib.rs: `tr_getopt` already exists in libtransmission and is safe; each file's own `getopt` wrapper stays.

## Unsafe (grep -c unsafe, port -> now)
- daemon.rs 90 -> 79 (count-unsafe.sh 96 -> 85); create.rs 4 -> 2 (the remaining: `fflush(stdout)` and a test-only `libc::strtoul` oracle); lib.rs 2 (unchanged, lint allows), daemon lib.rs 2 (unchanged).
- count-unsafe.sh: exit 0, no MISSING.
- Not removed in daemon.rs (FFI/raw `*mut tr_daemon` receiver, libevent, FILE*): the `tr_daemon` raw-pointer methods (`start`, `reconfigure`, `stop`, `periodic_update`, `report_status`, `reopen_log_file`), libevent calls, fwrite/fflush/fopen/fclose/printf, `cstr_to_sv(filename/configDir)`, `ctor` deref of the session raw pointer. Removing them needs the `&mut self` redesign (RW-24/25 era), beyond this unit slice. CtorGuard/frame-local state/`bprint!` not done here.

## Tests (docker, CARGO_BUILD_JOBS=4)
- New: crates/utils/tests/uns19_create.rs (options reach metainfo; unknown option exit 1), crates/daemon/tests/uns19_daemon.rs (dump-settings reflects -p/-P/-u/--log-level; unknown option exit 1), create.rs unit test `strtoul_dec_matches_libc`.
- `cargo fmt --all -- --check` rc 0; `cargo test --no-fail-fast -p utils -p daemon` rc 0 (all "test result: ok"); `cargo build --workspace --all-targets` rc 0; `cargo clippy --all-targets -- -D warnings` rc 0.
- Line-check/devcheck not run here (no `//|` or `//@` lines removed; diff checked).

## Remaining for edit.rs / show.rs / remote.rs (not mine)
- edit.rs 2 unsafe, show.rs 12, remote.rs 65 (grep -c unsafe). Sites: their `optarg` raw pointer reads (`cstr_to_sv(optarg)`, e.g. show.rs:336, remote.rs:4928) and local `getopt` wrappers over `tr_getopt_ptr`; same conversion to `tr_getopt` with `Option<&CStr>` applies. Other remote.rs unsafe is the C-string argv/`process_args(url.as_ptr(), ..)` plumbing and `Vec<Vec<u8>>` argv work listed in UNS-19.

## DEV-worthy behaviour change
None. `strtoul_dec` mirrors libc::strtoul(base 10) (verified against libc in a unit test).
