# UNS12 fixer note (B41)

Not a wholesale rewrite: all `//|` mirror lines kept (line-check OK on variant.rs, variant_benc.rs, variant_json.rs, interned_string.rs, tests/variant_test.rs, tests/json_test.rs).

## Changes
- variant.rs: `tr_variantDictFind -> Option<&mut tr_variant>`; DictFind{Int,Bool,Real,StrView,Raw,Raw__2,List,Dict} via `Option`/`filter` (no `as_ref`/deref unsafe). New `tr_variant_builder` (owned-stack builder: leaf/push/pop/set_key/finish), shared by benc and JSON. New safe `tr_variant__Val` for `Option<&CStr>` and `&CStr`. New `tr_variant_serde::end_offset(&[u8])` (address arithmetic, replaces `offset_from` in tests).
- variant_benc.rs: MyHandler owns a builder; `node_mut`/`get_node` gone (unsafe 1 -> 0).
- variant_json.rs: handler owns a builder; `top_mut`/`leaf_mut`/`get_leaf` funnels gone; `JsonWriter<'w, W>` holds `&'w mut W`, recursive visitor, `with_writer` gone (unsafe 3 -> 0). `Preallocation(v as u8)` and serializer.rs:1442 had no unsafe left after B31 (serializer.rs/benc.rs count 0).
- interned_string.rs: `new__4`, `operator_assign__3`, `operator_eq__3` take `Option<&CStr>`; new `operator_ne__4(Option<&CStr>)`; `operator_ne__3(*const c_char)` stays as the thin wrapper (1 unsafe).
- tests: variant_test.rs offsets via slicing (`x[n..].as_ptr()`), `end_offset`, `tr_rand_buffer_slice`; json_test.rs `parse(&[])` (same empty slice the shim returned for null,0), `tr_rand_buffer_slice`, `parse(&buf)`. `c"foo".as_ptr()` call shapes became `Some(c"foo")` / `None::<&CStr>`. Same assertions.
- Order note: a container now moves into its parent when it closes (not when it opens); insertion order per parent is unchanged (a child closes before its next sibling starts), duplicate keys still share one entry. Parse results identical; GP/GRPC to confirm.

## Behaviour changes
none (no DEV row).

## Unsafe per file (before -> after)
variant.rs 10 -> 1; variant_benc.rs 1 -> 0; variant_json.rs 3 -> 0; interned_string.rs 4 -> 1; tests/variant_test.rs 19 -> 0; tests/json_test.rs 2 -> 0; benc.rs, serializer.rs, tests/benc_test.rs, tests/serializer_tests.rs 0 -> 0. Total 39 -> 3 (36 removed).

## DEFERRED
- quark.rs: `Box::leak` item (track A).
- variant.rs `tr_variant__Val for *const c_char` / `*mut c_char` (1 unsafe) kept: callers rpcimpl.rs:1084, 1174, 1187, 1196, 1207, 1223, 1230, 1263, 1269, 1274, 1553, 2664, 2666 and tests/rpc_test.rs:229, 548, 550, 650, 652, 744, 746, 785, 849, 941, 952 pass `c"..".as_ptr()`; switch them to `Some(c"..")` then drop the impls.
- interned_string.rs `operator_ne__3(*const c_char)` kept for torrent.rs:5235 (tr_torrentSetDownloadDir); switch to `operator_ne__4`.

## Evidence
ci-logs/ut-B41-UNS12-after.log: 120 passed (filters variant json benc serializer interned quark api_compat). cargo check --workspace --all-targets, clippy -D warnings, fmt --check: clean.
