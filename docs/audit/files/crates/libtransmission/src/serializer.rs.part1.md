# crates/libtransmission/src/serializer.rs [lines 1-954]
lines: 954 | unsafe: 3

## BUG?
- crates/libtransmission/src/serializer.rs:582 — `impl<MemberPtr, Key, T> Field__Item<T>` leaves `T` unconstrained, so `Field::load`/`save` (549, 566) can cast any `&mut T`/`&T` to `*mut MemberPtr::Owner`, which is UB when `T` is not the owner type (the upstream `static_assert` has no Rust equivalent).
- crates/libtransmission/src/serializer.rs:401-406 — the `unsafe` `get_or_insert_with` returns an unbounded `&'static mut` into a global map on every call, so two live calls for the same `T` alias; the SAFETY note at 400 only asserts single-thread init.
- crates/libtransmission/src/serializer.rs:450 — `Converters__Dispatch for [T; N]` (and `ArrayRange` at 195) require `[T; N]: Default`, which holds only for N <= 32, while C++ `std::array` accepts any N; arrays over 32 elements fail to compile.

## UNSAFE
- crates/libtransmission/src/serializer.rs:549,566 — removable-with-refactor (give `Field` a typed accessor or take the owner through a generic bound instead of casting `Derived` to `Owner`) — pointer cast from `Derived` to `Owner` to reach the member; the upstream `static_assert(std::is_base_of_v<Owner, Derived>)` that justified it is dropped.
- crates/libtransmission/src/serializer.rs:401 — removable-with-refactor (replace the process-global `Converters__converter_storage_map` with per-type `OnceLock`/`thread_local!` or an explicitly passed registry) — unsafe access to a global mutable converter registry, justified only by a single-thread-init comment.

## RUSTIFY
- crates/libtransmission/src/serializer.rs:892-901 — manual `while` index loop with `i.wrapping_add(1)` can be `for (i, elem) in vec.iter().enumerate()`.
- crates/libtransmission/src/serializer.rs:725-736, 788-799, 849-860 — manual `for` + `ret.push(...)` loops building a `tr_variant__Vector` can be `src.elems().map(Converters::serialize).collect()`.
- crates/libtransmission/src/serializer.rs:318, 538, 745, 808, 869, 925 — out-param `&mut T` plus `bool` return where `Result`/`Option` would carry the value and the failure.
- crates/libtransmission/src/serializer.rs:131-135 — `Range::elems` returns `Box<dyn Iterator>`, heap-allocating on every call; an associated iterator type would avoid it.
- crates/libtransmission/src/serializer.rs:398-406 — global `TypeMap<Box<dyn Any>>` with `downcast_mut` to recover typed storage; a per-type static or trait associated item would be typed directly.
- crates/libtransmission/src/serializer.rs:930 — `src.index() == (tr_variant::NullIndex.0 as usize)` compares an integer-as-enum sentinel; a match on the variant is idiomatic.

## DRY / YAGNI / KISS
- crates/libtransmission/src/serializer.rs:725-739,788-802,849-863 — `from_push_back_range`, `from_insert_range` and `from_array` have identical bodies; one generic helper covers all three.
- crates/libtransmission/src/serializer.rs:745-783,808-844,869-908 — the three `to_*` container deserializers repeat the same Vector check, temp construction and element loop, differing only in push/insert/index.
- crates/libtransmission/src/serializer.rs:600-665 — 64 hand-expanded `FieldsTuple__impl!` invocations; a single recursive macro would remove most of these lines.
- crates/libtransmission/src/serializer.rs:577 — stale comment says tuples go "up to 16 fields" while the impls at 600-665 run to 64 (deviation tag at 617).
- crates/libtransmission/src/serializer.rs:233-246 — `reserve_if_possible` and its `__2` fallback duplicate `Reservable::reserve`; the `reserve_if_possible__2` overload at 244 has no caller in `crates/`.
- crates/libtransmission/src/serializer.rs:100-102,114-116,127-129 — `is_insert_range_v`, `is_std_array_v` and `is_optional_v` `value()` impls have no caller anywhere in `crates/`; dead.
- crates/libtransmission/src/serializer.rs:77-82 — `is_push_back_range_v` impls for `VecDeque` and `LinkedList` are never queried; only `Vec`'s `serialize_chain` calls the trait (426, 432).
- crates/libtransmission/src/serializer.rs:146-197 — `size`/`elems` bodies repeat verbatim across the `Range` impls for Vec, VecDeque, LinkedList, BTreeSet and arrays; a blanket impl over one container trait would merge them.
- crates/libtransmission/src/serializer.rs:46-48,718-720 — `detail` and `detail__2` glob-re-export each other (`pub use super::detail__2::*` against `use super::detail::*`), a circular import kept only to mirror the C++ namespace split.

## COMPLEXITY
- none

## REWRITE?
yes — the Field and Converters glue emulates C++ template dispatch with pointer casts, a global `TypeMap` registry and out-param `to_*` functions; a serde-style per-type trait design would remove the unsound casts and most of this glue, at a large scope.
