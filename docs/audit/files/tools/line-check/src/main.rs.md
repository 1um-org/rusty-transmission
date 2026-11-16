# tools/line-check/src/main.rs
lines: 98 | unsafe: 0

## BUG?
- tools/line-check/src/main.rs:55 — `print!` of the scaffold output panics on a write error such as a closed pipe (`line-check scaffold ... | head`) instead of reporting it; writing to a locked stdout with `write!` and handling the error would avoid the panic.
- tools/line-check/src/main.rs:44 — any argument starting with `-` is rejected as an option and there is no `--` terminator, so a file whose name begins with `-` cannot be checked.

## UNSAFE
- none

## RUSTIFY
- tools/line-check/src/main.rs:45 — `arg.clone()` copies every file argument; collecting borrowed `&String` or `&str` from `rest` avoids the allocations.

## DRY / YAGNI / KISS
- tools/line-check/src/main.rs:71 — the read-error path prints `"{file}: cannot read file"` without the `line-check:` prefix used at lines 19 and 59, so the error messages are inconsistent.
- TEST-ONLY: none.

## COMPLEXITY
- tools/line-check/src/main.rs:25 `run` — about 18 branch points (subcommand match, while-let, four-arm argument match, `ok_or` `?`, two empty-files checks, scaffold result match, per-file read match, `passed()` check, error loop, final ternary), nesting depth 3; the largest function in this unit.

## REWRITE?
no — a thin CLI over the library; only `run` could be split into argument parsing and per-file checking.
