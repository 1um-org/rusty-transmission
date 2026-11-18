# BUG-34 fixer note (B31-V2 rework): owned lazily-interned map keys, NUL-inclusive interned slices

Replaces the cap design of the first BUG-34 commits (cell G0 failure: ci-logs/ci-B31.log, GM failure: ci-logs/miri-B31-sb.log).

## Why
- G0: the 4096 parser-key cap is process-wide. The 100k-key test filled it, so 6 VariantTest tests lost keys in the same test process (bencParseAndReencode, bencSortWhenSerializing, bencToJson, mergeMapsCreatesCombinedMap, mergeMapsOverwritesSrcMapEntries, visitsNodesDepthFirst). A daemon would drop real keys the same way.
- GM: `c_str()` pointed into a len-byte slice, so reading its NUL was out of the Stacked Borrows tag (quark_test::bug34_interned_c_str_is_nul_terminated).

## What changed
- variant.rs: new `tr_variant__MapKey { name: Option<Box<[u8]>>, q: OnceLock<tr_quark> }` (from_quark, from_bytes = lookup else owned bytes, known_quark, quark() = intern on demand, bytes()). Map entries are `(tr_variant__MapKey, tr_variant)`. find/find__2/contains/erase/replace_key match by id, or by bytes against `tr_quark_get_string_view(key)` for entries never interned. iter()/iter_mut() yield `&tr_quark` via `key.quark()` (interns on demand, uncapped, as C++); new `iter_keys()`, `operator_index_key`, `tr_variantDictAddKey` never intern; merge clones keys; tr_variantDictChild interns on demand.
- variant_benc.rs / variant_json.rs: parsers build a MapKey (lookup, else owned bytes), never intern; scratch/dropped-node path, `skip_value_`, `dropped_` removed; `sorted_entries` returns key bytes borrowed from the map. JSON debug assert is `size <= len` (duplicate keys share one entry; BUG-32 test).
- quark.rs: cap, `parsed_key_count`, `tr_quark_new_parsed` removed; runtime table stores the full leaked `&'static [u8]` (len + 1); new `tr_quark_get_bytes_with_nul(q)`; `tr_quark_get_string_view` drops the terminator. One lock and the c"" static table kept.
- interned_string.rs: keeps the NUL-inclusive slice `sz_`; `sv()` = `sz_` without its last byte; `c_str()`/`data()` = `sz_.as_ptr()`.
- api_compat.rs:1363 (outside the V block, compiler-forced, listed in inflight-B.txt): `entry_at(i).0` is a MapKey, now `*...0.quark()`.
- tests/variant_test.rs: bug32_json_duplicate_and_empty_keys_do_not_assert asserts size 3, empty key kept, last duplicate wins (was: "not empty").
- tests/quark_test.rs: `bug34_parsed_dict_keys_do_not_grow_table_unboundedly` (100k keys: every parse succeeds, key kept, benc round-trip byte-exact, JSON for 1000, none of the 100k keys interned (exact lookups), table growth < 1000 as noise bound since other tests intern in parallel), `bug34_unknown_key_kept_and_round_trips` (replaces past-cap test: kept, round-trips, `tr_quark_lookup` None until iter() interns), `bug34_late_interned_key_matches_parsed_entry` (new), `bug34_interned_c_str_is_nul_terminated` (through the NUL-inclusive slice, no unsafe), info-hash test renamed `bug34_info_hash_comes_from_raw_info_bytes_with_unknown_key`.

## Evidence
- Before (6 failures, one process): ci-logs/gr-B31-BUG-34c-before.log. After: ci-logs/gr-B31-BUG-34c-after.log, `cargo test -p libtransmission --lib` = 1019 passed, 0 failed, 12 ignored (needs `cargo build -p libtransmission --bins` first for the subprocess-test helper).
- Miri SB on the bug34_* quark tests (100k test skipped): ci-logs/gm-B31-BUG-34c-sb.log.
- cargo check --workspace --all-targets, clippy -D warnings, fmt --check, line-check on 9 files: clean.

## DEV rows
quark.002, quark.003, variant_benc.010, variant_json.016 text and lines updated in place; variant.009 new. UPSTREAM_BUGS: QUARK-GROWTH and INTERNED-B11 notes updated. DECISIONS D-3732.

## unsafe (grep -c) e83aa79a -> now
quark.rs 0 -> 0; interned_string.rs 4 -> 4; variant.rs 10 -> 10; variant_benc.rs 1 -> 1; variant_json.rs 3 -> 3; benc.rs 0 -> 0; api_compat.rs 7 -> 7; tests/quark_test.rs 3 -> 1; tests/variant_test.rs 19 -> 19.

## Residual growth paths (untrusted dict iterated with iter() / entry_at().0.quark() / tr_variantDictChild interns each key, uncapped, as C++)
- crates/libtransmission/src/api_compat.rs:1363 (convert_keys over every dict of an RPC request/response: all keys of a client-sent JSON-RPC body are interned). Not fixed here (track-owned call site; would need a bytes-based convert_key).
- crates/libtransmission/src/session.rs:3892 (bandwidth-groups settings file, local and trusted).
- Not paths: peer_msgs.rs:2980 LTEP "m" dict is read with fixed keys via tr_variantDictFindDict/FindInt (find by id, no intern); announcer_http.rs and torrent_metainfo.rs read fixed keys only; announce_list.rs:734 iterates a BTreeMap, not a variant.
