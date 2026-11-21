# B92-U: RS-15 utils part (note)

Tests: `cargo test -p utils` 96 passed before, 97 after (new `show::rs15_tests::second_field_order_matches_compare_second_field`); `cargo test -p libtransmission --lib tr_getopt` 0 tests match, before and after (no tr_getopt tests under crates/libtransmission/tests either). clippy -p utils --all-targets clean, cargo fmt --all --check clean. Run in the dev container (host has no cmake).
Unsafe: unchanged (remote 6, show 4, edit 1, create 1 by grep; scripts/count-unsafe.sh crates/utils prints 0).

## Done
- `fn main() -> ExitCode`: `utils::run_main(tr_main)` (lib.rs, new) replaces four copies of the argv/exit wrapper; `create::main`, `edit::main`, `show::main`, `remote::main` return ExitCode; the four `src/bin/*.rs` return it. Exit code is `output_exit_code(code) & 0xff` as the OS kept before.
- Dead `SPEED_K_STR`, `MEM_M_STR` deleted (remote.rs, former :43-44).
- Named constants instead of literal TR_* integers: remote.rs consts `TR_*_I64` / `TR_OPT_*_C` before `DefaultPort`, used in the tracker-state, ratio/idle-limit, stat-error and getopt-result matches (get_opt_mode, process_args). The "literal arms" deviation comments (remote.1317, .1318, .258, .266, .052 and siblings) reworded.
- `numarg` returns `Result<i64, NotANumber>`; `numarg_or_exit` (two callers) keeps the message, usage and exit (remote.rs).
- let-else: edit.rs file-read loop. Redundant `x.is_none() ||` terms dropped: create.rs `last`, show.rs `current_tier`.
- `compareSecondField` once: show.rs `second_field_order` (three-way, one pass); the 1:1 bool `compareSecondField` kept as the port and as the unit-test oracle.
- Test strengthening: p6_u18 replace-with-one-argument asserts exit code 1, stderr error and usage on stdout; p6_ud_edit source test asserts the exact saved bytes; run_transmission_show spawn/create/clone/read errors now panic with their cause; shared `src/tests/common.rs` `run_edit(prefix, ..)`.

## Changed lines of existing tests (reason)
- p6_u18_utils.rs: `run_edit` body replaced by a call to `common::run_edit("p6_u18", ..)` (shared helper, same temp-file name format); `use`/`mod common` added; `edit_replace_with_one_argument_fails`: `assert!(!out.status.success())` replaced by exit code 1 + stderr + stdout asserts (stronger).
- p6_ud_edit.rs: `run_edit` likewise (`"p6_ud"`, `use std::process::Command` removed, now unused); `edit_remove_then_noop_source_still_saves`: `!contains("udp:B")` replaced by exact byte equality (implies it).
- run_transmission_show.rs: the ignored-error `if let Ok` chain in `run_transmission_show` and the `match` in `compare_files_ignore_eol` replaced by `expect`/panic (a failure now names its cause); the comment above updated. The `//|` lines untouched.

## Skipped (reason / home)
- tr_getopt.rs:104 (UNS-16 rest): nothing left; the file has no `unsafe` and no C stdio call (usage goes through `bprint!`, `--help` exits through `process::exit`); only the unused `use libc;` under the `#include <cstdlib>` line remains, kept with its C line. The shim stdout is D-045/DC-04.
- Single C stdio helper: only `c_stdout_flush` (create.rs) remains, already one helper.
- `for .. enumerate` conversions, `showInfo`/create `tr_main` splits, create/show helper extraction, show.rs `otop` let-else (interleaved `//|` lines), remote.rs `is_none` chains and `ensure_*`/`yes_no`/`send_request` helpers: too invasive for a no-diff-risk pass with `//|` interleaving; stay in RS-15 (remote.rs part is RW-24 territory).
- `#[cfg(target_os = "linux")]`/`compile_error!` and daemon items: daemon crate, track C.
- crate-wide lint allows and `rustfmt::skip` mods in lib.rs: removing them reformats ~5000 lines; left.
