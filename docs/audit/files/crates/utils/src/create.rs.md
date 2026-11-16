# crates/utils/src/create.rs
lines: 678 | unsafe: 6

## BUG?
- crates/utils/src/create.rs:286,291 — `strtoul(...) * KiB` and `piece_size *= KiB` wrap modulo 2^32, so `-s 4194304` (or `-s 4096M`) silently yields piece_size 0 and the default is used; this matches the C++ truncation at upstream line 285/290, so it is a faithful but unvalidated overflow.
- crates/utils/src/create.rs:180 — the SAFETY comment says argv is kept alive "until the process exits", but the CStrings are owned by `main` (line 673) and dropped when it returns; `optarg_sv` returns `&'static [u8]` that is stored in `app_options` (lines 150-152), which is sound only because every use stays inside `tr_main`.

## UNSAFE
- crates/utils/src/create.rs:14-17 — FFI-required — `extern "C"` declaration of the C `stdout` static (link_name `__stdoutp` on macOS), needed for the `fflush` call.
- crates/utils/src/create.rs:181 — removable-with-refactor (build argv as a `Vec<&CStr>` in `main` and pass it down instead of a raw `*const *const c_char`) — dereferences the raw argv pointer via `shim::cstr_to_sv`.
- crates/utils/src/create.rs:188,195 — FFI-required — calls into C `tr_getopt` and `tr_getopt_usage` with the C option table and Usage string.
- crates/utils/src/create.rs:206 — removable-with-refactor (safe Rust digit parser that reproduces strtoul's leading-whitespace, sign and stop-at-first-non-digit rules) — calls `libc::strtoul` with a raw NUL-terminated pointer.
- crates/utils/src/create.rs:613 — FFI-required — `fflush` on the C stdio stream that `bprint!` writes through (`shim/strings.rs:90`), so the flush must target the same stream.

## RUSTIFY
- crates/utils/src/create.rs:82-110 — `Options` is a `const` and is passed as `Options.as_ptr()` at 188 and 195, which materializes a fresh temporary array per call; declare it `static` to match the stable address of C's `std::data(Options)`.
- crates/utils/src/create.rs:150-152 — the string_view fields are typed `&'static [u8]` with an empty default; `Option<&CStr>` or a lifetime parameter on `app_options` would state the real lifetime without the `'static` claim.
- crates/utils/src/create.rs:186 — `optarg: &mut *const c_char` out-param plus null checks at 201 and 282 could be a wrapper returning `Option<&CStr>`.
- crates/utils/src/create.rs:228-318 — the switch uses bare numeric ASCII codes with comments (`86 /* 'V' */`); byte-literal arms (`b'V'`) on a `u8` view of `c` would remove the comments and the guard arm at 318.
- crates/utils/src/create.rs:212,336 and 344,668 — status is returned as `i32` (0/1, EXIT_FAILURE/EXIT_SUCCESS) instead of `Result`/`ExitCode`.
- crates/utils/src/create.rs:392-394, 417-418, 642-643 — `tr_error` out-param with `operator_bool()` checks; a `Result<_, tr_error>` return would replace the pattern.
- crates/utils/src/create.rs:607 — `last.is_none() || last != Some(current)` is equivalent to `last != Some(current)` since `Option` already compares `None` unequal to any `Some`.
- crates/utils/src/create.rs:491-492,510 — manual `while` index loop with `i += 1` for the file-path sanitization check; `for i in 0..n_files` expresses it directly.

## DRY / YAGNI / KISS
- crates/utils/src/create.rs:145,158-173 — the manual `impl Default for app_options` repeats each field's default and the `EMPTY_VIEW` constant; `#[derive(Default)]` covers it (empty `&[u8]`, `Vec::new`, zeros, false) since `tr_announce_list` already has `default()`.
- crates/utils/src/create.rs:398-411, 422-435, 644-657 — three identical "format `Couldn't <verb> '{path}': {error} ({error_code})`, `beprint!`, return `EXIT_FAILURE`" blocks; one helper would replace all three.
- crates/utils/src/create.rs:627-637, 641-662 — redundant bare `{ ... }` scope blocks wrap the `future.get()` and `builder.save()` error checks; they add nothing.
- crates/utils/src/create.rs:77 and 79-80 — `MyName` is a `&[u8]` while `Usage` is a `&CStr`, two representations for the same kind of constant; one would suffice.
- crates/utils/src/create.rs:530-540 and 550-560 — the file-count and piece-count summaries are parallel `bprint!(fmt_runtime(tr_ngettext!...))` blocks with the same shape; a small helper taking the two templates would remove the duplication.

## COMPLEXITY
- crates/utils/src/create.rs:344 `tr_main` — about 22 branches (eight early-return error paths, option checks, the `&&` piece-size check, and the progress loop); nesting depth 3 at lines 594-601.
- crates/utils/src/create.rs:212 `parseCommandLine` — about 14 branches (loop, done check, nine match arms, guard and default arms, two nested `if`s at 282 and 289); nesting depth 3.

## REWRITE?
no — the file is a faithful line-by-line port of a small CLI, and the items above are local cleanups (Result instead of out-params, derive Default, helper extraction, static options table) rather than a rewrite.
