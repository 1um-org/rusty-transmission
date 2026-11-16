# crates/tr-miniupnpc-sys/tests/link.rs
lines: 25 | unsafe: 3

## BUG?
- none

## UNSAFE
- crates/tr-miniupnpc-sys/tests/link.rs:7,9,15 — FFI-required — strupnperror, upnpDiscover and freeUPNPDevlist calls, with CStr built from C-owned strings.

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none

## REWRITE?
no — small FFI tests; the `err` out-param is the C API's contract.
