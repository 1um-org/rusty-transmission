# crates/libtransmission/src/shim/strings.rs
lines: 432 | unsafe: 6

## BUG?
- crates/libtransmission/src/shim/strings.rs:106-112 — `cstr_to_sv` takes a borrowed C pointer and returns `&'static [u8]`, so the lifetime is unchecked and a caller can keep the slice after the C string is freed (only the safety comment guards it).
- crates/libtransmission/src/shim/strings.rs:106-108 — a null pointer yields `b""` where C++ `std::string_view{nullptr}` is undefined, so a null bug in a caller becomes a silent empty string.
- crates/libtransmission/src/shim/strings.rs:46-58 — `bdecode` maps every char in U+10FF00..=U+10FFFF to a raw byte, so a literal char in that range passed to `bformat!`/`bwrite!` without `B(...)` is silently corrupted (50-51).
- crates/libtransmission/src/shim/strings.rs:273-282 — the `fwrite` return value is ignored, so a short write or error on stdout/stderr is dropped; `c_stdout_write`/`c_stderr_write` (285-294) cannot report it either.

## UNSAFE
- crates/libtransmission/src/shim/strings.rs:106 — FFI-required — `unsafe fn` taking a C `char*` from libc/libevent callers; the `CStr::from_ptr` at 111 sits in the unsafe fn body without an inner `unsafe` block.
- crates/libtransmission/src/shim/strings.rs:279 — FFI-required — `libc::fwrite` on a C `FILE*`.
- crates/libtransmission/src/shim/strings.rs:287,293 — removable-with-refactor (use `libc::stdout`/`libc::stderr` if the pinned libc exposes them for macOS; the `extern "C"` block at 264-269 then goes) — reads of C globals.
- crates/libtransmission/src/shim/strings.rs:345,351 — FFI-required — test-only calls of `cstr_to_sv` with a `c_str` buffer and a null pointer.

## RUSTIFY
- crates/libtransmission/src/shim/strings.rs:106-112 — raw `*const c_char` input with a `'static` output; an input of `&CStr` returns `&[u8]` bounded by the input borrow.
- crates/libtransmission/src/shim/strings.rs:116-133 — hand-rolled NUL-terminated buffer; `std::ffi::CString` is the idiomatic form but rejects interior NUL bytes that C++ `c_str()` accepts, so swap only if no caller passes NUL bytes.
- crates/libtransmission/src/shim/strings.rs:223-262 — `usize::MAX` sentinel (`npos`) returned instead of `Option<usize>`; `Option` is idiomatic, but the callers (file_posix.rs:405, web_utils.rs:821) compare against npos, so the change ripples.
- crates/libtransmission/src/shim/strings.rs:9-13 — `sv!` macro that only calls `.as_bytes()`; a `b"..."` literal does the same (rpc_server.rs:1265 uses `sv!("?#")`).

## DRY / YAGNI / KISS
- crates/libtransmission/src/shim/strings.rs:240-262 — four `sv_find_*_of` functions repeat the same `position`/`rposition` plus `unwrap_or(SV_NPOS)` pattern; one helper taking a predicate covers all four.
- crates/libtransmission/src/shim/strings.rs:171-208 — `SvNeedle` bodies for `[u8]`, `[u8; N]` and `Vec<u8>` repeat the starts_with/ends_with logic; the two wrapper impls only delegate.
- crates/libtransmission/src/shim/strings.rs:136-150 — `HasCStr for Vec<u8>` duplicates the `[u8]` impl; method calls on a `Vec<u8>` auto-deref to the `[u8]` impl, so the Vec impl is redundant unless a generic bound needs it.
- crates/libtransmission/src/shim/strings.rs:224 — `sv_find` returns the literal `usize::MAX` while `SV_NPOS` is defined at 236 for the same value.
- TEST-ONLY: crates/libtransmission/src/shim/strings.rs:227-229 — `sv_starts_with` has no production caller; only the tests at 362-366 call it (re-exported at shim/mod.rs:54).
- TEST-ONLY: crates/libtransmission/src/shim/strings.rs:231-233 — `sv_ends_with` has no production caller; only the tests at 364-367 call it (re-exported at shim/mod.rs:52).

## COMPLEXITY
- none

## REWRITE?
no — the byte-string, escape and C-stdio helpers are a deliberate port of C++ string_view and fmt behaviour; the items above are local RUSTIFY and bug fixes.
