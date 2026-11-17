# UNS-21: libb64 to the `base64` crate

Change: `tr_base64_encode`/`tr_base64_decode` (crypto_utils.rs) now run on `base64` 0.22.1 (GeneralPurpose, STANDARD alphabet, padded encode, `DecodePaddingMode::Indifferent`, `decode_allow_trailing_bits`). Parity shim on decode: bytes outside `A-Za-z0-9+/` (including `=`, line breaks, high bytes) are dropped, a lone trailing sextet is dropped (libb64 emits nothing for it), errors cannot remain after that so `unwrap_or_default` is only a guard. Public signatures unchanged. `tr-libb64-sys` moved to `[dev-dependencies]` as the oracle (Pattern P3); `use tr_libb64_sys::*` removed from the module.

Crate facts: base64 0.22.1, `#![forbid(unsafe_code)]`, no dependencies, no advisory (row added to docs/audit/crates.md). Cargo.lock adds only `base64`; `vendor/base64/` added; existing vendor dirs untouched.

Tests (src/tests/uns21_base64_oracle.rs, registered in tests/mod.rs): `base64_encode_matches_libb64` (all 0/1/2-byte inputs, 8000 random inputs of 0..400 bytes, large sizes), `base64_decode_matches_libb64_exhaustive_short` (every string up to 3 bytes over alphabet+junk set, every 2-byte string), `base64_decode_matches_libb64_random` (10000 pure-random and 10000 alphabet-biased streams with `=`/newline/junk), `base64_roundtrip_and_known_forms_match_libb64` (no padding, extra padding, line-broken, non-zero trailing bits, lone char). Existing `Crypto.base64` and crypto_test pass.

Unsafe (scripts/count-unsafe.sh): crypto_utils.rs 17 -> 10 lines by grep -c (count-unsafe 10 `unsafe`/10 SAFETY after).

Evidence: ci-logs/gu-C14-UNS-21.log (build --locked --offline, crypto_test 14 ok, uns21 4 ok, base64 5 ok, fmt, clippy -D warnings, line-check OK, devcheck 0 findings). ci-logs/gu-C14-UNS-21-first.log is the earlier run (devcheck orphan tag, fixed by using a `[gap:]` comment instead of a `[deviation:]` anchor; no DEV row written, paperwork may add one).
