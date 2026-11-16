# crates/libtransmission/src/tests/api_compat_test.rs lines 1-1192
lines: 1192 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/tests/api_compat_test.rs:34,44,146,339,474,552,617,668,728,797,846,868,883,898,913,928,943,958,974,990,1006,1022,1038,1054,1069,1084 — each fixture is `sv!(r#"..."#)` wrapping a raw string; a `pub const X: &[u8] = br#"..."#;` literal (or a plain `&str` const) would drop the macro, if `sv!` has no other purpose.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/api_compat_test.rs:30-1192 — every `//|` block is a line-for-line copy of the Rust raw literal directly below it (pairs at 30/34, 39/44, 50/146, 243/339, 436/474, 513/552, 592/617, 643/668, 694/728, 763/797, 832/846, 861/868, 876/883, 891/898, 906/913, 921/928, 936/943, 951/958, 966/974, 983/990, 998/1006, 1015/1022, 1030/1038, 1047/1054, 1062/1069, 1077/1084); the mirror is uncompiled and nothing checks it against the literal, so drift is silent.
- crates/libtransmission/src/tests/api_compat_test.rs:883,898,913,928,943,958,974,990,1006,1022,1038,1054 — six encryption-response consts and six encryption-request consts differ only by one string value ("preferred"/"required"/"allowed"/"tolerated" and method name); a small helper fn or macro could generate them.
- crates/libtransmission/src/tests/api_compat_test.rs:12,14 — `use crate::api_compat::*;` and `use crate::quark::*;` have no unqualified use of any name from those modules in the file (api_compat is only referenced as qualified `crate::api_compat::convert` at 2230,2305,2347; quark is not referenced), so the globs look unused.
- crates/libtransmission/src/tests/api_compat_test.rs:16 — `use crate::variant::*;` could not be confirmed as used (`tr_variant_serde` at 2224,2296,2338 is outside this range); verify before removing.

## COMPLEXITY
- none

## REWRITE?
no — this chunk is pure JSON fixture data with no logic; the only worthwhile changes are the `sv!` wrapper, the mirror duplication and the imports above.
