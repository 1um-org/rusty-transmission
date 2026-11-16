# crates/libtransmission/src/file_piece_map.rs
lines: 721 | unsafe: 5

## BUG?
- crates/libtransmission/src/file_piece_map.rs:174 — `tr_file_priorities::new` is a safe `pub fn` storing a raw `*const tr_file_piece_map` that is dereferenced later at 207 with no lifetime tie, so safe code can cause UB with a dangling pointer.
- crates/libtransmission/src/file_piece_map.rs:671 — `tr_files_wanted::new` is a safe `pub fn` that dereferences the raw `fpm` at 673 without any validity guarantee in the signature.
- crates/libtransmission/src/file_piece_map.rs:526 — `self.file_bytes_[it]` panics when `offset` is at or past the total size or the map has no files; upstream dereferences `end()` here (UB-file_piece_map-001), so the panic replaces UB with an unchecked index.
- crates/libtransmission/src/file_piece_map.rs:573 — `tr_file_priorities::set__2` is a safe `pub fn` taking `*const tr_file_index_t`, so a safe caller passing a null or short buffer with `n > 0` causes UB in the slice built at 578.
- crates/libtransmission/src/file_piece_map.rs:691 — same soundness hole as 573 for `tr_files_wanted::set__2`, with the slice built at 693.
- crates/libtransmission/src/file_piece_map.rs:388 — `offset.wrapping_add(file_size)` (also 362) silently wraps on u64 overflow with no detection; the C++ unsigned arithmetic wraps the same way, so this is not a divergence but a lost check.
- crates/libtransmission/src/file_piece_map.rs:508 — `equal_begin.wrapping_sub(begin) as tr_file_index_t` narrows a usize to the index type without a range check, and `begin` is always 0 (see 503).
- crates/libtransmission/src/file_piece_map.rs:523 — `((it as isize) - (begin as isize)) as tr_file_index_t` narrows silently, with the same no-op `begin` as 519.

## UNSAFE
- crates/libtransmission/src/file_piece_map.rs:207,252 — removable-with-refactor (store `&'a tr_file_piece_map`, or pass the map as a method argument, instead of a raw back-pointer) — the block only turns the stored raw pointer into a reference; torrent.rs:437-438 stores a self-referential pointer, so the refactor also touches the torrent side.
- crates/libtransmission/src/file_piece_map.rs:578,693 — removable-with-refactor (take `&[tr_file_index_t]` instead of `*const` in `set__2`; callers in torrent.rs at 2459 and 6629 would change) — the block only builds a slice from the caller's raw range.
- crates/libtransmission/src/file_piece_map.rs:673 — removable-with-refactor (pass `&tr_file_piece_map` into `new` instead of a raw pointer; torrent.rs:402-403 and 437-438 pass pointers) — dereferences the back-pointer only to read `file_count()`.

## RUSTIFY
- crates/libtransmission/src/file_piece_map.rs:200,245 — raw `*const tr_file_piece_map` back-pointer fields are a C++ pointer idiom; a borrow or an explicit argument would remove the three unsafe blocks.
- crates/libtransmission/src/file_piece_map.rs:296 — constructors build `Self { ... }`, then call `this.reset(...)`, then return `this`; a direct struct literal or a helper returning the vectors is simpler (same pattern at 175-177, 307-311, 673-677).
- crates/libtransmission/src/file_piece_map.rs:320,325 — `resize(n, Default::default())` followed by `shrink_to_fit()` and index assignment at 383-386 is C++ `std::vector` scaffolding; a single `collect()` builds the spans directly.
- crates/libtransmission/src/file_piece_map.rs:339,408,589,696 — manual `while` loops with `i = i.wrapping_add(1)`; `for (i, &size) in ....iter().enumerate()` or iterator forms express the same loops.
- crates/libtransmission/src/file_piece_map.rs:405 — `vec![0; n]` then a loop filling it from `tm.file_size(i)`; `(0..n).map(...).collect()` is the idiom.
- crates/libtransmission/src/file_piece_map.rs:430 — `compare` returns an `i32` sentinel (-1/0/1); `std::cmp::Ordering` is the idiomatic form.
- crates/libtransmission/src/file_piece_map.rs:331,394 — BTreeSet is collected into a Vec at 394 only to get a sorted unique vector; a Vec with `sort` and `dedup` is simpler (the comment at 333 already notes the gap).
- crates/libtransmission/src/file_piece_map.rs:158,197,242 — `#[repr(C)]` on structs holding `Vec` and `tr_bitfield` gives no C-compatible layout, and nothing in this file needs one.
- crates/libtransmission/src/file_piece_map.rs:642-655 — hand-rolled max loop plus `is_some()`/`unwrap()`; `self.priorities_[begin..end].iter().copied().max()` yields the same value, and only the value is used, so the first-vs-last max choice does not matter.

## DRY / YAGNI / KISS
- crates/libtransmission/src/file_piece_map.rs:2 — `c_char` and `c_void` are imported and not used anywhere in this file.
- crates/libtransmission/src/file_piece_map.rs:34 — `use crate::tr_macros::*;` brings in nothing this file uses (`TR_CONSTEXPR20` has no Rust counterpart in the body).
- crates/libtransmission/src/file_piece_map.rs:290 — `use crate::tr_assert::*;` is unused; no assert macro appears in the file.
- crates/libtransmission/src/file_piece_map.rs:279 — `use crate::transmission::*;` and `use crate::bitfield::*;` (282) repeat the imports at 29 and 32 after the two C++ sections were merged.
- crates/libtransmission/src/file_piece_map.rs:60 — `index_span_t::new()` duplicates `Default::default()` (64-68).
- crates/libtransmission/src/file_piece_map.rs:98 — each `tr_file_piece_map` method sits in its own `impl` block (98, 113, 122, 133, and so on); one block would do.
- crates/libtransmission/src/file_piece_map.rs:250 — the `fpm()` accessor is copied from `tr_file_priorities` (205-208).
- crates/libtransmission/src/file_piece_map.rs:126 — `byte_span_for_file` copies fields into a new `tr_byte_span_t` instead of returning the existing span type.
- crates/libtransmission/src/file_piece_map.rs:503 — `let begin: usize = 0` and `wrapping_sub(begin)` are no-ops carried over from C++ `std::begin`; the same no-op appears at 519, 523 and 636-639.
- crates/libtransmission/src/file_piece_map.rs:401 — private `reset(tm)` has one caller (`new`, 298) and `reset__2` has only the callers `new__2` and `reset`; both could be folded into the constructors.
- crates/libtransmission/src/file_piece_map.rs:306 — TEST-ONLY: `tr_file_piece_map::new__2` has no production caller (its only caller is crates/libtransmission/src/tests/file_piece_map_test.rs:140); production uses `new(tm)` at torrent.rs:353, 394 and 436.
- crates/libtransmission/src/file_piece_map.rs:479 — `CompareToSpan<T>` (PhantomData plus four comparator methods at 427-477) only exists to feed two `partition_point` calls; closures would replace it, and `compare`/`compare__2` are intermediates.
- crates/libtransmission/src/file_piece_map.rs:500 — the `const Compare` binding is used only at 505-506; inline closures remove it.

## COMPLEXITY
- crates/libtransmission/src/file_piece_map.rs:317 `reset__2` — about 5 decision points (for-loop, `min` at 351, if/else at 360-382), nesting depth 3.
- crates/libtransmission/src/file_piece_map.rs:619 `piece_priority` — about 6 decision points (edge check, `end_file <= len`, scan loop with compare, `is_some`, `begin < end`), nesting depth 3.
- crates/libtransmission/src/file_piece_map.rs:537 `tr_file_priorities::set` — about 4 decision points (range check, empty check, NORMAL early return, exchange), nesting depth 2.

## REWRITE?
no — the logic matches the upstream C++ line for line apart from the raw back-pointers; the cleanup is local, and removing the pointers needs changes in torrent.rs outside this file.
