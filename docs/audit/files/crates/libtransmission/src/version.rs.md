# crates/libtransmission/src/version.rs
lines: 42 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- crates/libtransmission/src/version.rs:1 — `use crate::*;` imports nothing this file references, so it is an unused import.
- crates/libtransmission/src/version.rs:11,17,19,22 — the version literal `"4.1.4"` is repeated as text while MAJOR/MINOR/PATCH (27-31) hold the same numbers; acceptable only because the file mirrors `version.h.in`.
- crates/libtransmission/src/version.rs:13,15 — the revision value `0` is defined twice (`VCS_REVISION` as bytes, `VCS_REVISION_NUM` as `i32`).
- crates/libtransmission/src/version.rs:13,15,22,25,27,29,31,40 — no Rust caller under `crates/` for `VCS_REVISION`, `VCS_REVISION_NUM`, `VERSION_STRING_INFOPLIST`, `BUILD_STRING_INFOPLIST`, `MAJOR_VERSION`, `MINOR_VERSION`, `PATCH_VERSION`, `TR_STABLE_RELEASE`; they mirror CMake macros and are not test-only.

## COMPLEXITY
- none

## REWRITE?
no — a constants-only mirror of `version.h.in` with no logic to rewrite.
