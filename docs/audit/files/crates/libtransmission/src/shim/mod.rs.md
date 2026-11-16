# crates/libtransmission/src/shim/mod.rs
lines: 63 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- crates/libtransmission/src/shim/mod.rs:9 — TEST-ONLY: `pub mod gtest;` has no `#[cfg(test)]`, so the 1096-line googletest replacement compiles into non-test builds; its only use outside itself is the `#[cfg(test)]` re-export at crates/libtransmission/src/lib.rs:35.
- crates/libtransmission/src/shim/mod.rs:23 — the stale comment says the rapidjson/fast_float/utf8/wide modules are "declared here" and lists their `pub use` lines as still to come, but `pub mod` for all four already exists (L6, L14, L20, L21) and rapidjson (L14) and wide (L21) have no `pub use` line.
- crates/libtransmission/src/shim/mod.rs:2 — the header claims all names are re-exported flat except `gtest`, which is not true for rapidjson (L14) and wide (L21); they are reached by path (e.g. crates/libtransmission/src/peer_mse.rs:285 `use crate::shim::wide::*`).

## COMPLEXITY
- none

## REWRITE?
no — a 63-line module index; the findings are a cfg gate and comment fixes.
