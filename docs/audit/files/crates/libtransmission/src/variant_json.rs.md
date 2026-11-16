# crates/libtransmission/src/variant_json.rs
lines: 881 | unsafe: 3

## BUG?
- crates/libtransmission/src/variant_json.rs:168 — `Uint64` casts `u64` to `i64` (`as i64`), so values of 2^63 and above become negative; upstream line 167 has the same implicit wrap, so it is inherited rather than new.
- crates/libtransmission/src/variant_json.rs:191 — `tr_variant::unmanaged_string(str)` keeps a borrowed view of `input` that is returned from `parse_json` (line 520), a dangling-view hazard if `copy` is ever false; the non-in-situ reader at line 505 should never produce that.
- crates/libtransmission/src/variant_json.rs:389-390 — `TR_ASSERT!(!self.cur_key_.is_empty())` makes an object key of `""` (for example `{"":1}`) panic in debug builds; upstream line 389 asserts the same, so it is inherited.
- crates/libtransmission/src/variant_json.rs:514 — `end_` stores a raw pointer into `input` that dangles once the caller drops the input; nothing in this file dereferences it, so the hazard sits with whoever reads `end_`.
- crates/libtransmission/src/variant_json.rs:676-763 — every `with_writer` closure discards the `bool` returned by the rapidjson writer call, so a failed write is silent; only the NaN case at line 708 can fail in practice.
- crates/libtransmission/src/variant_json.rs:708 — deliberate divergence (p6-fix UB-rpc-402): NaN and inf are written as `null` where upstream line 705 writes nothing and corrupts the output; confirm the fix is meant to stay.

## UNSAFE
- crates/libtransmission/src/variant_json.rs:422,428 — removable-with-refactor (replace the raw-pointer stack with an index path into the tree, or build each container and attach it on pop) — dereferences `*mut tr_variant` stack entries to reach the node under construction, valid only by the upstream "container not resized while child is on the stack" invariant.
- crates/libtransmission/src/variant_json.rs:773 — removable-with-refactor (give `JsonWriter` a lifetime-carrying `&mut WriterT`, or make the visitor take `&mut self` and drop its `Copy` impl) — dereferences the raw `writer` pointer on every visit.

## RUSTIFY
- crates/libtransmission/src/variant_json.rs:112,124,156,178,191 — `.operator_assign(...)` emulates C++ `*leaf = value`; write `*self.leaf_mut() = ...` directly.
- crates/libtransmission/src/variant_json.rs:98-101,452 — the parse stack is a `VecDeque` of raw `*mut tr_variant`; the idiomatic form is an index path or a recursive builder that returns values.
- crates/libtransmission/src/variant_json.rs:319-322,370-373 — `push_stack` and `get_leaf` return raw pointers with null as a sentinel; return `Option` or `bool`.
- crates/libtransmission/src/variant_json.rs:394-400 — swap into a temporary, clear, then reassign; `std::mem::take(&mut self.cur_key_)` does the same in one step.
- crates/libtransmission/src/variant_json.rs:480-488,514 — the `begin` raw pointer exists only for a null check; a slice is never null, so `input` can be used directly.
- crates/libtransmission/src/variant_json.rs:495,862,874 — `&mut x as *mut` is passed where a plain `&mut` or lifetime-carrying reference suffices.
- crates/libtransmission/src/variant_json.rs:529,536 — error messages are passed as `c"...".as_ptr()`; take `&str` instead.
- crates/libtransmission/src/variant_json.rs:554 — runtime `fmt_runtime` with type-erased `&dyn Display` arguments for a fixed message; `format!` with named arguments does this directly.
- crates/libtransmission/src/variant_json.rs:638-647 — manual push loop followed by an in-place sort; `map.iter().map(...).collect()` then `sort_unstable_by` is the idiomatic form.
- crates/libtransmission/src/variant_json.rs:605,878 — `to_string` clones a buffer that the caller drops right after; move it out with `std::mem::take`.
- crates/libtransmission/src/variant_json.rs:665-759,823-834 — overloaded `operator_call__2`..`__9` emulate C++ `operator()` overloads; a `match` on the enum variant is the idiomatic form.
- crates/libtransmission/src/variant_json.rs:114,126,158 (and every `return true;` / `return` tail in the file, e.g. 406, 520, 559, 651, 878) — needless trailing `return`; use the tail expression.

## DRY / YAGNI / KISS
- crates/libtransmission/src/variant_json.rs:228-246 — the `copy` and non-copy branches of `Key` do identical work (clear, then extend); the flag is dead.
- crates/libtransmission/src/variant_json.rs:189-191 — the `copy == false` branch is likely unreachable because the reader at line 505 runs non-in-situ, so keys and strings arrive with `copy == true`; YAGNI.
- crates/libtransmission/src/variant_json.rs:454-468,625-627 — `rapidjson::Handler` and `OutputStream` trait impls only forward to same-named inherent methods; implement the trait methods directly.
- crates/libtransmission/src/variant_json.rs:823-834 — the trait impl maps `operator_call__N` onto inherent methods with a shifted number (trait `__8` calls inherent `__7`), a maintenance trap.
- crates/libtransmission/src/variant_json.rs:797-820 — two identical ten-method impls of `JsonWriter__WriterT` for `Writer` and `PrettyWriter`; a macro removes the duplication.
- crates/libtransmission/src/variant_json.rs:861-862,872-874 — both branches repeat the same `visit__2` call; hoist it out of the branch.
- crates/libtransmission/src/variant_json.rs:93-430 — about thirty single-method `impl json_to_variant_handler` blocks; one block is enough.
- crates/libtransmission/src/variant_json.rs:634 — `const N: u32 = 32` is unused (the small-vector capacity was not ported); dead.
- crates/libtransmission/src/variant_json.rs:579 — `FmtOutputStream__Ch` type alias is unused in this file.
- crates/libtransmission/src/variant_json.rs:448,617,777 — `#[derive(Clone)]` on the handler duplicates its raw stack pointers and nothing clones it; `#[repr(C)]` on these Rust-only types has no FFI use here.
- crates/libtransmission/src/variant_json.rs:649 — the pointer-address tie-break in the sort is unreachable because map keys are unique.

## COMPLEXITY
- none

## REWRITE?
yes — most of the file is rapidjson SAX-handler and visitor glue (raw-pointer parse stack, numbered visitor methods, a writer trait bridge) with three unsafe blocks; recursive parse and serialize functions could replace it while keeping the error text and the NaN-as-null behavior.
