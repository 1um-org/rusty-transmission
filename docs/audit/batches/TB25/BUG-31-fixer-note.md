# BUG-31 fixer note (VARIANT-B1, VARIANT-B2, VARIANT-B3, VARIANT-B4)

Code commit: bb1effec (base 5d26aac4).

## What changed and why
- VARIANT-B1 (variant.rs): `trait tr_variant__ValueIf<'s> { fn value_if(this: &'s tr_variant) -> Option<Self> }` (the port's name for upstream's `ValueIf`, kept to avoid renaming); `impl<'s> ValueIf<'s> for &'s [u8]`; `value_if`, `value_if__2`, `Map::value_if`, the private `value_if` helper, `tr_variantGetStrView<'s>` and `tr_variantDictFindStrView<'s>` all tie the view to the variant's borrow. The `*const [u8]` laundering cast and its `unsafe` are gone.
- VARIANT-B2 (variant.rs): the stored view is `V::Alt6(&'static [u8])`. `unmanaged_string(&'static [u8])`, `tr_variantListAddStrView` and `tr_variantDictAddStrView` take `&'static [u8]`. `tr_variant__Alt` / `AltAt<6>` / `VisitorMut::operator_call__7` use `&'static [u8]`, so the mutable visitor cannot write in a forged pointer. The two `unsafe` derefs (visit__2, value_if) are gone. variant_benc.rs: the in-place parse copies every string (`inplace()` becomes a no-op for benc, as it already was for JSON). variant_json.rs: the handler always copies (rapidjson already passes copy=true). Callers that passed non-static data now use `tr_variant::new__2` (copy): resume.rs (6), rpcimpl.rs (13), utils remote.rs (1).
- VARIANT-B3 (variant.rs): `make_raw(&[u8])`, `tr_variantListAddRaw(var, &[u8])`, `tr_variantDictAddRaw(var, key, &[u8])`; 2 `unsafe` removed. Callers: makemeta.rs (1), tr_dht.rs (3), peer_msgs.rs (3).
- VARIANT-B4 (variant.rs): `Map::reserve(n)` asks for total capacity `max(n,16)` (`vec_.reserve(target - len)`); `tr_variantListReserve` reserves `n` past `len` (total `len + n`). `tr_variantDictReserve` and `merge` already pass totals to `Map::reserve`, so they are correct now.

## Files touched (final list, all in handover/wide-files.md "BUG-31"; no new files)
- crates/libtransmission/src/variant.rs: definitions above, plus two compile_fail doctests.
- crates/libtransmission/src/variant_benc.rs: in-place parse copies (line 293).
- crates/libtransmission/src/variant_json.rs: handler always copies (line 191); parameter renamed to `_copy`.
- crates/libtransmission/src/makemeta.rs: `make_raw(&piece_hashes)` (line 1181 only).
- crates/libtransmission/src/tr_dht.rs: 3 AddRaw calls take slices; in the nodes6 look-up a fresh `raw` view, because the first view borrows `top` (compiler-driven).
- crates/libtransmission/src/peer_msgs.rs: 3 AddRaw calls take slices (`in_addr.s_addr.to_ne_bytes()`, `in6_addr.s6_addr`, `&buf[..len]`); the unused `begin` pointer is dropped.
- crates/libtransmission/src/resume.rs: 6 unmanaged_string calls on non-static data now copy.
- crates/libtransmission/src/rpcimpl.rs: 13 unmanaged_string calls on non-static data now copy. That includes `sitename` (1138), which got a `'static` view only through an unbounded `&*raw` deref. comment, creator, name and source (the 4 lines with no anchor) now copy, as upstream does (`return tor.comment();` etc.).
- crates/libtransmission/src/api_compat.rs: convert_keys `Str` impl and `operator_call__7` use `&'static [u8]` (compiler-driven; 1 `unsafe` removed).
- crates/utils/src/edit.rs (compiler-driven): a fresh `sv` per look-up in removeURL and replaceURL. Two views are copied before metainfo is changed: the announce view in removeURL's "use first tier as announce" step, and `announce` in addURL. Output is unchanged.
- crates/utils/src/remote.rs: `set_group` copies the group (line 1291).
- crates/libtransmission/src/tests/variant_test.rs: new GR tests (appended at the end, not from upstream).
- Not touched: daemon.rs, test_fixtures.rs and the other compiler-driven files in the list (cargo check accepted them unchanged).

## Regression tests (GR)
- `variant::tr_variant::value_if__2` doctest (compile_fail): before, "Test compiled successfully, but it's marked `compile_fail`" (FAILED). After: ok, and compiling the body by hand gives `error[E0597]: v does not live long enough`. This is a type-level GR.
- `variant::tr_variant::unmanaged_string` doctest (compile_fail): before FAILED (it compiled). After: ok, with `error[E0597]: buf does not live long enough ... argument requires that buf is borrowed for 'static`.
- `tests::variant_test::bug31_benc_inplace_strings_outlive_input`: before FAILED natively (`left: Some([22, 72, 20]) right: Some([97, 98, 99])`, freed memory read), and Miri SB gives `UB: constructing invalid value of type &[u8]: encountered a dangling reference (use-after-free) @ variant.rs:1749`. After: ok, and Miri SB/TB clean.
- `tests::variant_test::bug31_map_reserve_is_total_capacity`: before FAILED (`capacity 164`), after ok.
- `tests::variant_test::bug31_list_and_dict_reserve_are_total_capacity`: before FAILED (`list capacity 192`), after ok.
- `tests::variant_test::bug31_merge_does_not_overallocate`: before FAILED (`capacity 192`), after ok.
- `tests::variant_test::bug31_add_raw_takes_slices` (type-level GR, includes empty slices): before, E0061 (old ptr+len API rejects `&[u8]`). After: ok.
- Logs: ci-logs/gr-TB25-BUG-31-before.log, ci-logs/gr-TB25-BUG-31-after.log.

## Gates run by the fixer
- cargo check --workspace --all-targets, cargo clippy --workspace --all-targets -D warnings, cargo fmt --check: pass. line-check: OK on all 12 changed files.
- Module tests (after log): libtransmission lib tests variant, json, benc, serializer, api_compat, makemeta, peer_msgs, resume, rpc, dht, settings, phase6_regress, torrent_magnet and torrent_queue: 225 passed, 0 failed, 2 ignored (the existing RpcTest_DISABLED_* tests). utils: 9+13+3+6 passed. daemon: 4 passed.
- GM: Miri SB (ci-logs/gm-TB25-BUG-31-sb.log): variant_test 36 clean. VariantTest_variantFromBufFuzz was stopped after 20 min; it is a known 3000 s timeout on the base. benc_test 2 clean. json_test 28 are `ffi: newlocale`, not runnable under Miri, same as the base.
- Miri TB, MIRI_TREE=1 (ci-logs/gm-TB25-BUG-31-tb.log): 38 clean, 28 ffi, 0 failing (fuzz skipped).
- devcheck: 26 d-orphan-tag findings, which are the new anchors below. They wait for the paperwork rows.

## Behaviour changes that need DEV rows (anchors in the code)
- variant.006 | crates/libtransmission/src/variant.rs | 549, 889, 1084, 2274, 2381 | ValueIf<'s> ties string views to the variant's borrow. Unmanaged string views are `&'static [u8]` (unmanaged_string, tr_variantListAddStrView, tr_variantDictAddStrView take `&'static`). Upstream's string_view lifetime contract is now enforced by the compiler.
- variant.007 | crates/libtransmission/src/variant.rs | 518, 2283, 2364 | make_raw, tr_variantListAddRaw and tr_variantDictAddRaw take `&[u8]` instead of (void const*, size_t).
- variant_benc.009 | crates/libtransmission/src/variant_benc.rs | 293 | the in-place benc parse copies strings. Output is the same, with one copy per string.
- variant_json.015 | crates/libtransmission/src/variant_json.rs | 191 | the JSON String handler always copies.
- resume.505 | crates/libtransmission/src/resume.rs | 355, 408, 831, 883, 1956, 1965 | unmanaged_string on torrent-owned data becomes a copy (new__2).
- rpcimpl.507 | crates/libtransmission/src/rpcimpl.rs | 975, 1130, 1135, 1138, 1534, 1571, 1575, 1654, 3757 | the same, for labels, tracker announce/scrape/sitename, download_dir, group, hash_string, primary_mime_type and units.
- remote.653 | crates/utils/src/remote.rs | 1291 | set_group copies the group.
- VARIANT-B4 (reserve) restores the upstream semantics and needs no DEV row. Ledger/fix note only.

## unsafe count (grep -c unsafe), base 5d26aac4 -> after
api_compat.rs 8 -> 7, makemeta.rs 2 -> 2, peer_msgs.rs 96 -> 94, resume.rs 81 -> 81, rpcimpl.rs 113 -> 113, tests/variant_test.rs 19 -> 19, tr_dht.rs 63 -> 63, variant.rs 15 -> 10, variant_benc.rs 1 -> 1, variant_json.rs 3 -> 3, utils/edit.rs 2 -> 2, utils/remote.rs 65 -> 65. Total 468 -> 460.

Upstream-inherited: n. The C++ string_view contract is documented upstream. The port's safe signatures claimed more than they guaranteed, and reserve was a translation error.
