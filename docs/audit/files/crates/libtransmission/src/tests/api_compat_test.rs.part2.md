# crates/libtransmission/src/tests/api_compat_test.rs lines 1193-2353
lines: 1161 | unsafe: 0

## BUG?
- crates/libtransmission/src/tests/api_compat_test.rs:2188,2192,2196,2200,2204,2208,2212,2216 — Test names say "tr5 -> tr4" but the source fixture is the legacy tr4 payload (should read "tr4 -> tr4"), so failures are reported under the wrong label; the same mislabel is copied from upstream tests/libtransmission/api-compat-test.cc.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/tests/api_compat_test.rs:2142,2269,2327 — Fixed-length arrays `[TestCase; 74]`, `[TestCase; 20]`, `[TestCase; 4]` with hand-counted lengths that can drift from the rows; use a slice (`&[TestCase]`) instead.
- crates/libtransmission/src/tests/api_compat_test.rs:2228-2230,2303-2305,2345-2347 — `ASSERT_TRUE!(parsed.is_some())` followed by `parsed.as_mut().unwrap()`; idiomatic form is `let Some(mut parsed) = serde.parse(src) else { panic!(...) };`.
- crates/libtransmission/src/tests/api_compat_test.rs:1193-2050 — Fixtures are inline `sv!(r#"..."#)` strings and hand-escaped `b"..."` literals; they could be `include_bytes!` from fixture files, which would also remove the need for the pretty-printed `//|` copies.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/api_compat_test.rs:2222-2232,2294-2307,2336-2349 — The three test loops repeat the same parse/convert/serialize/compare body and differ only in the serde constructor and the `inplace()` call; one helper taking the serde would remove the copies.
- crates/libtransmission/src/tests/api_compat_test.rs:1193-2050 — Every fixture appears twice, as a pretty-printed `//|` C++ comment and as a Rust literal (e.g., `LegacyResumeBenc` at 1899 and `ResumeBenc` at 2049 duplicate their `//|` blocks); the comments are porting reference, so consolidate only if the reference is no longer needed.
- crates/libtransmission/src/tests/api_compat_test.rs:2063-2139,2246-2268,2321-2326 — The `//|` C++ case tables duplicate the Rust `TestCases` arrays line for line; kept as parity reference, candidate for removal once the port is signed off.
- crates/libtransmission/src/tests/api_compat_test.rs:1193-1292,1396-1495 — `LegacySettingsJson` and `CurrentSettingsJson` are near-identical (differ only in key separators and enum values); test data duplication, not removable without losing the tr4/tr5 pairing.

## COMPLEXITY
- none

## REWRITE?
no — the range is a flat table-driven test port with no unsafe and no complex control flow; the items above are local fixes.
