# crates/libtransmission/src/subprocess.rs
lines: 24 | unsafe: 0

## BUG?
- crates/libtransmission/src/subprocess.rs:24 — the unconditional re-export of `subprocess_posix` has no `cfg(unix)` gate and there is no Windows counterpart, although upstream has subprocess-win32.cc; lib.rs:339 and 344 are also ungated, so the crate has no Windows spawn path.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- crates/libtransmission/src/subprocess.rs:1 — `use crate::*;` is not referenced by anything in this file (the only item is the `pub use` at line 24), so it is a dead import.

## COMPLEXITY
- none

## REWRITE?
no — this is a one-line re-export; the needed change is a platform `cfg` split with a Windows module, not a rewrite.
