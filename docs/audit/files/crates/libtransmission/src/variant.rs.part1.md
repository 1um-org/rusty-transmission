# crates/libtransmission/src/variant.rs lines 1-1263
lines: 1263 | unsafe: 4

## BUG?
- crates/libtransmission/src/variant.rs:545 — `unmanaged_string` is a safe fn that stores the caller's `&[u8]` as a `*const [u8]` in `V::Alt6`, erasing its lifetime, so the view dangles once the source is dropped and is later dereferenced at line 1030.
- crates/libtransmission/src/variant.rs:520 — `make_raw` passes an unchecked `*const c_void` to `slice_from_raw_parts`, so a null `value` with `n_bytes == 0` violates the non-null precondition of `from_raw_parts`.
- crates/libtransmission/src/variant.rs:622,623 — `u64` and `usize` are cast `as i64`, silently wrapping values above `i64::MAX` to negative; C++ `static_cast<int64_t>` does the same, but nothing here checks it.
- crates/libtransmission/src/variant.rs:1008 — mutable `visit` hands the visitor `&mut *const [u8]`, so safe visitor code can overwrite the raw view that line 1030 then dereferences unsafely.

## UNSAFE
- crates/libtransmission/src/variant.rs:520 — removable-with-refactor (take `&[u8]` in `make_raw`, as `make_raw__2` already does) — the `*const c_void` signature is the only reason this block exists.
- crates/libtransmission/src/variant.rs:589,596 — removable-with-refactor (drop the `*const c_char` / `*mut c_char` `tr_variant__Val` impls if no caller passes C strings) — `cstr_to_sv` exists only to mirror the C++ `char const*` overload.
- crates/libtransmission/src/variant.rs:1030 — removable-with-refactor (give `tr_variant` a lifetime parameter, or copy unmanaged views into `Cow<'a, [u8]>`) — the deref is sound only if the caller keeps the source alive, which the type does not enforce.

## RUSTIFY
- crates/libtransmission/src/variant.rs:175 — `find` returns a `usize` with `len()` as the not-found sentinel; return `Option<usize>` (same for `find__2` at 192).
- crates/libtransmission/src/variant.rs:115 — `begin` returns a constant `0` as an index-based iterator; use `iter()` or index loops over the `Vec` directly.
- crates/libtransmission/src/variant.rs:244 — `erase` returns `u32` 1/0 instead of `bool` or the removed entry.
- crates/libtransmission/src/variant.rs:533 — `make_raw__2` round-trips a `&[u8]` through `make_raw`'s raw pointer and unsafe block; call `new__2(value.as_ref())` directly.
- crates/libtransmission/src/variant.rs:504 — `make_vector` assigns an empty `Vec` then reserves through an `if let`; `Vec::with_capacity(n_reserve)` does this in one expression.
- crates/libtransmission/src/variant.rs:571 — per-type `tr_variant__Val` impls emulate C++ `if constexpr` overloads; an idiomatic `impl From<T> for tr_variant` per type replaces `operator_assign` and `new__2`.
- crates/libtransmission/src/variant.rs:1161 — `tr_variantListSize` returns `0` both for a null pointer and for a non-list value; return `Option<usize>` instead.
- crates/libtransmission/src/variant.rs:416 — hand-rolled `Vec<(tr_quark, tr_variant)>` map with linear search mirrors the C++ vector; an insertion-ordered map (e.g. `indexmap`) would keep order with O(1) lookup, after confirming order is observable.
- crates/libtransmission/src/variant.rs:974 — `tr_variant__VisitorMut` and `tr_variant__Visitor` emulate `std::visit` overload sets with nine methods each; a `match` with one closure per arm replaces them.

## DRY / YAGNI / KISS
- crates/libtransmission/src/variant.rs:115,125,135 — `begin`, `begin__2` and `cbegin` have identical bodies returning `0`; keep one.
- crates/libtransmission/src/variant.rs:145,155,165 — `end`, `end__2` and `cend` have identical bodies returning `len()`; keep one.
- crates/libtransmission/src/variant.rs:184,196 — `find` and `find__2` duplicate the same predicate search; a single `&self` version suffices.
- crates/libtransmission/src/variant.rs:368,381 — `find_if` and `find_if__2` duplicate each other with `&mut self` and `&self` receivers.
- crates/libtransmission/src/variant.rs:906,916 — `tr_variant::value_if(&mut self)` is a wrapper that adds nothing over `value_if__2(&self)`.
- crates/libtransmission/src/variant.rs:679,804 — the `tr_variant__Alt` trait (679-755) and `tr_variant__AltAt<N>` impls (804-872) each repeat the same nine-arm `std_get_if` match, with a second `__2` copy of each.
- crates/libtransmission/src/variant.rs:778,792 — `get_if__3` and `get_if__4` have no callers in any crate; dead code.
- crates/libtransmission/src/variant.rs:999,1020 — `visit` and `visit__2` repeat the same nine-arm dispatch.
- crates/libtransmission/src/variant.rs:347,348 — `insert_or_assign` calls `find`, then `try_emplace` calls `find` again on the insert path.
- crates/libtransmission/src/variant.rs:1070 — `index()` is used only by `has_value` at line 659, which can be `!matches!(self.val_, V::Alt0(_))`.
- crates/libtransmission/src/variant.rs:89 — each `tr_variant__Map` method sits in its own `impl` block (about 60 blocks in this chunk); merge them into one.

## COMPLEXITY
- crates/libtransmission/src/variant.rs:999 `visit` — 9-arm match, about 10 branches; flat dispatch, low risk.
- crates/libtransmission/src/variant.rs:1020 `visit__2` — 9-arm match, about 10 branches; flat dispatch, low risk.

## REWRITE?
yes — The chunk reproduces C++ template and overload machinery (trait-per-type dispatch, index-as-iterator, sentinel returns, raw-pointer string views); an enum with `From` impls and `Option` lookups would replace most of it.
