# crates/tr-miniupnpc-sys/build.rs
lines: 114 | unsafe: 0

## BUG?
- crates/tr-miniupnpc-sys/build.rs:23 — non-Linux/macOS/Windows targets pass Cargo's lowercase OS name (e.g. "freebsd", "solaris") where miniupnpcstrings.h.cmake:4 expects CMAKE_SYSTEM_NAME (e.g. "FreeBSD", "SunOS"), so the OS string miniupnpc reports diverges from upstream on those hosts.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- crates/tr-miniupnpc-sys/build.rs:52,90 — `MINIUPNP_STATICLIB` is defined for cc (line 52) and again as a bindgen clang arg (line 90).
- crates/tr-miniupnpc-sys/build.rs:99 — TEST-ONLY: `strupnperror` is allowlisted and called only from crates/tr-miniupnpc-sys/tests/link.rs:7,9.

## COMPLEXITY
- crates/tr-miniupnpc-sys/build.rs:8 — `main`, roughly 8 branches (OS match, windows/else, the `_XOPEN_SOURCE` guard, two apple checks), nesting depth 3; moderate, not worth splitting.

## REWRITE?
no — a faithful port of the CMake static target; only the OS-name mapping needs fixing.
