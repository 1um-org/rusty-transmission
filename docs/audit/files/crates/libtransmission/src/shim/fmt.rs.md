# crates/libtransmission/src/shim/fmt.rs
lines: 545 | unsafe: 9

## BUG?
- crates/libtransmission/src/shim/fmt.rs:154 — `to_string_lossy()` on the localeconv grouping bytes replaces any byte >= 0x80 (CHAR_MAX 0xFF on unsigned-char targets) with U+FFFD bytes, so `group_digits` reads wrong group sizes; `CStr::to_bytes()` avoids this.
- crates/libtransmission/src/shim/fmt.rs:284 — the `localtime_r` return value is ignored, so on failure `tm` stays zeroed and `fmt_strftime` silently formats a bogus date instead of signalling an error.
- crates/libtransmission/src/shim/fmt.rs:296 — the `gmtime_r` return value is ignored in the same way, and `fmt_strftime_gmt` feeds log.rs:606 and rpc_server.rs:1171.
- crates/libtransmission/src/shim/fmt.rs:266-268 — `strftime_c` returns an empty Vec both for a legitimately empty result and for any failure (output of 8192 bytes or more), so the error is lost.
- crates/libtransmission/src/shim/fmt.rs:359-360 — alignment is chosen by `text.parse::<f64>().is_ok()`, so string arguments such as "nan", "inf" or "1e3" are right-aligned, whereas fmt aligns by argument type.
- crates/libtransmission/src/shim/fmt.rs:336 — `w.parse().unwrap_or(0)` silently turns an overflowing width into 0 instead of failing.
- crates/libtransmission/src/shim/fmt.rs:344 — `p.parse().ok()` silently drops an overflowing precision (becomes no precision) instead of failing.

## UNSAFE
- crates/libtransmission/src/shim/fmt.rs:48,137,246 — FFI-required — `format_to_n` takes a raw `char*` buffer from C-facing callers (utils.rs:1267, remote.rs:1791); the `localeconv` block reads C static storage; the `strftime_c` block calls newlocale/uselocale/strftime with no safe std equivalent.
- crates/libtransmission/src/shim/fmt.rs:281,293 — removable-with-refactor (a safe calendar crate for broken-down local/UTC time, keeping libc strftime only for the C-locale formatting) — both blocks are a `mem::zeroed()` out-param call to `localtime_r`/`gmtime_r`.
- crates/libtransmission/src/shim/fmt.rs:468,472,475,477 — removable-with-refactor (safe slice-based `format_to_n` signature) — these test-only blocks exist only because `format_to_n` takes a raw pointer and count.

## RUSTIFY
- crates/libtransmission/src/shim/fmt.rs:48-65 — raw buffer pointer plus count with the written length returned as a struct; a `&mut [u8]` (or `&mut [MaybeUninit<u8>]`) parameter returning the count is the idiomatic form, with the raw pointer kept only at the C boundary.
- crates/libtransmission/src/shim/fmt.rs:169,175-181 — `libc::c_char::MAX` used as a "no further grouping" sentinel and 0 as a "repeat previous" marker; an enum or `Option<u8>` per group expresses the locale rule directly.
- crates/libtransmission/src/shim/fmt.rs:316-345 — `parse_spec` uses a manual `i` index over a `Vec<char>`; a `Peekable<Chars>` parser removes the index bookkeeping.
- crates/libtransmission/src/shim/fmt.rs:283-285,295-297 — out-param `localtime_r(&tt, &mut tm)` on a `mem::zeroed()` struct with the return discarded; returning `Option<libc::tm>` from the return pointer is the idiomatic shape.
- crates/libtransmission/src/shim/fmt.rs:253-269 — buffer retry loop with hard-coded sizes (128, x4, cap 8192) is C-style sizing for strftime; a single growing attempt or a documented size constant reads more plainly.

## DRY / YAGNI / KISS
- crates/libtransmission/src/shim/fmt.rs:70-72 — the NaN/inf sign-string branches are repeated in `fmt_float` (70-76), `fmt_fixed` (203-208) and `fmt_locale_float` (216-221); one helper serves all three.
- crates/libtransmission/src/shim/fmt.rs:279-300 — `fmt_strftime` and `fmt_strftime_gmt` duplicate the struct setup and differ only in the time conversion call; one helper taking the converter removes a copy.
- crates/libtransmission/src/shim/fmt.rs:8-27 — the `BytePtr` trait exists only to map `*mut i8` and `*mut u8` onto one byte pointer; `format_to_n` could take `*mut c_char` and cast once.
- crates/libtransmission/src/shim/fmt.rs:38-42 — TEST-ONLY: `From<FormatToNResult<P>> for usize` is used only by the test at line 479; production reads the `.size` field (utils.rs:1269); not removed now.
- crates/libtransmission/src/shim/fmt.rs:331-345 — digits are collected into a `String` and re-parsed; `take_while` over the char slice does the same with less code.

## COMPLEXITY
- crates/libtransmission/src/shim/fmt.rs:374 `fmt_runtime` — about 12 branches (match arms, if/else chain for argument lookup, inner loop, panic paths), nesting depth 4.
- crates/libtransmission/src/shim/fmt.rs:309 `parse_spec` — about 9 branches (if/else-if, three digit-collection loops and checks).
- crates/libtransmission/src/shim/fmt.rs:69 `fmt_float` — about 8 branches (NaN, sign, inf, zero, three-way exponent choice, inner `n > 1`).
- crates/libtransmission/src/shim/fmt.rs:159 `group_digits` — about 7 branches (compound while condition, match with nested if), nesting depth 3.
- crates/libtransmission/src/shim/fmt.rs:240 `strftime_c` — about 7 branches (match, if, while, two ifs), nesting depth 3 inside an unsafe block.
- crates/libtransmission/src/shim/fmt.rs:213 `fmt_locale_float` — about 6 branches.

## REWRITE?
no — this is a fmt-library replacement whose C-locale, raw-buffer and strftime paths must stay FFI-bound; the fixes are local.
