# BUG-31 variant lifetimes and raw slices (TB25, track B, D-3101)

## Cause
VARIANT-B1..B4 in docs/audit/review/variant.md. The safe `ValueIf` signature let a string view outlive the variant it came from. `unmanaged_string` stored a raw `*const [u8]` behind a safe constructor, and the mutable visitor could write one in. `make_raw` and `AddRaw` took (pointer, length) pairs. `Map::reserve` and `tr_variantListReserve` added `n` to the current length where C++ reserves a total capacity. None of these is upstream-inherited (review column: n).

## Fix
Code commit bb1effec, summarised in docs/audit/batches/TB25/BUG-31-fixer-note.md. The variant views are tied to the borrow (`ValueIf<'s>`). Unmanaged strings are `&'static [u8]`, and callers with non-static data copy. `make_raw`, `tr_variantListAddRaw` and `tr_variantDictAddRaw` take `&[u8]`. Reserve is total capacity. Behaviour changes are DEV variant.006, variant.007, variant_benc.009, variant_json.015, resume.505, rpcimpl.507 and remote.653.

## Files
variant.rs, variant_benc.rs, variant_json.rs, api_compat.rs, makemeta.rs (line 1181 only), tr_dht.rs, peer_msgs.rs, resume.rs, rpcimpl.rs (compiler-driven or call-site changes), utils edit.rs and remote.rs, tests/variant_test.rs (new tests). daemon.rs and tests/test_fixtures.rs are unchanged.

## Tests (GR)
- compile_fail doctests `variant::tr_variant::value_if__2` and `variant::tr_variant::unmanaged_string`: type-level, FAILED before (compiled), ok after.
- `tests::variant_test::bug31_benc_inplace_strings_outlive_input`: FAILED before (freed memory read), ok after; Miri SB and TB clean.
- `bug31_map_reserve_is_total_capacity`, `bug31_list_and_dict_reserve_are_total_capacity`, `bug31_merge_does_not_overallocate`: FAILED before (capacity too large), ok after.
- `bug31_add_raw_takes_slices`: type-level, E0061 before, ok after.
- Logs: ci-logs/gr-TB25-BUG-31-before.log, ci-logs/gr-TB25-BUG-31-after.log, ci-logs/gm-TB25-BUG-31-sb.log, ci-logs/gm-TB25-BUG-31-tb.log.

## Records
- DEVIATIONS.md: variant.006, variant.007, variant_benc.009, variant_json.015, resume.505, rpcimpl.507, remote.653 (one row each).
- UPSTREAM_BUGS.md: no entry (no item is upstream-inherited).
- LEDGER.csv: no row (as BUG-41).
- DECISIONS.md: D-3100 (scope, COORD 25), D-3101 (fix summary).
- Fixer note: docs/audit/batches/TB25/BUG-31-fixer-note.md.
