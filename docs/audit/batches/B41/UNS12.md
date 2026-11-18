# UNS-12 variant local (B41)

- What: owned-stack `tr_variant_builder` shared by benc and JSON parsing; `tr_variantDictFind` returns `Option<&mut tr_variant>`; safe `tr_variant__Val` for `Option<&CStr>`/`&CStr`; recursive JSON writer over `&mut W`.
- Files: variant.rs, variant_benc.rs, variant_json.rs, interned_string.rs, tests/variant_test.rs, tests/json_test.rs (mirror lines kept; line-check OK).
- Tests: `cargo test -p libtransmission --lib` filters variant, json, benc, serializer, interned, quark, api_compat: 120 passed (ci-logs/ut-B41-UNS12-after.log).
- Unsafe (grep -c unsafe): variant.rs 10 -> 1, variant_benc.rs 1 -> 0, variant_json.rs 3 -> 0, interned_string.rs 4 -> 1, tests/variant_test.rs 19 -> 0, tests/json_test.rs 2 -> 0. Total of these files 39 -> 2.
- Deferred: variant.rs `*const/*mut c_char` Val impls; interned_string.rs `operator_ne__3`; quark.rs:3061-3067 `Box::leak` (track A, A39).
- D-number: D-4710. Commit: e662369d.
