# B65 RS-09 fixer note (variant leftovers)

Done:
- `tr_variant__Map::sorted_entries()` (variant.rs, after `iter_keys`); `sorted_entries` in variant_benc.rs and variant_json.rs now call it (`sort_unstable_by_key` on the key bytes, dead pointer tie-break dropped; keys are unique). `//|` and deviation-tag lines unchanged.
- tests/variant_test.rs: `assert_ne!(Original, WillBeReplaced)` restores upstream's static_assert.
- tests/benc_test.rs: asserts `benc::parse_with_error(..).is_ok()`.

Already done before this unit (current code checked): `insert_or_assign` single search (variant.001), RW-03..06 items.

Skipped:
- quark `+1` chain macro: optional, and would rewrite 1:1 `//|`-interleaved consts.
- interned_string `From`/`PartialEq`/`AsRef`/`iter()`: the `new__N`/`operator_*` methods sit between `//|` lines and have callers; adding trait impls beside them would only duplicate, removing them reorders `//|`. Left for DC-03.
- values tests helpers: values_test.rs is a 1:1 mirror with one-line cases; no helper worth extracting without touching `//|`-adjacent lines (and `Value__Units` use is the type under test).
- variant/test DRY items (end-pointer assert x14, `map.as_ref().unwrap()`): per-line `//|` mirrors; extraction would alter `//|` adjacency. Skipped.

Unsafe: no module touched changes unsafe (variant.rs, variant_benc.rs, variant_json.rs, tests): 0 removed, 0 moved, 0 added.

Tests (linux container): cargo check --workspace --all-targets ok; clippy -D warnings ok; fmt check ok; lib variant 52, benc 15, json 53, quark 10, values 8 passed, 0 failed. Log ci-logs/gr-B65-RS-09-after.log. Line check `git diff 07a54259 | grep '^[-+] *//[|@]'` empty. No behaviour change, no DEV row.
