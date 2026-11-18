# BUG-34 fixer note (B31-V): quark table (QUARK-RACE, QUARK-GROWTH, INTERNED-B11, A14-B2 NUL part)

## What changed
- quark.rs: one runtime lock covers the runtime search, the id computation and the push (`quark_new_locked`); `tr_quark_lookup` takes the lock once. Static table is `[&CStr; N]` of `c"..."` literals (`to_bytes()` for views), so every static quark string is NUL-terminated. Runtime strings are leaked with `Box::leak` of len+1 bytes (trailing NUL), and the stored view keeps embedded NULs (no `cstr_to_sv` truncation). The three raw writes/unsafe blocks are gone. New `tr_quark_new_parsed` (unknown key interned only while fewer than 4096 parser-minted keys exist, else None) and `tr_quark_runtime_len`.
- interned_string.rs: default/empty view is `c"".to_bytes()` (valid NUL-terminated empty string instead of a dangling pointer).
- variant_benc.rs `Key`, variant_json.rs `Key`/`get_leaf`: use `tr_quark_new_parsed`; past the cap the parse succeeds and the value is dropped.
- tests/quark_test.rs: 6 new tests (also `bug34_past_cap_parse_succeeds_and_known_keys_stay`, `bug34_info_hash_comes_from_raw_info_bytes_past_cap`, both new-only).

## Tests (GR)
- `bug34_concurrent_new_quark_is_consistent` (8 threads): FAILED before (id maps to the wrong string), ok after.
- `bug34_parsed_dict_keys_do_not_grow_table_unboundedly` (100k random keys): FAILED before (grew by 100001), ok after (<= 5000).
- `bug34_nul_in_key_is_not_truncated_and_interned_once`: FAILED before (view truncated), ok after.
- `bug34_interned_c_str_is_nul_terminated`: FAILED before (static entry not NUL-terminated), ok after.
- Logs: ci-logs/gr-B31-BUG-34-before.log, ci-logs/gr-B31-BUG-34-after.log.

## Behaviour changes needing DEV rows (anchors in code)
- quark.002: locked search+id+push, c"" table, NUL-preserving leaked strings.
- quark.003 / variant_benc.010 / variant_json.016: parsed unknown dict keys capped at 4096 interned keys; further unknown keys are not interned and their values are consumed into a scratch node and dropped, so the parse still succeeds (known keys intact; info-hash unaffected, it comes from the raw info bytes). The JSON debug assert `map size == len` became `<=` for the same reason. Owned-key maps (no interning at all) would need the variant Map to key on bytes: not done.
UPSTREAM_BUGS: yes (QUARK-RACE/GROWTH are upstream design; port deviates deliberately).

## unsafe (grep -c) base -> branch
quark.rs 3 -> 0; interned_string.rs 4 -> 4; variant_benc.rs 1 -> 1; variant_json.rs 3 -> 3.

## DEFERRED
- show.rs:752 (A14-B2 compare against raw key bytes, mpsc channel) is another unit/track file; the NUL truncation it relied on is fixed here.
- `c_str()` still returns `*const c_char` (API change to `&CStr` not done: callers in other files).
