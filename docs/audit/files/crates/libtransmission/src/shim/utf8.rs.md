# crates/libtransmission/src/shim/utf8.rs
lines: 196 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/shim/utf8.rs:54 — `validate_next` returns an error-code enum plus an index `(UtfError, usize)` where the index is meaningless on error; `Result<usize, UtfError>` is the idiomatic form and makes the `Ok` variant at line 15 unnecessary.
- crates/libtransmission/src/shim/utf8.rs:95 — hand-rolled UTF-8 encoder; `char::from_u32(replacement)` plus `encode_utf8` would express it for the valid replacement code points callers pass.

## DRY / YAGNI / KISS
- crates/libtransmission/src/shim/utf8.rs:11 — TEST-ONLY: `REPLACEMENT_MARKER` is referenced only by the test module (line 154); production passes the literal `0xFFFD` (utils.rs:963), so it is not removed now.
- crates/libtransmission/src/shim/utf8.rs:75 — KISS: the eight-arm `(length, n)` match re-spells utfcpp's per-length shift table; the standard seed `lead & (0x7f >> length)` and accumulation `(cp << 6) | (b & 0x3f)` give the same values for every sequence that reaches the arm.

## COMPLEXITY
- crates/libtransmission/src/shim/utf8.rs:54 — `validate_next`, roughly 14 branches (four early returns, the trail loop, the length match with its `unreachable!` arm, the `||` range check, the overlong check), nesting depth 3.
- crates/libtransmission/src/shim/utf8.rs:114 — `utf8_replace_invalid`, roughly 7 branches (outer loop, four-arm match, inner `while` with `&&`).

## REWRITE?
no — the port reproduces utfcpp's replacement count per invalid sequence, which `std::str::from_utf8_lossy` does not (for example `\xed\xa0\x80` gives one U+FFFD here, per test line 182, but three under std).
