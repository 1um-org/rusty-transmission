# crates/tr-libevent-sys/tests/link.rs
lines: 63 | unsafe: 4

## BUG?
- none

## UNSAFE
- crates/tr-libevent-sys/tests/link.rs:4 — FFI-required — `unsafe extern "C"` timer callback that libevent invokes and that writes through a raw argument pointer.
- crates/tr-libevent-sys/tests/link.rs:10,27,56 — FFI-required — evbuffer, event-loop and evhttp C API calls on raw handles.

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none

## REWRITE?
no — three small smoke tests over the bound C API.
