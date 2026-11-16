# crates/daemon/src/daemon.rs lines 1-1047
lines: 1047 | unsafe: 30

## BUG?
- none — every `//|` block was compared against the Rust below it (getopt table, onFileAdded branches, printMessage null-stream path, reopen_log_file, utp/no_utp retain/insert, set_preferred_transports); the printMessage syslog branch is absent but HAVE_SYSLOG is undefined in the reference build (docs/phase2/w5-notes/T5l-2.md:11), so the drop is faithful.

## UNSAFE
- crates/daemon/src/daemon.rs:16,785 — FFI-required — `extern "C"` block for C `stderr` (macOS `__stderrp`) and the libevent timer callback with a C signature.
- crates/daemon/src/daemon.rs:77 — removable-with-refactor (wrap `sigfd_` in `std::os::fd::OwnedFd`, letting Drop close it) — raw `libc::close` of a signalfd in Drop.
- crates/daemon/src/daemon.rs:441,447 — FFI-required — `tr_getopt` C call with out-pointer, and `cstr_to_sv` on a C-owned argv string.
- crates/daemon/src/daemon.rs:493,530,553,565 — removable-with-refactor (have `tr_ctorNew` return an owned wrapper whose Drop calls `tr_ctorFree`) — same raw `*mut tr_ctor` deref repeated four times, with manual free at :544 and :600.
- crates/daemon/src/daemon.rs:688,773 — FFI-required — `fwrite`/`fflush` on the caller-supplied `FILE*`.
- crates/daemon/src/daemon.rs:756,760 — FFI-required — walks the C-owned `tr_logGetQueue()` linked list.
- crates/daemon/src/daemon.rs:770 — FFI-required — compares the stream against the C `stderr` global.
- crates/daemon/src/daemon.rs:788 — FFI-required — forwards libevent's raw user-data pointer into the daemon.
- crates/daemon/src/daemon.rs:800 — FFI-required — RPC callback passes raw user-data (`tr_daemon`) to `stop`, re-entrant from the event loop.
- crates/daemon/src/daemon.rs:846,882 — FFI-required — `fopen` / `fclose` on the log file.
- crates/daemon/src/daemon.rs:859,861 — FFI-required — `cstr_to_sv` over a C path and `tr_strerror` result.
- crates/daemon/src/daemon.rs:839,842,873,879 — removable-with-refactor (plain `&mut self` method on `reopen_log_file`; the raw `*mut` receiver exists for libevent re-entrancy, D-070..D-072, so check before changing) — raw `this` deref for `log_stream_` reads and writes.
- crates/daemon/src/daemon.rs:896,899,902,925,928,931 — removable-with-refactor (`&self` methods on `report_status` / `periodic_update`; same re-entrancy caveat as above) — raw `this` deref for `my_session_` and `log_stream_`.

## RUSTIFY
- crates/daemon/src/daemon.rs:441 — C getopt-style `while` loop with an out-param `optstr` and a `TR_OPT_DONE` sentinel; an iterator over parsed options returning a typed result would drop the out-param.
- crates/daemon/src/daemon.rs:436,454 — global `tr_optind` saved and restored by hand around the loop; global state.
- crates/daemon/src/daemon.rs:482,544,600 — manual `tr_ctorNew` / `tr_ctorFree` on separate exit paths; an RAII guard removes the manual free.
- crates/daemon/src/daemon.rs:505,508,574,576 — `tr_error` out-param plus a bool return from `tr_file_read` / `tr_sys_path_remove`; use `Result`.
- crates/daemon/src/daemon.rs:561,565 — `bool trash` out-param filled by `tr_ctorGetDeleteSource`; return a tuple or `Option`.
- crates/daemon/src/daemon.rs:523,526 — manual NUL push and `as_ptr` on a `Vec<u8>` to build a C string; use `CString`.
- crates/daemon/src/daemon.rs:611,638 — `levelName` uses an explicit `return` in every arm of a `match`; expression arms would do.
- crates/daemon/src/daemon.rs:680,683 — caller-allocated `[u8; 64]` out-buffer for `tr_logGetTimeStr`; return a `String` / `&str`.
- crates/daemon/src/daemon.rs:752,761 — pointer-walking `while !l.is_null()` over the C list; iterator.
- crates/daemon/src/daemon.rs:369,417 — option table of raw `*const c_char` fields with magic `val` integers (810..813, 830..832, 910..912, 941..995) and a `0` sentinel row; a typed table would avoid the sentinel and the `as i32` casts (the `tr_getopt` ABI forces the raw form, so this is partly FFI-required).
- crates/daemon/src/daemon.rs:950,956 — manual `tr_strv_sep` loop over a comma-separated string; `split(b',')` is the idiomatic form.
- crates/daemon/src/daemon.rs:839,896,925 — C++ `this`-style raw `*mut tr_daemon` receivers on associated functions; `&self` / `&mut self` methods once re-entrancy is handled (see UNSAFE).

## DRY / YAGNI / KISS
- crates/daemon/src/daemon.rs:1,145 — duplicate `use crate::*;` (header and source of the C++ file concatenated); the second copy is redundant.
- crates/daemon/src/daemon.rs:14 — `use libc;` is a redundant import; `libc::` paths are already usable.
- crates/daemon/src/daemon.rs:493,530,553,565 — `unsafe { &mut *ctor }` / `&*ctor` repeated four times with the same SAFETY comment; one reborrow or the wrapper from the RUSTIFY item removes it.
- crates/daemon/src/daemon.rs:666,673 — the two `bwrite!` calls differ only by the leading name; format the name prefix conditionally once.
- crates/daemon/src/daemon.rs:974,1012 — `utp` and `no_utp` repeat the same `value_if::<&[u8]>(TR_KEY_preferred_transports)` and `find_if::<tr_variant__Vector>` scaffolding; a shared helper taking the predicate removes the duplication.

## COMPLEXITY
- onFileAdded, crates/daemon/src/daemon.rs:463 (lines 463-604): about 11 branches, nesting depth 4 (torrent vs magnet, read/parse failure, retry, torrentNew success, test&&trash, remove failure, rename).
- printMessage, crates/daemon/src/daemon.rs:656 (lines 656-728): about 4 branches.
- getConfigDir, crates/daemon/src/daemon.rs:430 (lines 430-459): loop with 1 branch.
- pumpLogMessages, crates/daemon/src/daemon.rs:746 (lines 746-780): about 3 branches.
- utp / no_utp, crates/daemon/src/daemon.rs:973 and 1011: about 3 branches each.

## REWRITE?
no — this is a mechanical C++-to-Rust port with the original C++ line kept above each Rust line; the raw-receiver, manual `tr_ctor` free and out-param patterns are local refactors, not a reason to rewrite the part.
