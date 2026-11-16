# crates/libtransmission/src/tr_macros.rs
lines: 114 | unsafe: 0

## BUG?
- crates/libtransmission/src/tr_macros.rs:52 — `TR_IF_WIN32!` always expands to `$ElseValue`, dropping the C++ `_WIN32` arm (C++ line 46); live callers torrent.rs:3722 and tests/subprocess_test.rs:231 would get the non-Windows value on Windows.
- crates/libtransmission/src/tr_macros.rs:74 — `TR_UCLIBC_CHECK_VERSION!` always returns `0` instead of the C++ version comparison (C++ lines 64-66); it only matches C++ when the uClibc guard (C++ line 60) is inactive.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/tr_macros.rs:52,72 — two `macro_rules!` that pick a platform arm at expansion time; `cfg!(windows)` and a `const fn` or `#[cfg]`-gated const is the idiomatic form.
- crates/libtransmission/src/tr_macros.rs:83,86 — the length constants are `u32` but used as array sizes, forcing `as usize` casts at callers (transmission.rs:1747, net.rs:2191, peer_msgs.rs:2775); a `usize` const removes the casts.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tr_macros.rs:72 — `TR_UCLIBC_CHECK_VERSION!` has no live Rust caller; its only references (file_posix.rs:135, file_capacity.rs:519) are `//|` comment lines, so the macro is unused.

## COMPLEXITY
- none

## REWRITE?
no — constants plus two platform macros; a `cfg!`/`const` swap fixes the items above without restructuring.
