# crates/libtransmission/src/quark.rs [lines 1-1028]
lines: 1028 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/quark.rs:45-1027 — the C++ anonymous enum is emulated as a 492-entry chain of `pub const X: tr_quark = PREV + 1;` items, so a macro-generated table or a `#[repr(usize)]` enum would replace the hand-maintained ordering.

## DRY / YAGNI / KISS
- crates/libtransmission/src/quark.rs:45-1027 — each entry repeats its name three times (mirror comment, const name, predecessor reference), which one macro-generated name list would remove.
- crates/libtransmission/src/quark.rs:47-1027 — the `_camel`, `_kebab` and `_APICOMPAT` variants are intentional API-compat aliases, not dead code, so they are not removal candidates.

## COMPLEXITY
- none

## REWRITE?
no — the chain was checked by script: no name/comment mismatches and no broken `+ 1` links in lines 1-1028; a macro cleanup is optional.
