# crates/tr-dht-sys/build.rs
lines: 59 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- crates/tr-dht-sys/build.rs:18-23,25-58 — the `cc::Build` compile plus `bindgen::Builder` plus write-`bindings.rs` skeleton repeats across the other sys build scripts (tr-libb64-sys, tr-libdeflate-sys, tr-libevent-sys, tr-libpsl-sys, tr-openssl-sys, tr-wildmat-sys); a shared build-helper crate would dedupe it, optional.

## COMPLEXITY
- none

## REWRITE?
no — a straightforward build script that matches the C-side header contract.
