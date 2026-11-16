# crates/utils/src/bin/transmission-create.rs
lines: 4 | unsafe: 0

## BUG?
- none — the exit status reaches the process through `std::process::exit(code)` in crates/utils/src/create.rs:672-678, matching the `int` return of upstream/utils/create.cc:143.

## UNSAFE
- none

## RUSTIFY
- crates/utils/src/create.rs:673-675 — the entry hand-builds a null-terminated `Vec<*const c_char>` from CStrings; a slice-taking `tr_main` would remove that, but the C-shaped signature is the faithful translation.

## DRY / YAGNI / KISS
- crates/utils/src/bin/transmission-create.rs:2-4 — identical to the edit, remote and show shims except the module name, and the argv block is repeated in crates/utils/src/create.rs:672, edit.rs:827, show.rs:936 and remote.rs:6924; one shared helper would dedupe it.

## COMPLEXITY
- none

## REWRITE?
no — the shim is minimal and correct; the duplication lives in crates/utils.
