# B92-U: RS-15 utils part (note)

Tests: `cargo test -p utils` 96 passed before, 97 after (new `show::rs15_tests::second_field_order_matches_compare_second_field`; fix rounds 1 and 2 added no tests); `cargo test -p libtransmission --lib tr_getopt` 0 tests match, before and after (no tr_getopt tests under crates/libtransmission/tests either). clippy -p utils --all-targets clean, cargo fmt --all --check clean. Run in the dev container (host has no cmake).
Unsafe: unchanged (remote 6, show 4, edit 1, create 1 by grep; scripts/count-unsafe.sh crates/utils prints 0).

## Done
- `fn main() -> ExitCode`: `utils::run_main(tr_main)` (lib.rs, new) replaces four copies of the argv/exit wrapper; `create::main`, `edit::main`, `show::main`, `remote::main` return ExitCode; the four `src/bin/*.rs` return it. Exit code is `output_exit_code(code) & 0xff` as the OS kept before.
- Dead `SPEED_K_STR`, `MEM_M_STR` deleted (remote.rs, former :43-44).
- Named constants instead of literal TR_* integers: remote.rs consts `TR_*_I64` / `TR_OPT_*_C` before `DefaultPort`, used in the tracker-state, ratio/idle-limit, stat-error and getopt-result matches (get_opt_mode, process_args). The "literal arms" deviation comments and their DEVIATIONS.md rows (remote.052, .1317, .1318, .1319, .258, .266) reworded in place; show.183 row and the show.rs comment updated for `second_field_order`.
- `numarg` returns `Result<i64, NotANumber>`; `numarg_or_exit` (two callers) keeps the message, usage and exit (remote.rs).
- let-else: edit.rs file-read loop. Redundant `x.is_none() ||` terms dropped: create.rs `last`, show.rs `current_tier`.
- `compareSecondField` once: show.rs `second_field_order` (three-way, one pass); the 1:1 bool `compareSecondField` kept as the port and as the unit-test oracle.
- Test strengthening: p6_u18 replace-with-one-argument asserts exit code 1, stderr error and usage on stdout; p6_ud_edit source test asserts the exact saved bytes; run_transmission_show spawn/create/clone/read errors now panic with their cause; shared `src/tests/common.rs` `run_edit(prefix, ..)`.

## Fix round 1 (review R-U)
- create.rs and show.rs counted loops (`while i < n`) became `for i in 0..n` (create.rs file loop, show.rs webseeds and files loops); `//|` lines unchanged.
- remote.rs: `is_none()`/`unwrap()` chains became `let ... else` (print_file_list, print_peers, print_pieces, print_trackers, print_torrent_list/others using the torrents idiom); the `'cont` index loops became `for`/`enumerate` with `continue`; `ensure_sset`/`ensure_tset`/`ensure_tadd` call one `ensure_request` helper (params reserve kept per caller); the Yes/No sites use `yes_no`. Output bytes unchanged.

## Fix round 2 (review R-U2)

- remote.rs: the seven weekday `if` blocks of print_session are one `for` over a (TR_SCHED_*, name) table in the same order (remote.296-299/1600-1609 comments kept above it). Most of the remaining `is_none()`/`unwrap()` chains became `if let`/`let ... else`: print_peers_impl, print_port_test, print_torrent_list (both the torrents filter and the `o_*` chain), print_session, the `tset_map`/`tadd_map`/`params` blocks of the option loop and the final flush, and parse_port_string. Left as is: the `ensure_request` existence tests (documented NLL restructure, DEV remote.358-360), `result.unwrap()` in the print dispatch and `errmsg.is_none()`, which are not option-chain destructures; get_status_string remote.rs:951 (plain `is_none()`/`unwrap()` chain kept, COORD ruling D-9501: left for a later unit to avoid another test round; home RS-17); list_push :545, add_labels :740 and set_preferred_transports :755 (get-or-insert split for the borrow checker, DEV remote.057/058). Output, exit codes and request JSON unchanged.

## Changed lines of existing tests (reason)
- p6_u18_utils.rs: `run_edit` body replaced by a call to `common::run_edit("p6_u18", ..)` (shared helper, same temp-file name format); `use`/`mod common` added; `edit_replace_with_one_argument_fails`: `assert!(!out.status.success())` replaced by exit code 1 + stderr + stdout asserts (stronger).
- p6_ud_edit.rs: `run_edit` likewise (`"p6_ud"`, `use std::process::Command` removed, now unused); `edit_remove_then_noop_source_still_saves`: `!contains("udp:B")` replaced by exact byte equality (implies it).
- run_transmission_show.rs: the ignored-error `if let Ok` chain in `run_transmission_show` and the `match` in `compare_files_ignore_eol` replaced by `expect`/panic (a failure now names its cause); the comment above updated. The `//|` lines untouched.

## Skipped (reason / home)
- tr_getopt.rs:104 (UNS-16 rest): nothing left. When the audit was written (846ecaab) :104 was `c_printf`, an `unsafe { libc::printf(..) }`; f79818f0 (BUG-50a, 2026-11-17) removed it, so the A82 "no home yet" rest (D-8810) was already stale. Usage now goes through `bprint!`, `--help` through `process::exit(output_exit_code(0))`. What remains is the shim C-stdio stream, D-045 -> DC-04. The unused `use libc;` sits above its `//| #include <cstdlib>` line (after the `<cstdio>` no-equivalent line); left as is.
- Single C stdio helper: only `c_stdout_flush` (create.rs) remains, already one helper.
- COORD ruling D-9501: the `showInfo` and create `tr_main` splits, the create/show helper extraction and the show.rs `otop` let-else are skipped under the 1:1 rule (D-695: the code mirrors upstream function structure); no other home.
- `#[cfg(target_os = "linux")]`/`compile_error!` and daemon items: daemon crate, track C.
- crate-wide lint allows and `rustfmt::skip` mods in lib.rs: removing them reformats ~5000 lines; left.
