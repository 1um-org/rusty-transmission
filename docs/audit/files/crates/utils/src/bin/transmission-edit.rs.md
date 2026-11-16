# crates/utils/src/bin/transmission-edit.rs
lines: 4 | unsafe: 0

## BUG?
- none — the exit status reaches the process through `std::process::exit(code)` in crates/utils/src/edit.rs:827-833, matching the `int` return of upstream/utils/edit.cc:331.

## UNSAFE
- none

## RUSTIFY
- crates/utils/src/edit.rs:828-830 — the entry hand-builds a null-terminated `Vec<*const c_char>` from CStrings; a slice-taking `tr_main` would remove that, but the C-shaped signature is the faithful translation.

## DRY / YAGNI / KISS
- crates/utils/src/bin/transmission-edit.rs:2-4 — identical to the create, remote and show shims except the module name, and the argv block is repeated across crates/utils/src/{create,edit,show,remote}.rs; one shared helper would dedupe it.

## COMPLEXITY
- none

## REWRITE?
no — the shim is minimal and correct; the duplication lives in crates/utils.
