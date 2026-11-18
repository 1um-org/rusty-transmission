# RW05 fixer note (variant API layer rewrite, cell B48)

Base: 7e1271f2. Branch B48. `variant.rs` keeps its `//@ upstream:` header and every `//|` line (line-check OK, 1179 mirror lines unchanged), so the marker form is not changed and there is no last-1to1 sha for this unit. The storage semantics (what a `tr_variant` holds, serialized bytes, error texts) are unchanged.

## Done in earlier units (not redone)
VARIANT-B1..B4 (BUG-31), owned-stack builder and safe DictFind/CStr overloads (UNS-12), owned map keys (BUG-34).

## What changed (crates/libtransmission/src/variant.rs, 2743 -> ~2450 lines)
- `tr_variant__val_` with `Alt0..Alt8` is now `enum Val { Empty, Null, Bool, Int, Real, Str, StaticStr, List, Map }` (payloads unchanged, so `get_if` still hands out `&mut nullptr_t`, `&mut Vec<u8>` and so on).
- `From<T> for Val` replaces the per-type `assign_to` impls (one macro for the scalar types, plus `&[u8]`, `&CStr`, `Option<&CStr>`, `*const/*mut c_char`, `Vec`, `Map`, `tr_variant`). `tr_variant__Val` stays as a thin compat trait: `impl<T: Into<Val>> tr_variant__Val for T`; the hand-written enum impls of other files keep compiling unchanged.
- One accessor trait `tr_variant__Alt { alt, alt_mut }` (macro) replaces `std_get_if`/`std_get_if__2` pairs; the const-index `get_if__3/__4` and the `tr_variant__AltAt` table (nine impls) are gone (only variant.rs and two lines of variant_test used them; adapted).
- `HoldsAlternative` is one macro table. `ValueIf` impls for i64/bool/f64/&[u8] are plain `match` on `Val` (no `index()`/`tr_variant__Type` round trip).
- New lifetime-tied accessors: `as_bytes/as_int/as_bool/as_real/as_list(_mut)/as_map(_mut)`. `value_if::<T>`/`value_if__2::<T>` unchanged (no call-site churn).
- `Map`: one search `position()`; `find`/`find__2`, `contains`, `erase`, `replace_key`, `operator_index`, `try_emplace`, `insert_or_assign` (was two searches, now one), `find_if(__2)`, `value_if` all use it; new `get/get_mut`. `begin/cbegin/end/cend` forward to `begin__2/end__2`.
- `merge` is one `match` on the source instead of a nine-method visitor lambda (same result per alternative). `visit`/`visit__2` stay (the shared and mutable visitor traits are used by variant_json, variant_benc, api_compat, tests).
- C-style API: helpers `list_mut`, `dict_mut`, `store`, `raw_ptr`, `find_container` replace the eleven-fold `if var.is_some() { var.as_mut().unwrap().get_if__3..() }` idiom and the six find/cast/get copies. `tr_variantDictGet<T>` is the new `Option` form; `tr_variantDictFindInt/Bool/Real/StrView` are one-line wrappers over it. `tr_variantGetRaw__2` and `tr_variantDictFindRaw__2` (byte-identical copies) forward to the originals. Pointer-returning `Add*`/`Child` forms are one-liners over `Option` helpers.
- Not removed (no feature removed): dead functions listed in the review (`tr_variantGetBool`, `GetReal`, `DictFindBool/Real`, `ListReserve`, `DictReserve`, `ListAddStrView`, `ListAddRaw`) stay as one-liners; the golden test uses several of them.
- Not done: sentinel/out-param forms were turned into `Option` only inside variant.rs. The free callers (utils/edit.rs, utils/show.rs, tr_dht.rs) already wrap or call the old forms and were left unchanged (no churn), the old forms stay as wrappers. Not touched: tr_variant_serde, variant_json, variant_benc, `tr_variant__Type` constants (`serializer.rs`/tests compare them), visitor traits.

## Files
- `crates/libtransmission/src/variant.rs`: the rewrite.
- `crates/libtransmission/src/tests/variant_test.rs`: 4 golden tests appended; two `get_if__3::<{VectorIndex}>()` calls adapted to `get_if::<tr_variant__Vector>()` (same assertions).
- No ripples outside the RW05 line.

## Tests
Added (pass on base and after): `rw05_golden_accessors_per_type`, `rw05_golden_map_find_visit_merge`, `rw05_golden_serialized_bytes` (benc, pretty JSON, compact JSON bytes of a representative tree, plus round trip), `rw05_golden_c_style_api`.
Before (`ci-logs/ut-B48-RW05-before.log`): filters variant_test json_test benc_test serializer_tests settings_test rw05_golden: 129 passed, 0 failed. After (`ci-logs/ut-B48-RW05-after.log`): 129 passed, 0 failed, identical test names.
Also run after: `cargo test --doc variant` (2 compile_fail doctests, VARIANT-B1/B2, pass); `--lib` filters rpc_test resume quark_test peer_msgs api_compat torrent_magnet makemeta tr_dht: 103 passed, 2 ignored (pre-existing). `cargo check --workspace --all-targets`, `clippy -D warnings`, `fmt --check`, line-check (variant.rs, variant_test.rs), devcheck: all clean.

## Behaviour changes needing DEV rows
None. The `u64 -> i64` saturation (variant.008) and all other deviations keep their anchors. The `[deviation: variant.005]` anchor count fell from 14 to 8 comments because the duplicated `std_get_if__2`/`AltAt` and per-impl copies are gone; the anchor still exists on `get_if__2`, `value_if`, `find__2`, `find_if__2` and the ValueIf impls.

## unsafe (grep -c unsafe)
variant.rs 1 -> 1 (the `From<*const c_char>` impl, with its `// SAFETY:` comment, moved from the old impl). variant_test.rs 0 -> 0.

## DEFERRED (old API kept as compat so held files compile byte-unchanged)
- `impl tr_variant__Val for <enum>` (compat trait over `Into<Val>`): resume.rs:533, 646, 665; rpcimpl.rs:1157, 1483, 1488, 4903; serializer.rs:1958 (RW06); api_compat.rs:1474, 1940 (free, left).
- `From<*const c_char>`/`*mut c_char` (raw C-string assignment): rpcimpl.rs:1192-1212 and more (`try_emplace(.., ptr as *const c_char)`), tests/rpc_test.rs.
- `get_if__2` / `get_if` / `find__2` / `find_if` / `value_if` callers: session.rs, resume.rs, rpcimpl.rs, peer_mgr.rs, announce_list.rs, daemon.rs, tests/rpc_test.rs, tests/quark_test.rs (unchanged signatures).
- Out-param `tr_variantDictFind*` / `tr_variantGetRaw` callers: peer_msgs.rs:2491-2845 (and 3000s), transmission.rs:276 (comment), tr_dht.rs, utils/edit.rs, utils/show.rs. Their `Option` form is `tr_variantDictGet<T>` / `Map::get`.
- Map `begin/end/cbegin/cend` callers (forwarders): resume.rs, rpcimpl.rs, tests/rpc_test.rs.

## Review follow-up (RW05b)
- `tr_variantDictGet<T>` now takes a shared `&'s tr_variant` (via `as_map` and `Map::get`) and returns a view tied to `'s`; the out-param `tr_variantDictFind{Int,Bool,Real,...}` forwarders call it through `var.and_then(..)`. No other caller exists, so no `&mut` wrapper was kept.
- Type parameters named `Val` in `get_if`, `get_if__2`, `value_if`, `value_if__2` and the blanket `ValueIf` impl are now `T` (they shadowed the enum `Val`). `type V = Val;` is gone; the enum is spelled `Val::` throughout.
- The bool and f64 `ValueIf` impls bind the bytes in the `Str`/`StaticStr` arms instead of re-matching through `value_if__2::<&[u8]>()`.
- Evidence: `ci-logs/ut-B48-RW05b-after.log`: 135 passed (same as RW06-after), doc, check, clippy, fmt clean; line-check OK; unsafe 1 -> 1. Behaviour unchanged, no DEV rows.
