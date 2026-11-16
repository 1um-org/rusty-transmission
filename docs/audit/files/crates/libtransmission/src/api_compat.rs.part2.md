# crates/libtransmission/src/api_compat.rs lines 988-1993
lines: 1006 | unsafe: 8

## BUG?
- crates/libtransmission/src/api_compat.rs:1464 — `*encryption as u8` truncates the i64 value (e.g. 256 wraps to 0) instead of rejecting out-of-range input, since `tr_encryption_mode` is a `u8` newtype (transmission.rs:150).
- crates/libtransmission/src/api_compat.rs:1102 — the `else` arm (`TR_KEY_total_size_camel_APICOMPAT`) is unreachable because `is_free_space_response` is already true at L1096, so Tr4 clients always get `total_size`; this matches the upstream-tagged UB-api_compat-001, so it is inherited rather than introduced.

## UNSAFE
- crates/libtransmission/src/api_compat.rs:1312 — removable-with-refactor (hold the unmanaged-string alternative as an owned or lifetime-carrying view instead of the raw `*const [u8]` built at variant.rs:545) — the only deref is this `as_sv` impl, so the raw pointer exists only for the unmanaged-string representation.
- crates/libtransmission/src/api_compat.rs:1362,1364,1376,1384 — removable-trivially — `val__p` is a raw copy of the `&mut` `val` already in scope; `val.size()`, `val.entry_at(i)`, `val.replace_key()` and `val.entry_at_mut(i)` are safe calls with no conflicting borrow live (replace_key only renames in place, variant.rs:267-289).
- crates/libtransmission/src/api_compat.rs:1956,1965,1968 — removable-trivially — the raw `top` (L1953) only keeps `var` borrowed across `convert_keys()`; `top` is dead after `makeState()`, so re-fetching `var.get_if::<tr_variant__Map>()` after L1960 is safe.

## RUSTIFY
- crates/libtransmission/src/api_compat.rs:1116 — four hand-written linear search loops over RpcKeys/SessionKeys (L1116, 1128, 1144, 1160) with early return should be `iter().find()` mapping to the selected column.
- crates/libtransmission/src/api_compat.rs:1212 — linear `for` with early `return` over the sort-mode table should be `iter().find(...).map(...)`; same pattern at L1250 for filter-mode.
- crates/libtransmission/src/api_compat.rs:1558 — `position().unwrap_or(len)` followed by a length re-compare and the `wanted_idx = wanted_iter` rebinding at L1562 should be a plain `if let Some(wanted_idx)`.
- crates/libtransmission/src/api_compat.rs:1566 — manual `while it != len` index loop with `it += 1` over `torrents` (L1566-1581) should be `for row in torrents.iter_mut().skip(1)`.
- crates/libtransmission/src/api_compat.rs:1545 — seven-level nested `if let` / `if` pyramid should use `let ... else { return }` guard clauses.
- crates/libtransmission/src/api_compat.rs:1393 — visitor scaffolding (`convert_keys__lambda`, `convert_keys__Str`, `operator_call__2`..`__9` at L1396-1412) should be a plain `match` over the tr_variant enum.
- crates/libtransmission/src/api_compat.rs:1589 — `index() == tr_variant::MapIndex.0 as usize` integer comparison of the variant index should be `matches!(first, tr_variant::Map(..))`.
- crates/libtransmission/src/api_compat.rs:1978 — the `TR_SAVE_VERSION_FORMAT` read is cached in a global `LazyLock`; passing `Style` in from `convert_outgoing_data`'s caller would remove the global state.

## DRY / YAGNI / KISS
- crates/libtransmission/src/api_compat.rs:1116 — the four lookup loops (L1116, 1128, 1144, 1160) differ only by table and output column; one helper covers all four.
- crates/libtransmission/src/api_compat.rs:1183 — the sort-mode block (L1183-1223) and filter-mode block (L1225-1261) are the same pair-table lookup and should share one helper.
- crates/libtransmission/src/api_compat.rs:1733 — the `find(TR_KEY_encryption)` plus `convert_encryption` fix-up is repeated four times (L1733-1740, 1820-1827, 1903-1910, 1924-1931).
- crates/libtransmission/src/api_compat.rs:1102 — dead ternary arm: the `else` value can never be selected (see BUG? above), so the expression reduces to `TR_KEY_total_size`.
- crates/libtransmission/src/api_compat.rs:1318 — `convert_keys__lambda` wraps a single `&mut State` only to host visitor methods, which is needless indirection.

## COMPLEXITY
- crates/libtransmission/src/api_compat.rs:988 `makeState` — about 11 branches, nesting depth 3.
- crates/libtransmission/src/api_compat.rs:1059 `convert_key` — about 18 branches (four lookup loops), nesting depth 4.
- crates/libtransmission/src/api_compat.rs:1182 `convert_string` — about 14 branches, nesting depth 4.
- crates/libtransmission/src/api_compat.rs:1537 `convert_files_wanted_response` — about 14 branches, nesting depth 7 (L1540 to L1573).
- crates/libtransmission/src/api_compat.rs:1666 `convert_jsonrpc` — about 25 branches, nesting depth 4.

## REWRITE?
no — the port is a faithful, line-by-line transcription of upstream conversion logic; the cleanups (visitor scaffolding, raw-pointer aliasing, duplicated lookup loops, nested guards) can be applied in place.
