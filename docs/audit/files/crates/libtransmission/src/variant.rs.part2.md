# crates/libtransmission/src/variant.rs lines 1264-2524
lines: 1261 | unsafe: 11

## BUG?
- crates/libtransmission/src/variant.rs:1723 — `value_if` for `&'a [u8]` leaves `'a` unconstrained by `this`, so the raw-pointer cast lets the returned slice outlive the borrow of the variant.
- crates/libtransmission/src/variant.rs:1731 — the StringView arm returns a slice through a stored `*const [u8]` with an unbounded lifetime, so callers can hold it past the source buffer (inherent to unmanaged views, but nothing in the signature says so).
- crates/libtransmission/src/variant.rs:1845,2159,2188 — `wrapping_add` on size sums hides overflow before `reserve`; C++ `size_t` wraps the same way, but Rust then reserves a small wrapped value instead of failing on an absurd `n_reserve`.
- crates/libtransmission/src/variant.rs:2345 — a null `value` with `n_bytes == 0` goes into `slice_from_raw_parts`, which is UB if it wraps `from_raw_parts` (the definition was not located, so this is unverified); C++ `std::string{nullptr, 0}` has no such contract.

## UNSAFE
- crates/libtransmission/src/variant.rs:1723 — removable-with-refactor (give the trait method a lifetime tied to `&self`, e.g. `fn value_if<'s>(this: &'s tr_variant) -> Option<&'s [u8]>`, which borrows `s` without the raw-pointer cast) — the cast exists only to satisfy the free `'a`.
- crates/libtransmission/src/variant.rs:1731 — removable-with-refactor (store unmanaged views as a lifetime-parameterised `&'a [u8]`, or keep the raw view and document it as the upstream unmanaged-view contract) — dereferences a stored raw pointer.
- crates/libtransmission/src/variant.rs:2028,2039,2050,2061,2116,2127 — removable-with-refactor (have `tr_variantDictFind` return `Option<&tr_variant>` / `Option<&mut tr_variant>` instead of a null raw pointer, so the `as *const` plus `child.as_ref()` round trip disappears) — the pointer is always derived from the live `&mut` in `var`.
- crates/libtransmission/src/variant.rs:2073,2095 — removable-with-refactor (same change as above: `if let Some(res)` on the returned Option replaces `!res.is_null()` plus the raw deref) — null check and raw deref exist only because of the raw-pointer return.
- crates/libtransmission/src/variant.rs:2345 — FFI-required — `tr_variantDictAddRaw` takes a C `void const*` plus length, and the slice is needed to build the owned bytes.

## RUSTIFY
- crates/libtransmission/src/variant.rs:1818,1819,1823 — hand-written index `while` loop in the Vector merge; replace with `for (d, s) in dest.iter_mut().zip(value.iter()) { d.merge(s); }` (lengths are equal after `resize_with`).
- crates/libtransmission/src/variant.rs:1481,1485,1487 — `if val.is_some()` followed by `val.unwrap()`; use `if let Some(v) = var.value_if__2::<T>()` and bind once.
- crates/libtransmission/src/variant.rs:1929,2407-2408 — `is_some() && as_ref().unwrap()` plus a later `unwrap()`; use `if let Some(v) = vec.filter(|v| pos < v.len())` (and the same for the map at 2407, which also uses an index-as-iterator at 2412).
- crates/libtransmission/src/variant.rs:1351,1354,1569 — `tr_variant_serde__Type(u8)` and `tr_variant__Type(this.index() as u8)` are integer-as-enum; use a `#[repr(u8)] enum`, and note the `as u8` at 1569 silently truncates `index()`.
- crates/libtransmission/src/variant.rs:1506,1531,1872,1899,2197,2286 — `*mut tr_variant` returns with `null_mut()` as the not-found sentinel; return `Option<&mut tr_variant>`.
- crates/libtransmission/src/variant.rs:1945,1953,1961,1984,2007,2015,2067,2089,2111,2122,2396 — bool-plus-out-param getters (`setme`, `setme_raw`/`setme_len`, `key`/`setme_value`); return `Option<T>` or `Option<(tr_quark, &mut tr_variant)>`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/variant.rs:1515,1540,1876,1903,1928,2156,2185,2206,2295,2379,2406 — the same `if var.is_some() { var.as_mut().unwrap().get_if::<...>() } else { None }` idiom is repeated eleven times; `var.and_then(|v| v.get_if...())` or one helper removes all of them.
- crates/libtransmission/src/variant.rs:2021-2063 and 2109-2129 — `tr_variantDictFindInt/Bool/Real/StrView/Raw/Raw__2` are six copies of "find, cast, get"; one generic helper over the getter replaces them.
- crates/libtransmission/src/variant.rs:1959-1980 and 1982-2003 — `tr_variantGetRaw` and `tr_variantGetRaw__2` have identical bodies, since both take `*const u8` in Rust; keep one.
- crates/libtransmission/src/variant.rs:2109-2118 and 2120-2129 — `tr_variantDictFindRaw` and `tr_variantDictFindRaw__2` have identical bodies; keep one.
- crates/libtransmission/src/variant.rs:2065-2085 and 2087-2107 — `tr_variantDictFindList` and `tr_variantDictFindDict` differ only in the alternative checked; one generic `dict_find_holding::<A>` covers both.
- crates/libtransmission/src/variant.rs:2432-2434 — the `TR_ASSERT!(ptr != 0)` checks on `&mut`/`&` parameters are vacuous because references cannot be null; drop them.
- crates/libtransmission/src/variant.rs:1984,2015,2045,2147,2176,2254,2262 — unused: no caller anywhere in the repo, tests included (not TEST-ONLY); `tr_variantGetReal` is reached only through the unused `tr_variantDictFindReal`. Confirm they are not exported for C callers outside `crates/` before deleting.

## COMPLEXITY
- none

## REWRITE?
no — this chunk is a mechanical C-shaped API over the variant enum; the gains (Option returns, no raw-pointer round trips, deduplicated getters) come from incremental cleanup, not a rewrite.
