# crates/libtransmission/src/tests/variant_test.rs lines 1-782
lines: 782 | unsafe: 14

## BUG?
- crates/libtransmission/src/tests/variant_test.rs:240 — the C++ `static_assert(Original != WillBeReplaced)` is dropped (marked no-equivalent), so the guard that the two test strings differ is lost.
- crates/libtransmission/src/tests/variant_test.rs:485 — `sv_find(benc, &b't')` result is fed straight into `as_ptr().add(...)`; on a miss the returned offset would make `add` out of bounds, so the test relies on the fixture containing `t` (it does today).

## UNSAFE
- crates/libtransmission/src/tests/variant_test.rs:288,356,394,444,470,485,510,525,560,573,588,636,663,686 — removable-trivially — each block only computes a one-past-the-end pointer for an EXPECT_EQ pointer comparison; `wrapping_add` (safe) yields the same pointer value with no `unsafe` block.

## RUSTIFY
- crates/libtransmission/src/tests/variant_test.rs:281,302,317,332,349,370,387,408,426,437,452,463,478 — `ParseInt`/`ParseString` take a `&mut &[u8]` out-param cursor; an idiomatic form returns `(value, rest)` or a Result.
- crates/libtransmission/src/tests/variant_test.rs:511,526,561,574,589,637,664,687 — `serde.end()` is a raw `*const c_char` cursor compared by address; an offset (`usize`) return would avoid the pointer casts.
- crates/libtransmission/src/tests/variant_test.rs:501,517,518,555,568,583,755,774,776 — `serde.parse(..).unwrap_or(tr_variant::new())` mirrors `value_or(tr_variant{})`; `unwrap_or_default()` works since `tr_variant` implements `Default` (variant.rs:450).
- crates/libtransmission/src/tests/variant_test.rs:124-208 and 503-506,528-545 — `ASSERT_TRUE!(x.is_some())` followed by `x.unwrap()` repeats the Option check twice; a `let Some(v) = ... else { panic!() }` or `assert!(matches!(..))` form states it once.
- crates/libtransmission/src/tests/variant_test.rs:633,639 — `if var.is_some() { ... var.as_ref().unwrap() }` should be `if let Some(v) = var.as_ref()`.
- crates/libtransmission/src/tests/variant_test.rs:68-93 — `Overloaded` emulates a C++ `std::visit` overload set with `operator_call__N` method names; if `tr_variant` is matched as a Rust enum, a `match` replaces the Visitor trait.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/variant_test.rs:288-289,356-357,394-395,444-445,470-471,510-511,525-526,560-561,573-574,588-589,636-637,663-664,686-687 — the same 2-line "compute end pointer, assert serde/benc end equals it" pattern repeats 14 times; one helper (`assert_end(consumed, end_ptr)`) would cover them.
- crates/libtransmission/src/tests/variant_test.rs:296-305,311-320,326-335,363-372,402-411 — five parseInt error-case tests share an identical body (set `benc`, call `ParseInt`, expect None, expect cursor unchanged); a shared table-driven body would fold them while keeping every case.
- crates/libtransmission/src/tests/variant_test.rs:84-92 — eight visitor methods each forward to the same fallback closure; the trait requires the methods, but the bodies could be one-line delegations to a single generic helper.
- crates/libtransmission/src/tests/variant_test.rs:37-38 — `use crate::benc::*;` already brings `benc` into scope, so the explicit `use crate::benc::benc;` on line 38 is redundant.
- crates/libtransmission/src/tests/variant_test.rs:68-93 — TEST-ONLY: `Overloaded` struct and its `Visitor` impl are used only by the test body at line 1279.
- crates/libtransmission/src/tests/variant_test.rs:105-109 — TEST-ONLY: `STACK_SMASH_DEPTH` is a `macro_rules!` with a single `()` arm used only by tests at lines 969 and 997; a `const` would be simpler. The `_WIN32` alternative (line 112) is dropped as an out-of-scope platform block.

## COMPLEXITY
- crates/libtransmission/src/tests/variant_test.rs:492 (`parse` closure) — about 100 lines, straight-line assertions, 0 branches.
- crates/libtransmission/src/tests/variant_test.rs:593 (`bencParseAndReencode` closure) — loop with one `if`, 2 branches.
- crates/libtransmission/src/tests/variant_test.rs:118 (`getType` closure) — about 90 lines, 0 branches; no function of concern.

## REWRITE?
no — this is a faithful test port; the fixes are local (`wrapping_add` in place of `unsafe`, an end-pointer helper, `unwrap_or_default`, `if let`), not a restructure.
