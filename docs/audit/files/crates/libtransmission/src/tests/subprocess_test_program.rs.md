# crates/libtransmission/src/tests/subprocess_test_program.rs
lines: 137 | unsafe: 1

## BUG?
- crates/libtransmission/src/tests/subprocess_test_program.rs:71,86,107 — `let _ = ...write_all(...)` discards write errors, so a failed write still reaches the rename and exit code 0, and the parent reads a truncated result (upstream also ignores stream state here).
- crates/libtransmission/src/tests/subprocess_test_program.rs:128-130 — the `tr_sys_path_rename` result is discarded and the program returns 0 regardless, so a failed rename leaves the parent waiting for a result file that never appears (upstream line 125 also does not check).

## UNSAFE
- crates/libtransmission/src/tests/subprocess_test_program.rs:117 — removable-with-refactor (`std::fs::remove_file(OsStr::from_bytes(&tmp_result_path))`) — raw `libc::remove` on a NUL-terminated pointer; the safe std call removes the same file.

## RUSTIFY
- crates/libtransmission/src/tests/subprocess_test_program.rs:53-60,71,86,107,113,124 — `out: Option<File>` is used as a manual close handle (`take()`, `drop`) and `out.as_mut().unwrap()` is called three times; a plain `File` with early return and scoped drop is idiomatic.
- crates/libtransmission/src/tests/subprocess_test_program.rs:68-75,82-90 — manual `while i < argv.len()` index loops; `for arg in &argv[3..]` is the idiomatic form.
- crates/libtransmission/src/tests/subprocess_test_program.rs:64,79,94 — an `if test_action == b"..."` chain; `match test_action.as_slice()` is clearer.
- crates/libtransmission/src/tests/subprocess_test_program.rs:35,132 — `main_body` returns an `i32` with sentinel codes 1 and 0; `std::process::ExitCode` carries the status without integer-as-status.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/subprocess_test_program.rs:71,86,107 — three copies of `write_all(&bformat!("{}\n", ...))`; one `writeLine` helper covers them.
- crates/libtransmission/src/tests/subprocess_test_program.rs:67-75,82-90 — the `--dump-args` and `--dump-env` loops differ only in the per-arg mapping; one loop with the mapping selected by action removes the duplication.
- crates/libtransmission/src/tests/subprocess_test_program.rs:35 — TEST-ONLY: `main_body`, called only by `main` in this test helper binary.

## COMPLEXITY
- none

## REWRITE?
no — a small helper binary; the cleanups fit in place.
