# crates/libtransmission/src/shim/fast_float.rs
lines: 237 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/shim/fast_float.rs:20-33 — `Errc` plus `ptr`/`value` out-state with sentinels (ptr 0, value 0.0 at L90-91 and L98-101) stands in for `Result`; a `Result<Parsed, Errc>` could carry the value on the ResultOutOfRange arm.
- crates/libtransmission/src/shim/fast_float.rs:63-72,114-116,121-123,138-140 — manual `while p != end && is_digit(input[p])` cursor loops; `take_while`/`position` over a slice iterator are the idiomatic form.
- crates/libtransmission/src/shim/fast_float.rs:49-54,106-112 — sign handled by hand with `first`/`minus` indices; `strip_prefix(b"-")` expresses the same thing.

## DRY / YAGNI / KISS
- crates/libtransmission/src/shim/fast_float.rs:35-37 — `is_digit` is a one-line wrapper over `u8::is_ascii_digit`; call the std method directly.
- crates/libtransmission/src/shim/fast_float.rs:145-148 — the nonzero-significand check rescans the mantissa; a flag set during the digit scan at L114-124 removes the second pass.
- crates/libtransmission/src/shim/fast_float.rs:43-54,106-111 — the leading `-` is consumed in from_chars_f64 and again in parse_infnan; passing the already-stripped slice removes the duplicate sign handling.

## COMPLEXITY
- crates/libtransmission/src/shim/fast_float.rs:96 — from_chars_f64, ~16 branches (if-chains with `||`, four while loops, exponent branch, final range check), nesting 3.
- crates/libtransmission/src/shim/fast_float.rs:43 — parse_infnan, ~10 branches (sign, length, nan/inf prefixes, nan(...) scan loop), nesting 4.

## REWRITE?
no — a focused, well-documented port of fast_float's general-format path; the gains are local cleanups.
