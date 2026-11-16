# crates/utils/src/bin/transmission-show.rs
lines: 4 | unsafe: 0

## BUG?
- none — the exit status reaches the process through `std::process::exit(code)` in crates/utils/src/show.rs:936-942, matching the `int` return of upstream/utils/show.cc:409.

## UNSAFE
- none

## RUSTIFY
- crates/utils/src/show.rs:938-940 — the entry hand-builds a null-terminated `Vec<*const c_char>` from CStrings; a slice-taking `tr_main` would remove that, but the C-shaped signature is the faithful translation.

## DRY / YAGNI / KISS
- crates/utils/src/bin/transmission-show.rs:2-4 — identical to the create, edit and remote shims except the module name, and the argv block is repeated across crates/utils/src/{create,edit,show,remote}.rs; one shared helper would dedupe it.

## COMPLEXITY
- none

## REWRITE?
no — the shim is minimal and correct; the duplication lives in crates/utils.
