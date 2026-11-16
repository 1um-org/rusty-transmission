# crates/libtransmission/src/tests/mod.rs
lines: 324 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/tests/mod.rs:6-8 (repeated before every module) — `#[allow(clippy::deprecated_cfg_attr)]` plus `#[cfg_attr(rustfmt, rustfmt::skip)]` is the deprecated spelling that the allow exists to silence; `#[rustfmt::skip]` written directly needs no allow.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/mod.rs:6-8 and the other 63 `pub mod` blocks — the same three attribute lines repeat for every module; the generator (tools/gen-mods/gen_mods.py) could emit one line per module.
- crates/libtransmission/src/tests/mod.rs:8 (and the matching line in every block) — `#[macro_use]` is applied to all 64 modules, but only `torrent_metainfo_test.rs`, `values_test.rs` and `variant_test.rs` in this directory define `macro_rules!`; whether the rest need it is unverified.
- crates/libtransmission/src/tests/mod.rs:299-324 — the phase-named modules (`p6_u16_regress`, `p6_ue_regress`, `phase4_regress`, `phase5_regress`, `phase6_regress`, `shim_demo`) have no upstream counterpart, and their names encode the port's phase rather than the behavior under test.
- crates/libtransmission/src/tests/mod.rs:194 — `serializer_tests` breaks the `*_test` naming used by every other module.

## COMPLEXITY
- none

## REWRITE?
no — the file is generated (header says do not edit); any fix belongs in tools/gen-mods/gen_mods.py, and the change itself is small.
