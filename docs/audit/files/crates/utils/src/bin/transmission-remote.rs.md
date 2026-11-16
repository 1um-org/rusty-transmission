# crates/utils/src/bin/transmission-remote.rs
lines: 4 | unsafe: 0

## BUG?
- crates/utils/src/remote.rs:6926 — argv strings are built with `arg.as_ptr() as *mut c_char` from shared CString borrows and passed as writable; this is sound only because remote's tr_main writes pointer slots (remote.rs:6860), not the argument bytes, so a later write into those bytes would be UB.

## UNSAFE
- none

## RUSTIFY
- crates/utils/src/remote.rs:6926-6928 — the entry hand-builds a null-terminated `Vec<*mut c_char>` from CStrings and casts const to mut; a slice-taking `tr_main` that owns its argument vector would remove both the cast and the raw array.

## DRY / YAGNI / KISS
- crates/utils/src/bin/transmission-remote.rs:2-4 — identical to the create, edit and show shims except the module name, and the argv block is repeated across crates/utils/src/{create,edit,show,remote}.rs; one shared helper would dedupe it.

## COMPLEXITY
- none

## REWRITE?
no — the shim is minimal; the pointer-cast hazard in crates/utils/src/remote.rs:6926 is a local fix.
