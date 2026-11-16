# crates/tr-openssl-sys/build.rs
lines: 65 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- crates/tr-openssl-sys/build.rs:28-30 — the crypto and ssl include paths are chained even though pkg-config usually reports the same directory for both, so `-I` flags are doubled; a dedup is optional.

## COMPLEXITY
- none

## REWRITE?
no — a pkg-config probe plus a bounded bindgen allowlist.
