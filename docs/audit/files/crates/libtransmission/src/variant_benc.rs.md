# crates/libtransmission/src/variant_benc.rs
lines: 767 | unsafe: 1

## BUG?
- crates/libtransmission/src/variant_benc.rs:706 — `write_real` asserts the `{:.6}` output fits 64 bytes, so doubles with more than about 57 integer digits (|val| of roughly 1e57 or more) panic in `to_benc_string`, where upstream wrote past its buffer (UB).
- crates/libtransmission/src/variant_benc.rs:704 — `{:.6}` renders NaN as `NaN` and infinities as `inf`, while C++ `fmt` `{:f}` renders `nan` and `inf`; a minor divergence in output for non-finite values.
- crates/libtransmission/src/variant_benc.rs:293 — with `inplace_` set, the parsed string is an unmanaged view into `input`, but `parse_benc(&mut self, input: &[u8]) -> Option<tr_variant>` does not tie the returned variant's lifetime to `input`, so it can outlive the buffer.
- crates/libtransmission/src/variant_benc.rs:517 — suspected: `parse_benc` returns `Some(top)` without checking that `self.end_` reached the end of `input`, so trailing bytes after the top-level value are silently accepted unless callers check `end_`.

## UNSAFE
- crates/libtransmission/src/variant_benc.rs:468 — removable-with-refactor (build each container as an owned value on an explicit stack and attach it to its parent on EndDict/EndArray, so the raw-pointer `stack_`/`top_` and this deref are no longer needed) — the block dereferences raw tree-node pointers, and its safety argument lives only in the doc comment on the safe helper `node_mut` (line 464).

## RUSTIFY
- crates/libtransmission/src/variant_benc.rs:81 — `ParseInt` returns the remainder through the out-param `benc: &mut &[u8]`; return `Option<(i64, &[u8])>` instead.
- crates/libtransmission/src/variant_benc.rs:153 — `ParseString` uses the same out-param pattern for the remaining input; return `Option<(&[u8], &[u8])>`.
- crates/libtransmission/src/variant_benc.rs:127,178 — `tr_num_parse` writes its remainder through `Some(&mut ...)` out-params; at line 178 the remainder is written and then discarded when `svtmp` is reassigned at line 189.
- crates/libtransmission/src/variant_benc.rs:104-105,156-159 — `sv_find` signals not-found with the `usize::MAX` sentinel; return `Option` from the search instead.
- crates/libtransmission/src/variant_benc.rs:178-199 — `len` is checked with `is_none()` then `unwrap()` three times, and the `map_or` at line 192 re-checks the same condition; `let Some(len) = ... else { return None }` replaces all of it.
- crates/libtransmission/src/variant_benc.rs:189 — `colon_pos.wrapping_add(1)` is unnecessary because `colon_pos < len` is already established; plain `+ 1` is correct and clearer.
- crates/libtransmission/src/variant_benc.rs:236-245 — `let mut this = Self { .. }; this` is written where the struct expression can be returned directly.
- crates/libtransmission/src/variant_benc.rs:452-456 — `MyHandler` holds raw `*mut tr_variant` pointers in `top_` and `stack_`, which is the C++ parent-pointer design; the owned-stack refactor from the UNSAFE item removes it.
- crates/libtransmission/src/variant_benc.rs:572-684 — `BencWriter` overloads are emulated as numbered methods `operator_call` through `operator_call__8`; match on the variant enum at the call site if `tr_variant` exposes one.
- crates/libtransmission/src/variant_benc.rs:725-726,759-764 — `BencWriter` holds `&RefCell<OutBuf>` only so a `Copy` visitor can mutate the buffer; passing `&mut Vec<u8>` removes the RefCell, the `borrow_mut()` calls at lines 634, 643, 653, 666, 681, 691 and 718, and `into_inner()` at line 764.

## DRY / YAGNI / KISS
- crates/libtransmission/src/variant_benc.rs:262-446 — each `MyHandler` method sits in its own `impl MyHandler` block, and the trait impl at lines 470-492 only forwards to them; the bodies belong directly in one `impl benc::Handler for MyHandler`.
- crates/libtransmission/src/variant_benc.rs:264-268,287-291,310-314,367-371 — the same get-node-then-null-check prologue is repeated four times; a single helper or early-return pattern removes the copies.
- crates/libtransmission/src/variant_benc.rs:546 — `const N: u32 = 32;` is a leftover small-vector capacity and is unused.
- crates/libtransmission/src/variant_benc.rs:13 — `use libc;` is unused in this file.
- crates/libtransmission/src/variant_benc.rs:53 — `use std::os::raw::c_char;` is unused in this file.
- crates/libtransmission/src/variant_benc.rs:562 — the address tie-break in the sort comparator is dead if `Map` keys are unique quarks; `sort_unstable_by_key(|e| e.0)` is enough.
- crates/libtransmission/src/variant_benc.rs:655 — `let mut entries` is never mutated after the sort.

## COMPLEXITY
- none

## REWRITE?
no — the port is structurally faithful to the C++ and its problems are local; the raw-pointer tree builder can be replaced by an owned-stack refactor without a rewrite.
