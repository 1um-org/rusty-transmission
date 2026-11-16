# crates/libtransmission/src/tr_strbuf.rs
lines: 746 | unsafe: 3

## BUG?
- crates/libtransmission/src/tr_strbuf.rs:286,296,561 — `data__2`, `c_str` and `operator_auto` return `as_ptr()`, which is dangling with no NUL slot after a move (`new_move` :98 and `operator_move_assign` :115 leave capacity 0), so the NUL guarantee from `ensure_sz` (:640) is lost and reading the pointer is UB; `at`/`operator_index` guard this case, these do not.
- crates/libtransmission/src/tr_strbuf.rs:191-196,224-229 — `at(pos)` and `operator_index(pos)` at `pos == size()` return `&mut` into spare capacity; a write there does not change `size()` and is overwritten by the next `ensure_sz` NUL reset, so it is silently lost.
- crates/libtransmission/src/tr_strbuf.rs:622-630 — `grow_to`'s `reserve` branch can raise capacity above N for a total at or below N (amortized doubling), after which the inline-emulation test at :623 never fires for that buffer; values are unaffected but `data()` pointer stability differs from fmt's inline-then-heap behavior.
- crates/libtransmission/src/tr_strbuf.rs:691-698 — the variadic-emulation tuple impls stop at 8 arguments, while the C++ variadic ctor, `append` and `assign` (C++ lines 125, 478, 505) accept any count; a 9-argument call fails to compile.

## UNSAFE
- crates/libtransmission/src/tr_strbuf.rs:357,393,470 — removable-with-refactor (take `&CStr` or `&[u8]` in `ends_with__3`, `starts_with__3` and `append__3` instead of `*const u8`) — each is a safe `pub fn` that reads a caller-supplied raw pointer through `cstr_to_sv`, with only a comment (:356, :392, :469) as the contract, so safe callers can cause an over-read.

## RUSTIFY
- crates/libtransmission/src/tr_strbuf.rs:140-178 — `begin`/`end`/`begin__2`/`end__2` return `usize` indices (0 or len) rather than iterators, so C++-style range iteration has no equivalent, and the `&mut self` and `&self` pairs duplicate each other.
- crates/libtransmission/src/tr_strbuf.rs:218,237,315,493,547,559 — C++ operator names exposed as methods (`operator_index`, `operator_eq`, `operator_add_assign`, `operator_string_view`, `operator_auto`); `Index`/`IndexMut`, `PartialEq`, `AddAssign`, `AsRef<[u8]>`/`Deref` are the idiomatic forms.
- crates/libtransmission/src/tr_strbuf.rs:272-296,559-561 — raw-pointer accessors (`data`, `data__2`, `c_str`, `operator_auto`) are used by C-facing callers (net.rs:2584, daemon.rs:593); Rust code should pass slices or `&CStr` and convert to `*const c_char` only at the FFI call.
- crates/libtransmission/src/tr_strbuf.rs:49,96,112,128,481,508 — C++ constructor and assignment shapes are emulated as `new__2`, `new_move`, `operator_move_assign`, `append__4`, `assign`; idiomatic forms are `Default`, `From<&[u8]>`, plain `Vec` moves and `Extend`/`Write`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tr_strbuf.rs:185-199 and 218-232 — `at` and `operator_index` (mutable) have identical bodies; :201-213 and :234-246 (`at__2`, `operator_index__2`) likewise.
- crates/libtransmission/src/tr_strbuf.rs:66 — `std::ptr::eq(&this, other)` compares a freshly constructed local with `other`, so it is always false; the guard in `Clone` (:60-73) is dead, and only the `clone_from` guard at :80 does work.
- crates/libtransmission/src/tr_strbuf.rs:48 — the `Char` generic is YAGNI: every live use in crates/ is `tr_strbuf<u8, N>` (the `char` uses are in comments), and the many `impl<Char: ...>` blocks exist only for it.
- crates/libtransmission/src/tr_strbuf.rs:139-646 — each method sits in its own `impl<Char: Copy + Default + PartialEq, const N: usize>` block (about 40 blocks); one block per distinct bound would do.
- crates/libtransmission/src/tr_strbuf.rs:577 — `popdir` copies the parent with `to_vec()` on every change, only to get past the borrow for `resize`/`assign`; the in-place arm needs just the length.
- crates/libtransmission/src/tr_strbuf.rs:346,637 — `wrapping_sub` (:346) and `wrapping_add` (:637) are unnecessary: the `len >= x_len` guard already prevents underflow, and `n` is a length.
- crates/libtransmission/src/tr_strbuf.rs:645-646 — `#[repr(C)]` on a struct holding a `Vec` with no FFI consumer.
- crates/libtransmission/src/tr_strbuf.rs:666-677 — four `tr_strbuf__Arg` impls (`[u8]`, `Vec<u8>`, `[u8; K]`, `tr_strbuf<u8, M>`) all forward to `append__2` and could likely be one generic `AsRef<[u8]>` impl.

## COMPLEXITY
- none (largest: `popdir` at :569, about 4 branches nested 3 deep; `grow_to` at :622, 3 branches)

## REWRITE?
yes — most of the 746 lines emulate fmt's inline buffer and C++ overload layers (variadic `Args`/`Arg` traits, per-method impl blocks, raw-pointer accessors); a `Vec<u8>` newtype with `From`, `AsRef<[u8]>`, `Display` and `fmt::Write` would cover the live callers, as daemon.rs:658 already does for one of them.
