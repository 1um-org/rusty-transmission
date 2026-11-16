# crates/tr-dht-sys/tests/link.rs
lines: 88 | unsafe: 4

## BUG?
- none

## UNSAFE
- crates/tr-dht-sys/tests/link.rs:25,43,55 — FFI-required — `#[no_mangle]` callbacks that dht.c invokes with raw pointers, so the `unsafe extern "C"` signatures are part of the C contract.
- crates/tr-dht-sys/tests/link.rs:70 — FFI-required — calls dht_init, dht_nodes and dht_uninit on raw state.

## RUSTIFY
- crates/tr-dht-sys/tests/link.rs:86-88 — `libc_af_inet()` hard-codes `AF_INET` as `2` behind a platform comment; `libc::AF_INET` is the idiomatic form if libc is available to the crate.

## DRY / YAGNI / KISS
- crates/tr-dht-sys/tests/link.rs:20,25,43,55 — TEST-ONLY: stub definitions of dht_blacklisted, dht_hash, dht_random_bytes and dht_sendto, the embedder callbacks that dht.c needs to link.
- crates/tr-dht-sys/tests/link.rs:8-17 — the file redeclares libc `sendto` with a hand-written signature instead of using the libc crate.

## COMPLEXITY
- none

## REWRITE?
no — a small FFI smoke test; the stubs are required for linking dht.c.
