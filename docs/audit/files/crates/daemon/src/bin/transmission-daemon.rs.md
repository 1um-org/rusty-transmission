# crates/daemon/src/bin/transmission-daemon.rs
lines: 4 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none

## REWRITE?
no — a 3-line shim; the exit code is propagated by `daemon::daemon::main` at crates/daemon/src/daemon.rs:2222-2228 via `process::exit(code)`, so discarding its `()` return here is safe.
